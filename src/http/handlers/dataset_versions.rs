use laravel::auth::Authenticated;
use laravel::http::Created;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::guards::optional_user;
use crate::models::{
    Dataset, DatasetPolicy, DatasetResource, DatasetResourceFormat, DatasetStatus, DatasetVersion, User,
};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(DatasetPolicy::update, route("dataset")))]
pub struct CreateDatasetVersion {
    #[validate(required, max_length(100))]
    pub version_label: String,
    #[validate(max_length(5_000))]
    pub description: Option<String>,
    pub published_at: Option<Timestamp>,
}

#[laravel::input]
#[validate(authorize(DatasetPolicy::update, route("dataset")))]
pub struct CreateDatasetResource {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(5_000))]
    pub description: Option<String>,
    #[serde(default = "default_format")]
    pub format: DatasetResourceFormat,
    #[validate(max_length(255))]
    pub mime_type: Option<String>,
    #[validate(max_length(500))]
    pub storage_path: Option<String>,
    #[validate(url, max_length(500))]
    pub download_url: Option<String>,
    #[validate(min_value(0))]
    pub size_bytes: Option<i64>,
    #[validate(max_length(128))]
    pub checksum: Option<String>,
}

fn default_format() -> DatasetResourceFormat {
    DatasetResourceFormat::Other
}

pub async fn index(dataset: Dataset, request: Request) -> laravel::Result<Json<Vec<DatasetVersion>>> {
    let viewer = optional_user(&request).await?;
    DatasetPolicy::view(viewer.as_ref(), &dataset).authorize()?;

    let versions = DatasetVersion::query()
        .filter(DatasetVersion::dataset_id.eq(dataset.id))
        .with(DatasetVersion::resources)
        .order_by(DatasetVersion::created_at.desc())
        .order_by(DatasetVersion::id.desc())
        .get()
        .await?;

    Ok(Json(versions))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    dataset: Dataset,
    Valid(form): Valid<CreateDatasetVersion>,
) -> laravel::Result<Created<DatasetVersion>> {
    if dataset.status == DatasetStatus::Archived {
        return Err(conflict("Versions cannot be added to an archived dataset."));
    }

    let duplicate = DatasetVersion::query()
        .filter(
            DatasetVersion::dataset_id.eq(dataset.id) & DatasetVersion::version_label.eq(form.version_label.as_str()),
        )
        .exists()
        .await?;

    if duplicate {
        return Err(conflict("This version label already exists for this dataset."));
    }

    let version = create!(DatasetVersion {
        dataset_id: dataset.id,
        created_by_id: user.id,
        version_label: &form.version_label,
        description: &form.description,
        published_at: form.published_at,
    })
    .await?;

    Ok(Created(version))
}

pub async fn store_resource(
    Authenticated(_user): Authenticated<User>,
    dataset: Dataset,
    dataset_version: DatasetVersion,
    Valid(form): Valid<CreateDatasetResource>,
) -> laravel::Result<Created<DatasetResource>> {
    laravel::abort_if(dataset_version.dataset_id != dataset.id, 404)?;
    if dataset.status == DatasetStatus::Archived {
        return Err(conflict("Resources cannot be added to an archived dataset."));
    }

    if form.storage_path.is_none() && form.download_url.is_none() {
        invalid!(download_url => "Either storage_path or download_url is required.");
    }

    let resource = create!(DatasetResource {
        dataset_version_id: dataset_version.id,
        name: &form.name,
        description: &form.description,
        format: form.format,
        mime_type: &form.mime_type,
        storage_path: &form.storage_path,
        download_url: &form.download_url,
        size_bytes: form.size_bytes,
        checksum: &form.checksum,
    })
    .await?;

    Ok(Created(resource))
}
