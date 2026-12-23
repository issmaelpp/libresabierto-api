use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::{Created, IntoResponse, Redirect};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::stream::StreamExt;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::guards::optional_user;
use crate::http::handlers::datasets::PublicLicense;
use crate::http::handlers::information_requests::PublicOrganization;
use crate::models::{
    Dataset, DatasetOrigin, DatasetPolicy, DatasetResource, DatasetResourceFormat, DatasetStatus, DatasetVersion,
    License, Organization, User,
};
use crate::support::checksum::{self, ChecksumHasher};
use crate::support::conflict;

#[laravel::input]
#[validate(authorize(DatasetPolicy::update, route("dataset")))]
pub struct CreateDatasetVersion {
    #[validate(required, max_length(100))]
    pub version_label: String,
    #[validate(max_length(5_000))]
    pub description: Option<String>,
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
    #[validate(required, max_length(200))]
    pub checksum: String,
}

fn default_format() -> DatasetResourceFormat {
    DatasetResourceFormat::Other
}

#[derive(Clone, Serialize)]
pub struct DatasetResourceView {
    pub id: u64,
    pub dataset_version_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub format: DatasetResourceFormat,
    pub mime_type: Option<String>,
    pub download_url: Option<String>,
    pub size_bytes: Option<i64>,
    pub checksum: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub download_path: String,
    pub verification_path: String,
}

impl DatasetResourceView {
    pub fn new(dataset_id: u64, resource: &DatasetResource) -> Self {
        Self {
            id: resource.id,
            dataset_version_id: resource.dataset_version_id,
            name: resource.name.clone(),
            description: resource.description.clone(),
            format: resource.format,
            mime_type: resource.mime_type.clone(),
            download_url: resource.download_url.clone(),
            size_bytes: resource.size_bytes,
            checksum: resource.checksum.clone(),
            created_at: resource.created_at,
            updated_at: resource.updated_at,
            download_path: format!(
                "/api/v1/datasets/{dataset_id}/versions/{}/resources/{}/download",
                resource.dataset_version_id, resource.id
            ),
            verification_path: format!(
                "/api/v1/datasets/{dataset_id}/versions/{}/resources/{}/verification",
                resource.dataset_version_id, resource.id
            ),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct DatasetVersionView {
    pub id: u64,
    pub dataset_id: u64,
    pub created_by_id: u64,
    pub version_label: String,
    pub description: Option<String>,
    pub published_at: Option<Timestamp>,
    pub sealed: bool,
    pub previous_version_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub resources: Vec<DatasetResourceView>,
}

impl DatasetVersionView {
    pub fn new(version: &DatasetVersion) -> Self {
        let mut resources: Vec<DatasetResource> = version
            .resources
            .try_loaded()
            .map(|resources| resources.to_vec())
            .unwrap_or_default();
        resources.sort_by_key(|resource| resource.id);

        Self {
            id: version.id,
            dataset_id: version.dataset_id,
            created_by_id: version.created_by_id,
            version_label: version.version_label.clone(),
            description: version.description.clone(),
            published_at: version.published_at,
            sealed: version.published_at.is_some(),
            previous_version_id: version.previous_version_id,
            created_at: version.created_at,
            updated_at: version.updated_at,
            resources: resources
                .iter()
                .map(|resource| DatasetResourceView::new(version.dataset_id, resource))
                .collect(),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct DatasetVersionSummary {
    pub id: u64,
    pub version_label: String,
    pub published_at: Option<Timestamp>,
    pub sealed: bool,
    pub previous_version_id: Option<u64>,
}

impl From<&DatasetVersion> for DatasetVersionSummary {
    fn from(version: &DatasetVersion) -> Self {
        Self {
            id: version.id,
            version_label: version.version_label.clone(),
            published_at: version.published_at,
            sealed: version.published_at.is_some(),
            previous_version_id: version.previous_version_id,
        }
    }
}

#[derive(Serialize)]
pub struct ResourceVerification {
    pub resource_id: u64,
    pub dataset_version_id: u64,
    pub verification_method: &'static str,
    pub checksum_algorithm: String,
    pub declared_checksum: String,
    pub actual_checksum: Option<String>,
    pub checksum_matches: Option<bool>,
    pub declared_size_bytes: Option<i64>,
    pub actual_size_bytes: Option<u64>,
    pub size_matches: Option<bool>,
    pub verified: Option<bool>,
    pub note: Option<String>,
}

pub fn can_view_unsealed(viewer: Option<&User>, dataset: &Dataset) -> bool {
    viewer.is_some_and(|user| {
        user.id == dataset.owner_id || user.role.can_publish_editorial() || user.role.can_moderate()
    })
}

pub async fn list_versions(dataset_id: u64, include_unsealed: bool) -> laravel::Result<Vec<DatasetVersionView>> {
    let mut query = DatasetVersion::query()
        .filter(DatasetVersion::dataset_id.eq(dataset_id))
        .with(DatasetVersion::resources);
    if !include_unsealed {
        query = query.filter(DatasetVersion::published_at.is_not_null());
    }

    let versions = query
        .order_by(DatasetVersion::created_at.desc())
        .order_by(DatasetVersion::id.desc())
        .get()
        .await?;

    Ok(versions.iter().map(DatasetVersionView::new).collect())
}

pub async fn index(dataset: Dataset, request: Request) -> laravel::Result<Json<Vec<DatasetVersionView>>> {
    let viewer = optional_user(&request).await?;
    DatasetPolicy::view(viewer.as_ref(), &dataset).authorize()?;

    let include_unsealed = can_view_unsealed(viewer.as_ref(), &dataset);
    Ok(Json(list_versions(dataset.id, include_unsealed).await?))
}

pub async fn show(dataset: Dataset, dataset_version: DatasetVersion, request: Request) -> laravel::Result<Json<Value>> {
    let viewer = optional_user(&request).await?;
    DatasetPolicy::view(viewer.as_ref(), &dataset).authorize()?;
    laravel::abort_if(dataset_version.dataset_id != dataset.id, 404)?;

    let include_unsealed = can_view_unsealed(viewer.as_ref(), &dataset);
    if dataset_version.published_at.is_none() && !include_unsealed {
        laravel::abort!(404, "This dataset version is not public.");
    }

    let version = DatasetVersion::query()
        .filter(DatasetVersion::id.eq(dataset_version.id) & DatasetVersion::dataset_id.eq(dataset.id))
        .with(DatasetVersion::resources)
        .first_or_fail()
        .await?;
    let version_view = DatasetVersionView::new(&version);
    let resources = version_view.resources.clone();
    let predecessor = if let Some(previous_id) = version.previous_version_id {
        visible_version_summary(previous_id, dataset.id, include_unsealed).await?
    } else {
        None
    };
    let successor = next_version_summary(version.id, dataset.id, include_unsealed).await?;

    Ok(Json(json!({
        "dataset": dataset,
        "version": version_view,
        "predecessor": predecessor,
        "successor": successor,
        "resources": resources,
    })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    dataset: Dataset,
    Valid(form): Valid<CreateDatasetVersion>,
) -> laravel::Result<Created<DatasetVersionView>> {
    let dataset_id = dataset.id;
    let version = db::transaction(async |_| {
        let dataset = Dataset::query()
            .filter(Dataset::id.eq(dataset_id) & Dataset::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(DatasetPolicy::update, &dataset).await?;

        if dataset.status == DatasetStatus::Archived {
            return Err(conflict("Versions cannot be added to an archived dataset."));
        }

        let duplicate = DatasetVersion::query()
            .filter(
                DatasetVersion::dataset_id.eq(dataset.id)
                    & DatasetVersion::version_label.eq(form.version_label.as_str()),
            )
            .exists()
            .await?;
        if duplicate {
            return Err(conflict("This version label already exists for this dataset."));
        }

        let previous_version_id = previous_version_id(dataset.id).await?;
        let version = create!(DatasetVersion {
            dataset_id: dataset.id,
            created_by_id: user.id,
            version_label: &form.version_label,
            description: &form.description,
            published_at: None::<Timestamp>,
            previous_version_id,
        })
        .await?;

        Ok(version)
    })
    .await?;

    Ok(Created(DatasetVersionView::new(&version)))
}

pub async fn publish(
    Authenticated(user): Authenticated<User>,
    dataset: Dataset,
    dataset_version: DatasetVersion,
) -> laravel::Result<Json<DatasetVersionView>> {
    let dataset_id = dataset.id;
    let version_id = dataset_version.id;
    let version = db::transaction(async |_| {
        let dataset = Dataset::query()
            .filter(Dataset::id.eq(dataset_id) & Dataset::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(DatasetPolicy::update, &dataset).await?;

        if dataset.status == DatasetStatus::Archived {
            return Err(conflict("Versions cannot be published in an archived dataset."));
        }

        let mut version = DatasetVersion::query()
            .filter(DatasetVersion::id.eq(version_id) & DatasetVersion::dataset_id.eq(dataset.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if version.published_at.is_some() {
            return Err(conflict("This dataset version is already sealed."));
        }

        update!(version {
            published_at: Some(laravel::now().timestamp()),
        })
        .await?;

        Ok(version)
    })
    .await?;

    Ok(Json(DatasetVersionView::new(&version)))
}

pub async fn store_resource(
    Authenticated(user): Authenticated<User>,
    dataset: Dataset,
    dataset_version: DatasetVersion,
    Valid(form): Valid<CreateDatasetResource>,
) -> laravel::Result<Created<DatasetResourceView>> {
    laravel::abort_if(dataset_version.dataset_id != dataset.id, 404)?;
    if form.storage_path.is_none() && form.download_url.is_none() {
        invalid!(download_url => "Either storage_path or download_url is required.");
    }
    let Some(normalized_checksum) = checksum::normalize(&form.checksum) else {
        invalid!(
            checksum => "The checksum must use sha256:<64 hex characters>, sha512:<128 hex characters>, or md5:<32 hex characters>."
        );
    };

    let dataset_id = dataset.id;
    let version_id = dataset_version.id;
    let resource = db::transaction(async |_| {
        let dataset = Dataset::query()
            .filter(Dataset::id.eq(dataset_id) & Dataset::deleted_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;
        user.authorize(DatasetPolicy::update, &dataset).await?;

        if dataset.status == DatasetStatus::Archived {
            return Err(conflict("Resources cannot be added to an archived dataset."));
        }

        let version = DatasetVersion::query()
            .filter(DatasetVersion::id.eq(version_id) & DatasetVersion::dataset_id.eq(dataset.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if version.published_at.is_some() {
            return Err(conflict("Sealed dataset versions are immutable."));
        }

        let resource = create!(DatasetResource {
            dataset_version_id: version.id,
            name: &form.name,
            description: &form.description,
            format: form.format,
            mime_type: &form.mime_type,
            storage_path: &form.storage_path,
            download_url: &form.download_url,
            size_bytes: form.size_bytes,
            checksum: Some(&normalized_checksum),
        })
        .await?;

        Ok(resource)
    })
    .await?;

    Ok(Created(DatasetResourceView::new(dataset_id, &resource)))
}

pub async fn download_resource(
    dataset: Dataset,
    dataset_version: DatasetVersion,
    dataset_resource: DatasetResource,
    request: Request,
) -> laravel::Result<Response> {
    authorize_resource_access(&dataset, &dataset_version, &dataset_resource, &request).await?;

    if let Some(path) = dataset_resource.storage_path.as_deref() {
        let mut file = storage::download(path)?.name(&dataset_resource.name);
        if let Some(mime_type) = dataset_resource.mime_type.as_deref() {
            file = file.content_type(mime_type);
        }
        return Ok(file.into_response());
    }

    if let Some(url) = dataset_resource.download_url.as_deref() {
        return Ok(Redirect::to(url).into_response());
    }

    laravel::abort!(404, "This resource has no downloadable location.");
}

pub async fn verify_resource(
    dataset: Dataset,
    dataset_version: DatasetVersion,
    dataset_resource: DatasetResource,
    request: Request,
) -> laravel::Result<Json<ResourceVerification>> {
    authorize_resource_access(&dataset, &dataset_version, &dataset_resource, &request).await?;

    let Some(raw_checksum) = dataset_resource.checksum.as_deref() else {
        return Err(conflict("This resource has no declared checksum."));
    };
    let Some((algorithm, expected_hex)) = checksum::parse(raw_checksum) else {
        return Err(conflict("This resource has a malformed checksum."));
    };
    let declared_checksum = format!("{}:{expected_hex}", algorithm.label());

    if let Some(path) = dataset_resource.storage_path.as_deref() {
        if !storage::exists(path).await? {
            laravel::abort!(404, "The stored resource file was not found.");
        }

        let mut file = storage::read_stream(path).await?;
        let mut hasher = ChecksumHasher::new(algorithm);
        let mut actual_size = 0u64;
        while let Some(chunk) = file.stream.next().await {
            let chunk = chunk?;
            actual_size += chunk.len() as u64;
            hasher.update(&chunk);
        }
        let actual_checksum = format!("{}:{}", algorithm.label(), hasher.finalize());
        let checksum_matches = actual_checksum == declared_checksum;
        let size_matches = dataset_resource
            .size_bytes
            .map(|declared| declared >= 0 && declared as u64 == actual_size);
        let verified = checksum_matches && size_matches.unwrap_or(true);

        return Ok(Json(ResourceVerification {
            resource_id: dataset_resource.id,
            dataset_version_id: dataset_resource.dataset_version_id,
            verification_method: "local_storage",
            checksum_algorithm: algorithm.label().to_owned(),
            declared_checksum,
            actual_checksum: Some(actual_checksum),
            checksum_matches: Some(checksum_matches),
            declared_size_bytes: dataset_resource.size_bytes,
            actual_size_bytes: Some(actual_size),
            size_matches,
            verified: Some(verified),
            note: None,
        }));
    }

    Ok(Json(ResourceVerification {
        resource_id: dataset_resource.id,
        dataset_version_id: dataset_resource.dataset_version_id,
        verification_method: "external_url",
        checksum_algorithm: algorithm.label().to_owned(),
        declared_checksum,
        actual_checksum: None,
        checksum_matches: None,
        declared_size_bytes: dataset_resource.size_bytes,
        actual_size_bytes: None,
        size_matches: None,
        verified: None,
        note: Some(
            "External resources are not fetched by the server; download the resource and compare the declared checksum."
                .to_owned(),
        ),
    }))
}

#[derive(Serialize)]
struct ManifestDataset {
    id: u64,
    title: String,
    slug: String,
    status: DatasetStatus,
    origin: DatasetOrigin,
    source_url: Option<String>,
    organization_id: Option<u64>,
    license_id: Option<u64>,
    information_request_id: Option<u64>,
    organization: Option<PublicOrganization>,
    license: Option<PublicLicense>,
}

pub async fn manifest(
    dataset: Dataset,
    dataset_version: DatasetVersion,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let viewer = optional_user(&request).await?;
    DatasetPolicy::view(viewer.as_ref(), &dataset).authorize()?;
    laravel::abort_if(dataset_version.dataset_id != dataset.id, 404)?;

    let include_unsealed = can_view_unsealed(viewer.as_ref(), &dataset);
    if dataset_version.published_at.is_none() && !include_unsealed {
        laravel::abort!(404, "This dataset version is not public.");
    }

    let version = DatasetVersion::query()
        .filter(DatasetVersion::id.eq(dataset_version.id) & DatasetVersion::dataset_id.eq(dataset.id))
        .with(DatasetVersion::resources)
        .first_or_fail()
        .await?;
    let version_view = DatasetVersionView::new(&version);
    let predecessor = if let Some(previous_id) = version.previous_version_id {
        visible_version_summary(previous_id, dataset.id, include_unsealed).await?
    } else {
        None
    };
    let successor = next_version_summary(version.id, dataset.id, include_unsealed).await?;

    let organization = match dataset.organization_id {
        Some(id) => Organization::query()
            .filter(Organization::id.eq(id) & Organization::deleted_at.is_null())
            .first()
            .await?
            .map(PublicOrganization::from),
        None => None,
    };
    let license = match dataset.license_id {
        Some(id) => License::query()
            .filter(License::id.eq(id))
            .first()
            .await?
            .map(PublicLicense::from),
        None => None,
    };
    let manifest_dataset = ManifestDataset {
        id: dataset.id,
        title: dataset.title.clone(),
        slug: dataset.slug.clone(),
        status: dataset.status,
        origin: dataset.origin,
        source_url: dataset.source_url.clone(),
        organization_id: dataset.organization_id,
        license_id: dataset.license_id,
        information_request_id: dataset.information_request_id,
        organization,
        license,
    };

    Ok(Json(json!({
        "dataset": manifest_dataset,
        "version": version_view,
        "sealed": version.published_at.is_some(),
        "predecessor": predecessor,
        "successor": successor,
        "resources": version_view.resources,
    })))
}

async fn previous_version_id(dataset_id: u64) -> laravel::Result<Option<u64>> {
    let published = DatasetVersion::query()
        .filter(DatasetVersion::dataset_id.eq(dataset_id) & DatasetVersion::published_at.is_not_null())
        .order_by(DatasetVersion::published_at.desc())
        .order_by(DatasetVersion::id.desc())
        .first()
        .await?;
    if let Some(version) = published {
        return Ok(Some(version.id));
    }

    let latest = DatasetVersion::query()
        .filter(DatasetVersion::dataset_id.eq(dataset_id))
        .order_by(DatasetVersion::created_at.desc())
        .order_by(DatasetVersion::id.desc())
        .first()
        .await?;

    Ok(latest.map(|version| version.id))
}

async fn visible_version_summary(
    version_id: u64,
    dataset_id: u64,
    include_unsealed: bool,
) -> laravel::Result<Option<DatasetVersionSummary>> {
    let mut query =
        DatasetVersion::query().filter(DatasetVersion::id.eq(version_id) & DatasetVersion::dataset_id.eq(dataset_id));
    if !include_unsealed {
        query = query.filter(DatasetVersion::published_at.is_not_null());
    }

    Ok(query.first().await?.as_ref().map(DatasetVersionSummary::from))
}

async fn next_version_summary(
    version_id: u64,
    dataset_id: u64,
    include_unsealed: bool,
) -> laravel::Result<Option<DatasetVersionSummary>> {
    let mut query = DatasetVersion::query()
        .filter(DatasetVersion::dataset_id.eq(dataset_id) & DatasetVersion::previous_version_id.eq(version_id));
    if !include_unsealed {
        query = query.filter(DatasetVersion::published_at.is_not_null());
    }

    Ok(query
        .order_by(DatasetVersion::created_at)
        .order_by(DatasetVersion::id)
        .first()
        .await?
        .as_ref()
        .map(DatasetVersionSummary::from))
}

async fn authorize_resource_access(
    dataset: &Dataset,
    dataset_version: &DatasetVersion,
    dataset_resource: &DatasetResource,
    request: &Request,
) -> laravel::Result<()> {
    let viewer = optional_user(request).await?;
    DatasetPolicy::view(viewer.as_ref(), dataset).authorize()?;
    laravel::abort_if(dataset_version.dataset_id != dataset.id, 404)?;
    laravel::abort_if(dataset_resource.dataset_version_id != dataset_version.id, 404)?;

    let include_unsealed = can_view_unsealed(viewer.as_ref(), dataset);
    if dataset_version.published_at.is_none() && !include_unsealed {
        laravel::abort!(404, "This dataset version is not public.");
    }

    Ok(())
}
