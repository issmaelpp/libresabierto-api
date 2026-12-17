use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{
    Survey, SurveyAnswer, SurveyOption, SurveyPolicy, SurveyQuestion, SurveyQuestionType, SurveySubmission, User,
};

const MIN_CELL_COUNT: u64 = 5;

#[derive(Serialize)]
pub struct SurveyResultsResponse {
    pub survey_id: u64,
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

pub async fn show(auth: Auth<User>, survey: Survey) -> laravel::Result<Json<SurveyResultsResponse>> {
    auth.authorize(SurveyPolicy::view_results, &survey).await?;

    let total_submissions = SurveySubmission::query()
        .filter(SurveySubmission::survey_id.eq(survey.id))
        .count()
        .await?;

    let questions = SurveyQuestion::query()
        .filter(SurveyQuestion::survey_id.eq(survey.id))
        .with(SurveyQuestion::options)
        .order_by(SurveyQuestion::position)
        .order_by(SurveyQuestion::id)
        .get()
        .await?;

    let question_ids: Vec<u64> = questions.iter().map(|q| q.id).collect();
    let answers = if question_ids.is_empty() {
        Vec::new()
    } else {
        SurveyAnswer::query()
            .filter(SurveyAnswer::question_id.is_in(question_ids))
            .get()
            .await?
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
                .get()
                .map(|opts: &[SurveyOption]| {
                    opts.iter()
                        .map(|opt| {
                            let raw = counts.get(&opt.id).copied().unwrap_or(0);
                            build_cell(opt.id.to_string(), opt.label.clone(), raw)
                        })
                        .collect()
                })
                .unwrap_or_default()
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
