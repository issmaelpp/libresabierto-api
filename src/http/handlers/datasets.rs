use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde_json::{Value, json};

use crate::http::guards::optional_user;
use crate::models::{
    Category, Dataset, DatasetOrigin, DatasetPeriodicity, DatasetPolicy, DatasetStatus, DatasetVersion,
    InformationRequest, License, Organization, User, Zone,
};

#[laravel::query]
pub struct DatasetFilters {
    pub status: Option<DatasetStatus>,
    pub organization_id: Option<u64>,
    pub zone_id: Option<u64>,
    pub category_id: Option<u64>,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub include_hidden: bool,
}

#[laravel::input]
#[validate(authorize(DatasetPolicy::create))]
pub struct CreateDataset {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(255))]
    pub slug: Option<String>,
    #[validate(max_length(10_000))]
    pub description: Option<String>,
    pub organization_id: Option<u64>,
    pub license_id: Option<u64>,
    pub zone_id: Option<u64>,
    pub category_id: Option<u64>,
    pub information_request_id: Option<u64>,
    #[serde(default = "default_periodicity")]
    pub periodicity: DatasetPeriodicity,
    #[serde(default = "default_origin")]
    pub origin: DatasetOrigin,
    #[validate(url, max_length(500))]
    pub source_url: Option<String>,
}

fn default_periodicity() -> DatasetPeriodicity {
    DatasetPeriodicity::Unknown
}

fn default_origin() -> DatasetOrigin {
    DatasetOrigin::Other
}

#[laravel::input(fills = Dataset)]
#[validate(authorize(DatasetPolicy::update, route("dataset")))]
pub struct UpdateDataset {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(10_000))]
    pub description: Sometimes<Option<String>>,
    pub organization_id: Sometimes<Option<u64>>,
    pub license_id: Sometimes<Option<u64>>,
    pub zone_id: Sometimes<Option<u64>>,
    pub category_id: Sometimes<Option<u64>>,
    pub information_request_id: Sometimes<Option<u64>>,
    pub periodicity: Sometimes<DatasetPeriodicity>,
    pub origin: Sometimes<DatasetOrigin>,
    #[validate(url, max_length(500))]
    pub source_url: Sometimes<Option<String>>,
}

pub async fn index(
    Query(filters): Query<DatasetFilters>,
    request: Request,
) -> laravel::Result<Json<Paginator<Dataset>>> {
    let viewer = optional_user(&request).await?;
    let mut query = Dataset::query().filter(Dataset::deleted_at.is_null());

    let can_moderate = viewer.as_ref().is_some_and(|u| u.role.can_moderate());
    let can_editorial = viewer.as_ref().is_some_and(|u| u.role.can_publish_editorial());

    if !(can_moderate && filters.include_hidden) {
        query = query.filter(Dataset::hidden_at.is_null());
    }

    if filters.mine {
        let Some(ref user) = viewer else {
            laravel::abort!(401, "Unauthenticated.");
        };
        query = query.filter(Dataset::owner_id.eq(user.id));
        if let Some(status) = filters.status {
            query = query.filter(Dataset::status.eq(status));
        }
    } else if let Some(status) = filters.status {
        if status != DatasetStatus::Published && !can_editorial {
            laravel::abort!(403, "Only editors or administrators may list non-published datasets.");
        }
        query = query.filter(Dataset::status.eq(status));
    } else if !can_editorial {
        query = query.filter(Dataset::status.eq(DatasetStatus::Published));
    }

    if let Some(org_id) = filters.organization_id {
        query = query.filter(Dataset::organization_id.eq(org_id));
    }
    if let Some(zone_id) = filters.zone_id {
        query = query.filter(Dataset::zone_id.eq(zone_id));
    }
    if let Some(category_id) = filters.category_id {
        query = query.filter(Dataset::category_id.eq(category_id));
    }

    let datasets = query
        .order_by(Dataset::published_at.desc())
        .order_by(Dataset::created_at.desc())
        .order_by(Dataset::id.desc())
        .paginate(20)
        .await?
        .with_query_string();

    Ok(Json(datasets))
}

pub async fn show(dataset: Dataset, request: Request) -> laravel::Result<Json<Value>> {
    let viewer = optional_user(&request).await?;
    DatasetPolicy::view(viewer.as_ref(), &dataset).authorize()?;

    let versions = DatasetVersion::query()
        .filter(DatasetVersion::dataset_id.eq(dataset.id))
        .with(DatasetVersion::resources)
        .order_by(DatasetVersion::created_at.desc())
        .order_by(DatasetVersion::id.desc())
        .get()
        .await?;

    Ok(Json(json!({
        "dataset": dataset,
        "versions": versions,
    })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CreateDataset>,
) -> laravel::Result<Created<Dataset>> {
    validate_relations(
        &user,
        form.organization_id,
        form.license_id,
        form.zone_id,
        form.category_id,
        form.information_request_id,
    )
    .await?;

    let slug = form.slug.unwrap_or_else(|| form.title.slug());
    if Dataset::query()
        .filter(Dataset::slug.eq(slug.as_str()) & Dataset::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The dataset slug has already been taken.");
    }

    let dataset = create!(Dataset {
        owner_id: user.id,
        organization_id: form.organization_id,
        license_id: form.license_id,
        zone_id: form.zone_id,
        category_id: form.category_id,
        information_request_id: form.information_request_id,
        title: &form.title,
        slug: &slug,
        description: &form.description,
        status: DatasetStatus::Draft,
        periodicity: form.periodicity,
        origin: form.origin,
        source_url: &form.source_url,
        published_at: None::<Timestamp>,
        hidden_at: None::<Timestamp>,
    })
    .await?;

    Ok(Created(dataset))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut dataset: Dataset,
    Valid(form): Valid<UpdateDataset>,
) -> laravel::Result<Json<Dataset>> {
    let opt = |value: Sometimes<Option<u64>>| match value {
        Sometimes::Present(inner) => inner,
        Sometimes::Missing => None,
    };
    validate_relations(
        &user,
        opt(form.organization_id),
        opt(form.license_id),
        opt(form.zone_id),
        opt(form.category_id),
        opt(form.information_request_id),
    )
    .await?;

    update!(dataset { ..form }).await?;

    Ok(Json(dataset))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut dataset: Dataset) -> laravel::Result<NoContent> {
    user.authorize(DatasetPolicy::delete, &dataset).await?;

    update!(dataset {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}

async fn validate_relations(
    actor: &User,
    organization_id: Option<u64>,
    license_id: Option<u64>,
    zone_id: Option<u64>,
    category_id: Option<u64>,
    information_request_id: Option<u64>,
) -> laravel::Result<()> {
    if let Some(org_id) = organization_id
        && !Organization::query()
            .filter(Organization::id.eq(org_id) & Organization::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(organization_id => "The selected organization is invalid.");
    }
    if let Some(lic_id) = license_id
        && !License::query().filter(License::id.eq(lic_id)).exists().await?
    {
        invalid!(license_id => "The selected license is invalid.");
    }
    if let Some(z_id) = zone_id
        && !Zone::query()
            .filter(Zone::id.eq(z_id) & Zone::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(zone_id => "The selected zone is invalid.");
    }
    if let Some(cat_id) = category_id
        && !Category::query()
            .filter(Category::id.eq(cat_id) & Category::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(category_id => "The selected category is invalid.");
    }
    if let Some(req_id) = information_request_id {
        let mut query = InformationRequest::query()
            .filter(InformationRequest::id.eq(req_id) & InformationRequest::deleted_at.is_null());
        if !actor.role.can_moderate() {
            query =
                query.filter(InformationRequest::requester_id.eq(actor.id) & InformationRequest::hidden_at.is_null());
        }
        if !query.exists().await? {
            invalid!(information_request_id => "The selected information request is invalid.");
        }
    }

    Ok(())
}
