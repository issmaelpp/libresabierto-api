use std::collections::HashMap;

use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::guards::optional_user;
use crate::models::{Survey, SurveyAnswer, SurveyPolicy, SurveyQuestion, SurveyQuestionType, SurveySubmission};

const MIN_CELL_COUNT: u64 = 5;

#[laravel::query]
pub struct SurveyResultsQuery {
    pub data_cutoff_at: Option<String>,
}

#[derive(Serialize)]
pub struct SurveyResultsResponse {
    pub survey_id: u64,
    pub data_cutoff_at: Option<Timestamp>,
    pub suppression_threshold: u64,
    pub total_submissions: Option<u64>,
    pub total_submissions_suppressed: bool,
    pub questions: Vec<QuestionResults>,
}

#[derive(Serialize)]
pub struct QuestionResults {
    pub question_id: u64,
    pub prompt: String,
    pub question_type: SurveyQuestionType,
    pub cells: Vec<ResultCell>,
}

#[derive(Serialize)]
pub struct ResultCell {
    pub key: String,
    pub label: String,
    pub count: Option<u64>,
    pub suppressed: bool,
}

pub async fn show(
    survey: Survey,
    Query(filters): Query<SurveyResultsQuery>,
    request: Request,
) -> laravel::Result<Json<SurveyResultsResponse>> {
    let viewer = optional_user(&request).await?;
    SurveyPolicy::view_results(viewer.as_ref(), &survey).authorize()?;

    let data_cutoff_at = match filters.data_cutoff_at {
        Some(raw) => match raw.parse::<Timestamp>() {
            Ok(cutoff) => Some(cutoff),
            Err(_) => invalid!(data_cutoff_at => "The data cutoff must be an RFC 3339 timestamp."),
        },
        None => None,
    };

    let (total_submissions, submission_ids) = if let Some(cutoff) = data_cutoff_at {
        let cutoff_date = cutoff.in_tz("UTC")?.date();
        let submissions = SurveySubmission::query()
            .filter(SurveySubmission::survey_id.eq(survey.id) & SurveySubmission::submitted_on.le(cutoff_date))
            .get()
            .await?;
        let ids: Vec<u64> = submissions.iter().map(|submission| submission.id).collect();
        (ids.len() as u64, Some(ids))
    } else {
        let total = SurveySubmission::query()
            .filter(SurveySubmission::survey_id.eq(survey.id))
            .count()
            .await?;
        (total, None)
    };

    let questions = SurveyQuestion::query()
        .filter(SurveyQuestion::survey_id.eq(survey.id))
        .with(SurveyQuestion::options)
        .order_by(SurveyQuestion::position)
        .order_by(SurveyQuestion::id)
        .get()
        .await?;

    let question_ids: Vec<u64> = questions.iter().map(|q| q.id).collect();
    let no_submissions = submission_ids.as_ref().is_some_and(Vec::is_empty);
    let answers = if question_ids.is_empty() || no_submissions {
        Vec::new()
    } else {
        let mut query = SurveyAnswer::query().filter(SurveyAnswer::question_id.is_in(&question_ids));
        if let Some(ids) = &submission_ids {
            query = query.filter(SurveyAnswer::submission_id.is_in(ids));
        }
        query.get().await?
    };

    let mut answers_by_question: HashMap<u64, Vec<&SurveyAnswer>> = HashMap::new();
    for answer in &answers {
        answers_by_question.entry(answer.question_id).or_default().push(answer);
    }

    let question_results = questions
        .iter()
        .map(|question| {
            let q_answers = answers_by_question.get(&question.id).map(Vec::as_slice).unwrap_or(&[]);
            let cells = aggregate_question(question, q_answers);

            QuestionResults {
                question_id: question.id,
                prompt: question.prompt.clone(),
                question_type: question.question_type,
                cells,
            }
        })
        .collect();

    Ok(Json(SurveyResultsResponse {
        survey_id: survey.id,
        data_cutoff_at,
        suppression_threshold: MIN_CELL_COUNT,
        total_submissions: (total_submissions >= MIN_CELL_COUNT).then_some(total_submissions),
        total_submissions_suppressed: total_submissions < MIN_CELL_COUNT,
        questions: question_results,
    }))
}

fn aggregate_question(question: &SurveyQuestion, answers: &[&SurveyAnswer]) -> Vec<ResultCell> {
    match question.question_type {
        SurveyQuestionType::SingleChoice | SurveyQuestionType::MultipleChoice => {
            let mut counts: HashMap<u64, u64> = HashMap::new();
            for answer in answers {
                if let Some(opt_id) = answer.option_id {
                    *counts.entry(opt_id).or_default() += 1;
                }
            }
            question
                .options
                .iter()
                .map(|opt| {
                    let raw = counts.get(&opt.id).copied().unwrap_or(0);
                    build_cell(opt.id.to_string(), opt.label.clone(), raw)
                })
                .collect()
        }
        SurveyQuestionType::Boolean => {
            let mut trues = 0_u64;
            let mut falses = 0_u64;
            for answer in answers {
                match answer.value_boolean {
                    Some(true) => trues += 1,
                    Some(false) => falses += 1,
                    None => {}
                }
            }
            vec![
                build_cell("true".to_owned(), "Yes / True".to_owned(), trues),
                build_cell("false".to_owned(), "No / False".to_owned(), falses),
            ]
        }
        SurveyQuestionType::Zone => {
            let mut counts: HashMap<u64, u64> = HashMap::new();
            for answer in answers {
                if let Some(zone_id) = answer.zone_id {
                    *counts.entry(zone_id).or_default() += 1;
                }
            }
            let mut entries: Vec<_> = counts.into_iter().collect();
            entries.sort_by_key(|(zone_id, _)| *zone_id);
            entries
                .into_iter()
                .map(|(zone_id, count)| build_cell(zone_id.to_string(), format!("Zone #{zone_id}"), count))
                .collect()
        }
        _ => {
            let count = answers.len() as u64;
            vec![build_cell("responses".to_owned(), "Total responses".to_owned(), count)]
        }
    }
}

fn build_cell(key: String, label: String, raw_count: u64) -> ResultCell {
    let suppressed = raw_count < MIN_CELL_COUNT;
    ResultCell {
        key,
        label,
        count: (!suppressed).then_some(raw_count),
        suppressed,
    }
}
