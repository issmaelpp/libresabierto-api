use laravel::errors::Status;
use laravel::time::Timestamp;

use crate::models::User;

pub mod checksum;

#[derive(Debug, thiserror::Error, Status)]
#[error("{0}")]
#[status(409)]
pub struct DomainConflict(pub String);

pub fn conflict(message: impl Into<String>) -> laravel::Error {
    DomainConflict(message.into()).into()
}

pub fn user_is_active(user: &User) -> bool {
    user.deleted_at.is_none() && user.suspended_at.is_none() && user.anonymized_at.is_none()
}

pub fn ensure_not_deleted(deleted_at: Option<Timestamp>) -> laravel::Result<()> {
    laravel::abort_if(deleted_at.is_some(), 404)
}
