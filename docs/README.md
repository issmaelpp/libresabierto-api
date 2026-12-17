# Documentación de LibreSabierto API

Este directorio reúne la documentación técnica y de trabajo del repositorio. La idea es que cualquier persona (o vos mismo dentro de unos meses) pueda entender cómo está organizado el proyecto y cómo continuar sin depender de la memoria.

## Empezar por acá

Si vas a hacer un cambio en el código, leé en este orden:

1. [AGENTS.md](../AGENTS.md) — reglas y convenciones del proyecto.
2. [flujo-de-trabajo.md](flujo-de-trabajo.md) — ciclo diario: rama, commits, PR, CI, merge y limpieza.
3. [git-y-commits.md](git-y-commits.md) — nombres de ramas, Conventional Commits, cómo separar commits y cómo construir un módulo de forma ordenada.

## Índice de documentos

| Documento | Para qué sirve |
| --- | --- |
| [esquema-nuevo.md](esquema-nuevo.md) | Resumen del dominio: comunidad, territorio, periodismo, fuentes, datos abiertos, pedidos de información, encuestas, análisis y moderación. |
| [relaciones.md](relaciones.md) | Relaciones entre los modelos principales. |
| [tablas.md](tablas.md) | Detalle de tablas y columnas generadas por las migraciones. |
| [reglas-de-aplicacion.md](reglas-de-aplicacion.md) | Invariantes pendientes que deben respetar los handlers y la lógica de negocio. |
| [git-y-commits.md](git-y-commits.md) | Guía práctica de Git, ramas, commits atómicos, Conventional Commits y organización de un módulo completo. |
| [flujo-de-trabajo.md](flujo-de-trabajo.md) | Procedimiento paso a paso para trabajar solo o en equipo: tareas, PRs, revisión, CI, merge y tareas pendientes actuales. |

## Resumen del flujo diario

```bash
# 1. Partir siempre de main actualizado
git switch main
git pull --ff-only

# 2. Crear una rama corta para el objetivo
git switch -c fix/auth-register-status

# 3. Hacer cambios pequeños y verificarlos
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# 4. Revisar qué vamos a commitear
git status
git diff
git diff --staged

# 5. Commitear con Conventional Commits en inglés
git add -p
git commit -m "fix(auth): align registration test with 201 status"

# 6. Subir la rama y crear el PR
git push -u origin fix/auth-register-status

# 7. Después del merge, volver a main y actualizar
git switch main
git pull --ff-only
```

## Estado histórico de la organización

Los cambios que estaban acumulados sin commit se separaron en una cadena de PRs apilados:

| PR | Rama | Contenido |
| --- | --- | --- |
| #1 | `feat/domain-foundation` | Migraciones, modelos/políticas y acciones de dominio. |
| #2 | `feat/authentication` | JWT, registro/login/logout, verificación de email y mail. |
| #3 | `feat/information-requests` | Endpoints y pruebas de pedidos de información. |
| #4 | `feat/account-lifecycle` | Handlers de cuenta, perfil, email, anonimización y tokens. |
| #5 | `feat/catalog-seeders` | Seeders de licencias y organizaciones. |
| #6 | `wip/domain-handlers` | Configuración HMAC y handlers WIP aún no enrutados. |
| #7 | `docs/domain-documentation` | Documentación del dominio, reglas de aplicación y esta guía de trabajo. |

Estas ramas eran apiladas porque compartían migraciones, modelos y archivos de configuración. Eso fue útil para ordenar trabajo viejo, pero **no es el flujo recomendado para el día a día**: a partir de ahora conviene usar ramas cortas desde `main`, con un objetivo claro cada una.

## Notas importantes

- `main` debe representar siempre el estado integrado y funcional del proyecto.
- Una rama debe contener solo el trabajo de un objetivo; si el objetivo es grande, se divide en PRs más chicos.
- Los commits y PRs usan Conventional Commits en inglés, por ejemplo `feat(auth): ...`, `fix(api): ...`, `docs: ...`.
- `docs/temp/` está ignorado por Git para notas locales o transcripts; no se versiona.
