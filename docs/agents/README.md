---
id: DOC-readme
type: navigation
status: declared
updated: 2026-12-23
---

# Base de conocimiento de datos — libresabierto-api

Documentación del esquema de base de datos y de los modelos, reconstruida para ser consumida por agentes de IA.
No está pensada para lectura lineal: cada archivo es una unidad recuperable de forma independiente.

Alcance: 14 migraciones, 45 tablas, 36 modelos, 70 claves foráneas, 100 relaciones declaradas, 28 enums.

## Reglas para el agente

1. Abrí solo el archivo que responde tu pregunta. Si no sabés cuál, usá la tabla de enrutamiento o los índices (`db/entities/index.md`, `db/domains/index.md`, `db/relations/index.md`, `gaps/index.md`).
2. Todo dato tiene estado de verificación: `declared` (textual en la fuente), `derived` (combinación de datos de la fuente), `inferred` (interpretación, requiere verificación), `unknown` (no determinable).
3. Todas las fichas tienen `verified_against_code: false`: el contenido se reconstruyó desde documentación previa, **no** desde `database/migrations/` ni `src/models/`. Verificá en código antes de una migración o un borrado.
4. Si una ficha referencia `GAP-###`, esa relación, restricción o comportamiento **no está confirmado**. No lo asumas.
5. "Relación declarada" ≠ "FK existente". `db/relations/matrix.md` lista lo que declaran los modelos; `db/relations/fk-graph.md` lista lo que impone el esquema.
6. Los nombres técnicos están en inglés y son literales. No los traduzcas al escribir código.

## Enrutamiento por pregunta

| Pregunta | Archivo |
|---|---|
| ¿Qué columnas, tipos y restricciones tiene `articles`? | `db/entities/journalism/articles.md` |
| ¿Qué relación hay entre `Article` y `User`? | `db/entities/journalism/articles.md` §Relaciones declaradas |
| ¿Qué tablas dependen de `datasets`? | `db/relations/fk-graph.md` (filtrar por tabla padre) |
| ¿Qué migración agregó `sources.organization_id`? | `db/migrations/index.md` → `MIG-2026_12_15_000004` |
| ¿Qué ocurre al eliminar un `user`? | `guides/delete-semantics.md` |
| ¿Qué modelos intervienen en encuestas? | `db/domains/surveys.md` |
| ¿Cómo se conectan análisis y versiones de dataset? | `db/entities/analysis/analysis_dataset_versions.md` y `db/relations/pivots.md` |
| ¿Valores posibles de un enum? | `db/enums.md` |
| ¿Qué CHECK o UNIQUE parcial existe? | `db/constraints.md` |
| ¿Qué falta o es ambiguo? | `gaps/index.md` |
| ¿Cómo agrego una migración o una relación? | `guides/add-migration.md`, `guides/modify-entity.md` |
| ¿Qué es un "claim", "dataset", "analysis"? | `domains.md` |

## Orden de lectura recomendado

1. `conventions.md` — IDs, frontmatter y estados.
2. `domains.md` — mapa funcional.
3. `db/overview.md` — patrones globales del esquema.
4. La ficha de entidad concreta.
5. `db/relations/*` solo si la tarea cruza entidades.

## Estructura

| Directorio | Contenido |
|---|---|
| `db/entities/` | Una ficha por tabla/modelo (45) |
| `db/domains/` | Vista por dominio con diagrama ER |
| `db/migrations/` | Ledger de migraciones (14) |
| `db/relations/` | Matriz de relaciones, grafo de FKs, pivotes, polimórficas |
| `db/enums.md` | Todos los enums |
| `db/constraints.md` | UNIQUE, parciales, CHECK e índices |
| `gaps/` | Vacíos, contradicciones y ambigüedades |
| `guides/` | Recetas de trabajo |

## Protocolo de consulta y respuesta

1. Identificar qué pregunta debe resolver.
2. Consultar el query-cookbook.md o el índice correspondiente para localizar los documentos necesarios.
3. Leer primero la fuente más específica.
4. Consultar documentos complementarios únicamente cuando la respuesta lo requiera.
5. Respetar los estados de verificación, nulabilidad, tipos y diferencias entre relaciones ORM y FKs.
6. Si falta evidencia, declararlo en lugar de completar los vacíos mediante suposiciones.
7. Detener la lectura cuando la evidencia disponible sea suficiente.
8. No inspeccionar código ni migraciones salvo que la tarea requiera verificar la implementación real.
