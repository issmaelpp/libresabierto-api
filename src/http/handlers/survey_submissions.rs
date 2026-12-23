use std::collections::{HashMap, HashSet};

use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};
use sha2::Sha256;

use crate::config::services::SurveySecurity;
use crate::models::{
    Survey, SurveyAnswer, SurveyPolicy, SurveyQuestion, SurveyQuestionType, SurveyResponseMode, SurveySubmission, User,
    Zone,
};
use crate::support::conflict;

#[laravel::input]
#[derive(Debug)]
pub struct AnswerInput {
    pub question_id: u64,
    pub option_id: Option<u64>,
    pub option_ids: Option<Vec<u64>>,
    pub zone_id: Option<u64>,
    pub value_text: Option<String>,
    pub value_number: Option<Decimal>,
    pub value_boolean: Option<bool>,
    pub value_date: Option<Date>,
}

#[laravel::input]
#[validate(authorize(SurveyPolicy::participate, route("survey")))]
pub struct SubmitSurvey {
    #[validate(required)]
    pub answers: Vec<AnswerInput>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    survey: Survey,
    Valid(form): Valid<SubmitSurvey>,
) -> laravel::Result<Created<Value>> {
    let submitted_on = match db::transaction(async |_| {
        let survey = Survey::query()
            .filter(Survey::id.eq(survey.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        SurveyPolicy::participate(&user, &survey).authorize()?;

        let questions = SurveyQuestion::query()
            .filter(SurveyQuestion::survey_id.eq(survey.id))
            .with(SurveyQuestion::options)
            .get()
            .await?;

        let question_map: HashMap<u64, &SurveyQuestion> = questions.iter().map(|q| (q.id, q)).collect();
        let mut answered_questions = HashSet::new();

        for answer in &form.answers {
            let Some(question) = question_map.get(&answer.question_id) else {
                invalid!(answers => "An answer references a question that does not belong to this survey.");
            };
            if !answered_questions.insert(question.id) {
                invalid!(answers => "Duplicate answers for the same question are not allowed.");
            }
            validate_answer_for_question(question, answer).await?;
        }

        for question in &questions {
            if question.required && !answered_questions.contains(&question.id) {
                invalid!(answers => format!("Question `{}` is required.", question.prompt));
            }
        }

        let (user_id, participant_hash) = match survey.response_mode {
            SurveyResponseMode::Identified => (Some(user.id), None),
            SurveyResponseMode::Anonymous => (None, Some(compute_participant_hash(survey.id, user.id)?)),
        };

        let duplicate = match survey.response_mode {
            SurveyResponseMode::Identified => {
                SurveySubmission::query()
                    .filter(SurveySubmission::survey_id.eq(survey.id) & SurveySubmission::user_id.eq(user.id))
                    .exists()
                    .await?
            }
            SurveyResponseMode::Anonymous => {
                let hash = participant_hash.as_deref().unwrap_or_default();
                SurveySubmission::query()
                    .filter(SurveySubmission::survey_id.eq(survey.id) & SurveySubmission::participant_hash.eq(hash))
                    .exists()
                    .await?
            }
        };

        if duplicate {
            return Err(conflict("You have already submitted a response to this survey."));
        }

        let submitted_on = Some(laravel::now().date());
        let submission = create!(SurveySubmission {
            survey_id: survey.id,
            user_id,
            participant_hash: &participant_hash,
            submitted_on,
        })
        .await?;

        for answer in &form.answers {
            let question = question_map[&answer.question_id];
            if question.question_type == SurveyQuestionType::MultipleChoice {
                let option_ids = answer.option_ids.as_deref().unwrap_or(&[]);
                for &option_id in option_ids {
                    create!(SurveyAnswer {
                        submission_id: submission.id,
                        question_id: question.id,
                        option_id: Some(option_id),
                        zone_id: None::<u64>,
                        value_text: None::<String>,
                        value_number: None::<Decimal>,
                        value_boolean: None::<bool>,
                        value_date: None::<Date>,
                    })
                    .await?;
                }
            } else {
                create!(SurveyAnswer {
                    submission_id: submission.id,
                    question_id: question.id,
                    option_id: answer.option_id,
                    zone_id: answer.zone_id,
                    value_text: &answer.value_text,
                    value_number: answer.value_number.clone(),
                    value_boolean: answer.value_boolean,
                    value_date: answer.value_date,
                })
                .await?;
            }
        }

        Ok(submitted_on)
    })
    .await
    {
        Ok(submitted_on) => submitted_on,
        Err(error) if db::is_unique_violation(&error) => {
            return Err(conflict("You have already submitted a response to this survey."));
        }
        Err(error) => return Err(error),
    };

    Ok(Created(json!({
        "submitted": true,
        "survey_id": survey.id,
        "response_mode": survey.response_mode,
        "submitted_on": submitted_on,
    })))
}

fn compute_participant_hash(survey_id: u64, user_id: u64) -> laravel::Result<String> {
    let secret = laravel::config().section::<SurveySecurity>().hmac_secret.clone();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|error| laravel::Error::new(500, error))?;
    let payload = format!("{survey_id}:{user_id}");
    mac.update(payload.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

async fn validate_answer_for_question(question: &SurveyQuestion, answer: &AnswerInput) -> laravel::Result<()> {
    let valid_option_ids: HashSet<u64> = question.options.iter().map(|option| option.id).collect();

    match question.question_type {
        SurveyQuestionType::Text | SurveyQuestionType::Textarea => {
            if answer.value_text.as_deref().is_none_or(|t| t.trim().is_empty()) {
                invalid!(answers => "Text questions require `value_text`.");
            }
        }
        SurveyQuestionType::Number | SurveyQuestionType::Rating => {
            let Some(num) = answer.value_number.clone() else {
                invalid!(answers => "Numeric and rating questions require `value_number`.");
            };
            if let Some(min) = question.scale_min
                && num < Decimal::from(min)
            {
                invalid!(answers => "Answer is below the minimum allowed scale value.");
            }
            if let Some(max) = question.scale_max
                && num > Decimal::from(max)
            {
                invalid!(answers => "Answer exceeds the maximum allowed scale value.");
            }
        }
        SurveyQuestionType::Boolean => {
            if answer.value_boolean.is_none() {
                invalid!(answers => "Boolean questions require `value_boolean`.");
            }
        }
        SurveyQuestionType::Date => {
            if answer.value_date.is_none() {
                invalid!(answers => "Date questions require `value_date`.");
            }
        }
        SurveyQuestionType::SingleChoice => {
            let Some(option_id) = answer.option_id else {
                invalid!(answers => "Single-choice questions require `option_id`.");
            };
            if !valid_option_ids.contains(&option_id) {
                invalid!(answers => "Selected option does not belong to this question.");
            }
        }
        SurveyQuestionType::MultipleChoice => {
            let Some(ref option_ids) = answer.option_ids else {
                invalid!(answers => "Multiple-choice questions require `option_ids`.");
            };
            if option_ids.is_empty() {
                invalid!(answers => "Multiple-choice questions require at least one option.");
            }
            let mut seen = HashSet::new();
            for option_id in option_ids {
                if !seen.insert(*option_id) || !valid_option_ids.contains(option_id) {
                    invalid!(answers => "Invalid or duplicate option in `option_ids`.");
                }
            }
        }
        SurveyQuestionType::Zone => {
            let Some(zone_id) = answer.zone_id else {
                invalid!(answers => "Zone questions require `zone_id`.");
            };
            let active_zone = Zone::query()
                .filter(Zone::id.eq(zone_id) & Zone::deleted_at.is_null())
                .exists()
                .await?;
            if !active_zone {
                invalid!(answers => "The selected zone does not exist.");
            }
        }
    }

    Ok(())
}
