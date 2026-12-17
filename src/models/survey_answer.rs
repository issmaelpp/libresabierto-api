use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{SurveyOption, SurveyQuestion, SurveySubmission, Zone};

#[model]
pub struct SurveyAnswer {
    pub id: u64,
    pub submission_id: u64,
    pub question_id: u64,
    pub option_id: Option<u64>,
    pub zone_id: Option<u64>,
    pub value_text: Option<String>,
    pub value_number: Option<Decimal>,
    pub value_boolean: Option<bool>,
    pub value_date: Option<Date>,

    #[belongs_to]
    pub submission: BelongsTo<SurveySubmission>,
    #[belongs_to]
    pub question: BelongsTo<SurveyQuestion>,
    #[belongs_to]
    pub option: BelongsTo<Option<SurveyOption>>,
    #[belongs_to]
    pub zone: BelongsTo<Option<Zone>>,
}
