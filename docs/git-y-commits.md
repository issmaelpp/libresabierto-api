# Git y Conventional Commits

Esta guía explica cómo usamos Git en este repositorio a partir de ahora y deja registro de cómo se organizó el trabajo acumulado inicialmente.

## 1. Modelo mental básico

- Un **commit** es una foto inmutable de un cambio lógico. Debe tener un mensaje que explique el *qué* y, si hace falta, el *por qué*.
- Una **rama** es un puntero móvil a una línea de commits. Sirve para trabajar sin afectar `main`.
- `main` es la rama integrada del proyecto. Debe estar siempre en un estado compilable y con la mayor cantidad de pruebas posible en verde.
- `origin` es el remoto en GitHub. `origin/main` es la referencia remota de la rama `main`.
- Un **PR (Pull Request)** es la propuesta de integrar una rama a otra. Ahí se ve el diff, corren los checks de CI y se revisa el cambio.
- Una rama contiene **todos los commits de su base más los propios**. Por ejemplo, en la limpieza inicial `feat/authentication` contenía foundation + autenticación.

## 2. Reglas de oro

1. **No trabajar directamente en `main`** salvo operaciones administrativas muy puntuales (por ejemplo, actualizar `main` después de un merge). Para cualquier cambio de código o documentación, crear una rama.
2. **Partir siempre de `main` actualizado**:
   ```bash
   git switch main
   git pull --ff-only
   git switch -c fix/auth-register-status
   ```
3. **Una rama = un objetivo**. Si una rama empieza a resolver dos problemas distintos, es mejor dividirla.
4. **Commits chicos y atómicos**: cada commit idealmente compila y representa una idea. No mezclar cambios de comportamiento con formateo o refactors grandes.
5. **Conventional Commits en inglés** para commits y títulos de PR.
6. **No commitear secretos**: `.env`, tokens, contraseñas ni claves. Revisar `git status` y `git diff --staged` antes de commitear.
7. **Verificar antes de subir**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test` (o al menos los checks que correspondan al cambio).
8. **No reescribir historia compartida**: evitar `git push --force` sobre `main` o ramas donde trabaje otra persona. Si se hace rebase de una rama propia con PR abierto, usar `git push --force-with-lease`.

## 3. Cómo se organizó el trabajo acumulado

El trabajo inicial se separó en una cadena de ramas apiladas y PRs:

1. `feat/domain-foundation`: migraciones, dependencias, modelos/políticas y acciones.
2. `feat/authentication`: autenticación JWT, mail y tests de auth.
3. `feat/information-requests`: endpoints y tests de pedidos de información.
4. `feat/account-lifecycle`: handlers de cuenta y tokens.
5. `feat/catalog-seeders`: seeders y test de idempotencia.
6. `wip/domain-handlers`: handlers WIP de otros dominios y configuración HMAC.
7. `docs/domain-documentation`: documentación del dominio, reglas y esta guía.

Lecciones útiles de esa experiencia:

- Cuando hay cambios acumulados que se tocan entre sí (migraciones, modelos compartidos), conviene construir una **base** primero y apilar PRs dependientes con commits claros.
- Para el trabajo nuevo, preferir **ramas cortas** desde `main` antes que cadenas largas de ramas permanentes.
- Un archivo WIP no debería quedar indefinidamente en `main` sin rutas ni pruebas; si se sube como borrador, marcarlo claramente como draft/WIP y completarlo en una rama derivada.
- Al mergear PRs apilados, hay que **retargetear cada PR a `main`** en orden, o mergear de abajo hacia arriba, para que los cambios no queden solo en una rama intermedia.

## 4. Convención de nombres de ramas

Formato recomendado: `tipo/scope-descripcion-corta` en minúsculas y con guiones.

| Tipo | Cuándo usarla | Ejemplo |
| --- | --- | --- |
| `feat/` | Nueva funcionalidad visible o módulo nuevo. | `feat/articles-module` |
| `fix/` | Corrección de un bug. | `fix/auth-register-status` |
| `docs/` | Solo documentación. | `docs/git-workflow` |
| `refactor/` | Cambio interno sin cambiar comportamiento. | `refactor/auth-token-guard` |
| `test/` | Solo agregar o corregir pruebas. | `test/information-requests` |
| `chore/` | Mantenimiento, configuración menor, tareas. | `chore/gitignore-temp-docs` |
| `build/` | Dependencias o configuración de build. | `build/crypto-dependencies` |
| `ci/` | Cambios en workflows de CI. | `ci/cache-cargo` |
| `perf/` | Mejora de rendimiento. | `perf/list-information-requests` |

Scopes habituales del dominio: `auth`, `accounts`, `tokens`, `information-requests`, `seeders`, `articles`, `datasets`, `surveys`, `analyses`, `moderation`, `catalogs`, `openapi`, `database`, `models`, `actions`, `api`, `docs`, `ci`, `deps`.

## 5. Conventional Commits

Formato:

```text
<tipo>(<scope>): <descripción en inglés, imperativa y breve>

<cuerpo opcional: qué cambió y por qué>

<footer opcional: referencias, breaking changes>
```

Reglas prácticas:

- Escribir la descripción en **inglés**, en imperativo (`add`, `fix`, `update`, no `added`/`adds`), en minúsculas y sin punto final.
- Titular corto: apuntar a 72 caracteres o menos.
- Si el cambio rompe compatibilidad, usar `feat!:` o `fix!:` y explicar `BREAKING CHANGE:` en el footer.
- El scope es opcional pero ayuda mucho; usarlo cuando el dominio es claro.
- El cuerpo es opcional; si la decisión no es obvia, explicar el contexto/por qué.

Tipos permitidos:

| Tipo | Descripción |
| --- | --- |
| `feat` | Nueva funcionalidad. |
| `fix` | Bug fix. |
| `docs` | Documentación. |
| `style` | Cambios de formato sin lógica. |
| `refactor` | Reestructuración sin cambio de comportamiento. |
| `test` | Pruebas. |
| `build` | Dependencias o build. |
| `ci` | CI/configuración de integración. |
| `chore` | Tareas menores que no encajan en otro tipo. |
| `perf` | Rendimiento. |

Ejemplos buenos:

```text
feat(articles): add article comments endpoints
fix(auth): return 201 on registration
test(seeders): verify catalog seeder idempotency
docs: document domain schema and relationships
build(deps): add cryptographic dependencies
refactor(api): extract ownership checks
```

Ejemplos a evitar:

```text
update code
cambios varios
WIP
fixed stuff
feat: added many things
```

## 6. Cómo separar commits dentro de una rama

Un muy buen hábito es preparar commits por capas o por intención:

1. `feat(database): add ... schema`
2. `feat(models): add ... models and policies`
3. `feat(actions): add ... domain actions`
4. `feat(api): add ... handlers`
5. `feat(routes): wire ... endpoints`
6. `test(...): cover ...`
7. `docs: document ...`

No siempre hay que hacer los 7 commits, pero el orden ayuda a que cada commit tenga sentido y sea fácil de revisar.

Para elegir qué va en cada commit:

```bash
git status
git diff                    # cambios no staged
git add -p                  # seleccionar hunks interactivamente
git diff --staged           # revisar exactamente lo que se va a commitear
git commit -m "feat(models): add article and dataset models"
```

Si se cometió un error antes de pushear:

```bash
git commit --amend          # corregir el último commit local
```

Si el commit ya está pusheado en una rama propia, evitar `amend`/`reset`+force salvo que sea necesario y se use `--force-with-lease`.

## 7. Ejemplo: construir un módulo completo de forma ordenada

Supongamos que vamos a completar el módulo de artículos (que hoy tiene handlers WIP). Un camino profesional:

1. **Estudiar el dominio y reglas**
   - Leer `AGENTS.md`, `docs/reglas-de-aplicacion.md`, `docs/esquema-nuevo.md`, `docs/relaciones.md` y modelos/migraciones existentes.
2. **Crear una rama desde `main` actualizado**
   ```bash
   git switch main
   git pull --ff-only
   git switch -c feat/articles-module
   ```
3. **Verificar la base de datos/migraciones**
   - Si falta algún campo o tabla, agregar migración y modelos en commits separados.
4. **Modelos y políticas**
   - Asegurar que el modelo tenga relaciones, factory y policy coherentes.
5. **Acciones de dominio**
   - Si hay lógica transaccional (reputación, moderación, estado), ponerla en `src/actions/` y probarla.
6. **Handlers**
   - Implementar handlers resource-oriented con validación/autorización.
   - Mantener el handler delgado y usar `#[laravel::input]`/`Valid<T>`.
7. **Rutas y middleware**
   - Declarar el módulo en `src/http/handlers/mod.rs` si corresponde.
   - Conectar las rutas en `src/routes/api.rs` con los middlewares necesarios.
8. **Pruebas**
   - Tests HTTP de camino feliz, validación, autenticación, autorización, propiedad y casos borde.
9. **Documentación**
   - Actualizar README/API docs si cambia el contrato.
10. **Verificación final**
    ```bash
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    ```
11. **Commits y PR**
    - Un commit por capa intencional o agrupaciones lógicas; PR con resumen, cómo se probó y riesgos.

Importante: si un PR queda demasiado grande, dividirlo en PRs encadenados con un orden claro (por ejemplo, modelos → endpoints de lectura → endpoints de escritura → publicación) o en un stack corto de 2–3 PRs como máximo.

## 8. Sincronizar una rama con `main`

Antes de abrir el PR:

```bash
git switch main
git pull --ff-only
git switch mi-rama
git rebase main
```

Si el rebase modifica commits ya pusheados de una rama propia con PR abierto:

```bash
git push --force-with-lease
```

Si hay conflictos:

```bash
git status                 # ver archivos en conflicto
# editar archivos y resolver
git add archivo
git rebase --continue
# si algo sale mal:
git rebase --abort
```

En un equipo, acordar si se prefiere rebase de ramas propias o merge de `main` hacia la rama; para ramas cortas de una sola persona, rebase sobre `main` mantiene la historia lineal y clara.

## 9. Deshacer y recuperar

- Descartar cambios locales de un archivo: `git restore archivo`.
- Quitar del staging sin borrar cambios: `git restore --staged archivo`.
- Deshacer el último commit pero conservar cambios en el working tree: `git reset --soft HEAD~1` (solo si no fue pusheado o es rama propia).
- Revertir un commit ya integrado en `main` sin reescribir historia: `git revert <sha>`.
- Guardar trabajo temporalmente: `git stash push -m "mensaje"` y recuperar con `git stash pop`.
- Ver qué pasó: `git log --oneline --decorate --graph`, `git show <sha>`, `git reflog`.

## 10. Checklist antes de commitear

- [ ] Estoy en la rama correcta y no en `main`.
- [ ] El cambio pertenece a un solo objetivo.
- [ ] `git diff --staged` no contiene secretos ni archivos temporales.
- [ ] El mensaje sigue Conventional Commits en inglés.
- [ ] Los checks locales pasan o sé exactamente qué falla y por qué.
- [ ] Si agregué un handler, está declarado/enrutado o explícitamente marcado como WIP.
- [ ] Si agregué lógica de negocio, hay pruebas que la cubren.
