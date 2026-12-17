use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::str::Str;
use laravel::validation::invalid;

use crate::models::{
    Category, CategoryPolicy, License, LicensePolicy, Organization, OrganizationKind, OrganizationPolicy, Tag, TagPolicy,
    User, Zone, ZoneKind, ZonePolicy,
};
use crate::support::ensure_not_deleted;

#[laravel::input]
#[validate(authorize(ZonePolicy::manage))]
pub struct CreateZone {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    #[validate(required)]
    kind: ZoneKind,
    parent_id: Option<u64>,
    #[validate(max_length(2_000))]
    description: Option<String>,
}

#[laravel::input]
#[validate(authorize(CategoryPolicy::manage))]
pub struct CreateCategory {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    #[validate(max_length(2_000))]
    description: Option<String>,
}

#[laravel::input]
#[validate(authorize(TagPolicy::create))]
pub struct CreateTag {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(100))]
    slug: Option<String>,
}

#[laravel::input]
#[validate(authorize(OrganizationPolicy::manage))]
pub struct CreateOrganization {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255))]
    slug: Option<String>,
    #[validate(required)]
    kind: OrganizationKind,
    parent_id: Option<u64>,
    #[validate(url, max_length(500))]
    website: Option<String>,
    #[validate(max_length(2_000))]
    description: Option<String>,
}

#[laravel::input]
#[validate(authorize(LicensePolicy::manage))]
pub struct CreateLicense {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(100), unique(License::spdx_id))]
    spdx_id: Option<String>,
    #[validate(url, max_length(500))]
    url: Option<String>,
    #[serde(default = "default_true")]
    allows_commercial_use: bool,
    #[serde(default = "default_true")]
    allows_modifications: bool,
}

fn default_true() -> bool {
    true
}

pub async fn zones_index() -> laravel::Result<Json<Paginator<Zone>>> {
    let zones = Zone::query()
        .filter(Zone::deleted_at.is_null())
        .order_by(Zone::name)
        .order_by(Zone::id)
        .paginate(50)
        .await?;

    Ok(Json(zones))
}

pub async fn zones_store(
    Authenticated(_user): Authenticated<User>,
    Valid(form): Valid<CreateZone>,
) -> laravel::Result<Created<Zone>> {
    if let Some(parent_id) = form.parent_id
        && !Zone::query()
            .filter(Zone::id.eq(parent_id) & Zone::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(parent_id => "The selected parent zone is invalid.");
    }

    let slug = form.slug.unwrap_or_else(|| form.name.slug());
    if Zone::query()
        .filter(Zone::slug.eq(slug.as_str()) & Zone::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The zone slug has already been taken.");
    }

    let zone = create!(Zone {
        name: &form.name,
        slug: &slug,
        kind: form.kind,
        parent_id: form.parent_id,
        description: &form.description,
    })
    .await?;

    Ok(Created(zone))
}

pub async fn zones_destroy(Authenticated(user): Authenticated<User>, mut zone: Zone) -> laravel::Result<NoContent> {
    user.authorize(ZonePolicy::manage, ()).await?;
    ensure_not_deleted(zone.deleted_at)?;

    update!(zone {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}

pub async fn categories_index() -> laravel::Result<Json<Paginator<Category>>> {
    let categories = Category::query()
        .filter(Category::deleted_at.is_null())
        .order_by(Category::name)
        .order_by(Category::id)
        .paginate(50)
        .await?;

    Ok(Json(categories))
}

pub async fn categories_store(
    Authenticated(_user): Authenticated<User>,
    Valid(form): Valid<CreateCategory>,
) -> laravel::Result<Created<Category>> {
    let slug = form.slug.unwrap_or_else(|| form.name.slug());
    if Category::query()
        .filter(Category::slug.eq(slug.as_str()) & Category::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The category slug has already been taken.");
    }

    let category = create!(Category {
        name: &form.name,
        slug: &slug,
        description: &form.description,
    })
    .await?;

    Ok(Created(category))
}

pub async fn categories_destroy(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
) -> laravel::Result<NoContent> {
    user.authorize(CategoryPolicy::manage, ()).await?;
    ensure_not_deleted(category.deleted_at)?;

    update!(category {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}

pub async fn tags_index() -> laravel::Result<Json<Paginator<Tag>>> {
    let tags = Tag::query().order_by(Tag::name).order_by(Tag::id).paginate(50).await?;

    Ok(Json(tags))
}

pub async fn tags_store(
    Authenticated(_user): Authenticated<User>,
    Valid(form): Valid<CreateTag>,
) -> laravel::Result<Created<Tag>> {
    let slug = form.slug.unwrap_or_else(|| form.name.slug());
    if Tag::query().filter(Tag::slug.eq(slug.as_str())).exists().await? {
        invalid!(slug => "The tag slug has already been taken.");
    }

    let tag = create!(Tag {
        name: &form.name,
        slug: &slug,
    })
    .await?;

    Ok(Created(tag))
}

pub async fn tags_destroy(Authenticated(user): Authenticated<User>, tag: Tag) -> laravel::Result<NoContent> {
    user.authorize(TagPolicy::delete, ()).await?;
    tag.delete().await?;

    Ok(NoContent)
}

pub async fn organizations_index() -> laravel::Result<Json<Paginator<Organization>>> {
    let organizations = Organization::query()
        .filter(Organization::deleted_at.is_null())
        .order_by(Organization::name)
        .order_by(Organization::id)
        .paginate(50)
        .await?;

    Ok(Json(organizations))
}

pub async fn organizations_store(
    Authenticated(_user): Authenticated<User>,
    Valid(form): Valid<CreateOrganization>,
) -> laravel::Result<Created<Organization>> {
    if let Some(parent_id) = form.parent_id
        && !Organization::query()
            .filter(Organization::id.eq(parent_id) & Organization::deleted_at.is_null())
            .exists()
            .await?
    {
        invalid!(parent_id => "The selected parent organization is invalid.");
    }

    let slug = form.slug.unwrap_or_else(|| form.name.slug());
    if Organization::query()
        .filter(Organization::slug.eq(slug.as_str()) & Organization::deleted_at.is_null())
        .exists()
        .await?
    {
        invalid!(slug => "The organization slug has already been taken.");
    }

    let organization = create!(Organization {
        name: &form.name,
        slug: &slug,
        kind: form.kind,
        parent_id: form.parent_id,
        website: &form.website,
        description: &form.description,
    })
    .await?;

    Ok(Created(organization))
}

pub async fn organizations_destroy(
    Authenticated(user): Authenticated<User>,
    mut organization: Organization,
) -> laravel::Result<NoContent> {
    user.authorize(OrganizationPolicy::manage, ()).await?;
    ensure_not_deleted(organization.deleted_at)?;

    update!(organization {
        deleted_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(NoContent)
}

pub async fn licenses_index() -> laravel::Result<Json<Paginator<License>>> {
    let licenses = License::query()
        .order_by(License::name)
        .order_by(License::id)
        .paginate(50)
        .await?;

    Ok(Json(licenses))
}

pub async fn licenses_store(
    Authenticated(_user): Authenticated<User>,
    Valid(form): Valid<CreateLicense>,
) -> laravel::Result<Created<License>> {
    let license = create!(License {
        name: &form.name,
        spdx_id: &form.spdx_id,
        url: &form.url,
        allows_commercial_use: form.allows_commercial_use,
        allows_modifications: form.allows_modifications,
    })
    .await?;

    Ok(Created(license))
}

pub async fn licenses_destroy(
    Authenticated(user): Authenticated<User>,
    license: License,
) -> laravel::Result<NoContent> {
    user.authorize(LicensePolicy::manage, ()).await?;
    license.delete().await?;

    Ok(NoContent)
}
