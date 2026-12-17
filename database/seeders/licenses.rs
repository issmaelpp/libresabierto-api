use laravel::db::seeder;
use laravel::model::create;

use crate::models::License;

struct LicenseSeed {
    name: &'static str,
    spdx_id: &'static str,
    url: &'static str,
    allows_commercial_use: bool,
    allows_modifications: bool,
}

const LICENSES: &[LicenseSeed] = &[
    LicenseSeed {
        name: "Creative Commons Attribution 4.0 International",
        spdx_id: "CC-BY-4.0",
        url: "https://creativecommons.org/licenses/by/4.0/",
        allows_commercial_use: true,
        allows_modifications: true,
    },
    LicenseSeed {
        name: "Creative Commons Attribution-ShareAlike 4.0 International",
        spdx_id: "CC-BY-SA-4.0",
        url: "https://creativecommons.org/licenses/by-sa/4.0/",
        allows_commercial_use: true,
        allows_modifications: true,
    },
    LicenseSeed {
        name: "Creative Commons Attribution-NonCommercial 4.0 International",
        spdx_id: "CC-BY-NC-4.0",
        url: "https://creativecommons.org/licenses/by-nc/4.0/",
        allows_commercial_use: false,
        allows_modifications: true,
    },
    LicenseSeed {
        name: "Creative Commons Zero v1.0 Universal",
        spdx_id: "CC0-1.0",
        url: "https://creativecommons.org/publicdomain/zero/1.0/",
        allows_commercial_use: true,
        allows_modifications: true,
    },
    LicenseSeed {
        name: "Open Data Commons Open Database License v1.0",
        spdx_id: "ODbL-1.0",
        url: "https://opendatacommons.org/licenses/odbl/1-0/",
        allows_commercial_use: true,
        allows_modifications: true,
    },
    LicenseSeed {
        name: "Open Data Commons Attribution License v1.0",
        spdx_id: "ODC-By-1.0",
        url: "https://opendatacommons.org/licenses/by/1-0/",
        allows_commercial_use: true,
        allows_modifications: true,
    },
    LicenseSeed {
        name: "Open Data Commons Public Domain Dedication and License v1.0",
        spdx_id: "PDDL-1.0",
        url: "https://opendatacommons.org/licenses/pddl/1-0/",
        allows_commercial_use: true,
        allows_modifications: true,
    },
];

/// Seed the reference catalog of open-data licenses.
#[seeder]
pub async fn licenses() -> laravel::Result<()> {
    for seed in LICENSES {
        License::update_or_create(
            License::spdx_id.eq(seed.spdx_id),
            create!(License {
                name: seed.name,
                spdx_id: Some(seed.spdx_id.to_owned()),
                url: Some(seed.url.to_owned()),
                allows_commercial_use: seed.allows_commercial_use,
                allows_modifications: seed.allows_modifications,
            }),
        )
        .await?;
    }

    Ok(())
}
