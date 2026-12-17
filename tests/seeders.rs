use app::models::{License, Organization, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn organizations_and_licenses_seeders_are_idempotent(_app: Application) -> laravel::Result<()> {
    seeders::database().await?;

    let organization_count = Organization::query().count().await?;
    let license_count = License::query().count().await?;
    let user_count = User::query().count().await?;

    assert!(organization_count > 0);
    assert!(license_count > 0);

    seeders::database().await?;
    seeders::organizations().await?;
    seeders::licenses().await?;

    assert_eq!(Organization::query().count().await?, organization_count);
    assert_eq!(License::query().count().await?, license_count);
    assert_eq!(User::query().count().await?, user_count);

    let ministry = Organization::first_where(Organization::slug.eq("ministerio-de-hacienda"))
        .await?
        .expect("seeded ministry exists");
    assert!(ministry.parent_id.is_some());

    let license = License::first_where(License::spdx_id.eq("CC-BY-4.0"))
        .await?
        .expect("seeded license exists");
    assert!(license.allows_commercial_use);
    assert!(license.allows_modifications);

    Ok(())
}
