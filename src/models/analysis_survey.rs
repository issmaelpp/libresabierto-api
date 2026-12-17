use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Analysis, Survey};

#[model]
pub struct AnalysisSurvey {
    pub id: u64,
    pub analysis_id: u64,
    pub survey_id: u64,
    pub data_cutoff_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub analysis: BelongsTo<Analysis>,
    #[belongs_to]
    pub survey: BelongsTo<Survey>,
}
