use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::SurveyQuestion;

#[model]
pub struct SurveyOption {
    pub id: u64,
    pub question_id: u64,
    pub label: String,
    pub value: Option<String>,
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub question: BelongsTo<SurveyQuestion>,
}
