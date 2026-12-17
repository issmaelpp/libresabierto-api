use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

mod licenses;
mod organizations;

pub use licenses::licenses;
pub use organizations::organizations;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    licenses().await?;
    organizations().await?;

    User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        }),
    )
    .await?;

    Ok(())
}
