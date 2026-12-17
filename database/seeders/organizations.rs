use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Organization, OrganizationKind};

struct OrganizationSeed {
    name: &'static str,
    slug: &'static str,
    kind: OrganizationKind,
    parent: Option<&'static str>,
    website: Option<&'static str>,
    description: Option<&'static str>,
}

const ORGANIZATIONS: &[OrganizationSeed] = &[
    OrganizationSeed {
        name: "Gobierno de Chile",
        slug: "gobierno-de-chile",
        kind: OrganizationKind::State,
        parent: None,
        website: Some("https://www.gob.cl"),
        description: Some("Administración central del Estado de Chile."),
    },
    OrganizationSeed {
        name: "Ministerio de Hacienda",
        slug: "ministerio-de-hacienda",
        kind: OrganizationKind::State,
        parent: Some("gobierno-de-chile"),
        website: Some("https://www.hacienda.cl"),
        description: Some("Ministerio encargado de las finanzas públicas y el presupuesto."),
    },
    OrganizationSeed {
        name: "Consejo para la Transparencia",
        slug: "consejo-para-la-transparencia",
        kind: OrganizationKind::State,
        parent: Some("gobierno-de-chile"),
        website: Some("https://www.consejotransparencia.cl"),
        description: Some(
            "Organismo autónomo que promueve la transparencia y garantiza el acceso a la información pública.",
        ),
    },
    OrganizationSeed {
        name: "Instituto Nacional de Estadísticas",
        slug: "instituto-nacional-de-estadisticas",
        kind: OrganizationKind::State,
        parent: Some("gobierno-de-chile"),
        website: Some("https://www.ine.gob.cl"),
        description: Some("Organismo responsable de producir las estadísticas oficiales de Chile."),
    },
    OrganizationSeed {
        name: "Biblioteca del Congreso Nacional",
        slug: "biblioteca-del-congreso-nacional",
        kind: OrganizationKind::State,
        parent: None,
        website: Some("https://www.bcn.cl"),
        description: Some("Organismo que provee información legislativa y jurídica."),
    },
    OrganizationSeed {
        name: "Municipalidad de Santiago",
        slug: "municipalidad-de-santiago",
        kind: OrganizationKind::Municipality,
        parent: None,
        website: Some("https://www.munistgo.cl"),
        description: Some("Gobierno local de la comuna de Santiago."),
    },
    OrganizationSeed {
        name: "Universidad de Chile",
        slug: "universidad-de-chile",
        kind: OrganizationKind::University,
        parent: None,
        website: Some("https://www.uchile.cl"),
        description: Some("Universidad estatal chilena."),
    },
    OrganizationSeed {
        name: "Fundación Ciudadano Inteligente",
        slug: "fundacion-ciudadano-inteligente",
        kind: OrganizationKind::Ngo,
        parent: None,
        website: Some("https://ciudadanointeligente.org"),
        description: Some("Organización de la sociedad civil dedicada a la transparencia y los datos abiertos."),
    },
    OrganizationSeed {
        name: "Banco Mundial",
        slug: "banco-mundial",
        kind: OrganizationKind::International,
        parent: None,
        website: Some("https://www.worldbank.org"),
        description: Some("Organismo internacional que publica datos económicos y de desarrollo."),
    },
    OrganizationSeed {
        name: "Comunidad de Datos Abiertos",
        slug: "comunidad-de-datos-abiertos",
        kind: OrganizationKind::Community,
        parent: None,
        website: None,
        description: Some("Colectivo comunitario que promueve la reutilización de datos públicos."),
    },
];

/// Seed the hierarchy of public and community organizations.
#[seeder]
pub async fn organizations() -> laravel::Result<()> {
    for seed in ORGANIZATIONS {
        let parent_id = match seed.parent {
            Some(parent_slug) => Some(
                Organization::query()
                    .filter(Organization::slug.eq(parent_slug))
                    .first_or_fail()
                    .await?
                    .id,
            ),
            None => None,
        };

        Organization::update_or_create(
            Organization::slug.eq(seed.slug),
            create!(Organization {
                name: seed.name,
                slug: seed.slug,
                kind: seed.kind,
                parent_id,
                website: seed.website.map(str::to_owned),
                description: seed.description.map(str::to_owned),
            }),
        )
        .await?;
    }

    Ok(())
}
