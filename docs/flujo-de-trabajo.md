# Flujo de trabajo

Esta guía define cómo trabajar en el día a día, tanto en solitario como si en el futuro se suma más gente.

## 1. Principios

- **`main` siempre integrada y funcional**: es la rama desde la que se parte y a la que se vuelve después de cada merge.
- **Ramas cortas y enfocadas**: una rama debe vivir horas o pocos días, no semanas. Un objetivo por PR.
- **Cambios pequeños y revisables**: PRs chicos son más fáciles de revisar, probar y revertir.
- **CI en verde antes de mergear**: formato, lint y tests deben pasar salvo que se documente explícitamente una excepción.
- **Trazabilidad**: commits y PRs con Conventional Commits; si hay una decisión no obvia, dejarla escrita en el PR o en un ADR/doc.
- **Documentación como parte del cambio**: si cambia el contrato de la API, una regla de negocio o el esquema, actualizar la documentación correspondiente.

## 2. Ciclo de una tarea paso a paso

### Paso 0 — Definir el objetivo

Antes de tocar código, escribir en una línea qué se quiere lograr y cómo se sabrá que está terminado. Ejemplo:

> Corregir los tests de creación para que esperen `201 Created` en vez de `200 OK`.

Si el objetivo es grande, dividirlo en 2–4 tareas más chicas. Si hay un issue en GitHub, usarlo como referencia.

### Paso 1 — Actualizar `main` y crear la rama

```bash
git switch main
git pull --ff-only
git switch -c fix/auth-created-status
```

Si la rama es para un módulo nuevo, por ejemplo:

```bash
git switch -c feat/articles-module
```

### Paso 2 — Implementar en cambios chicos

- Leer `AGENTS.md`, las skills relevantes y `docs/reglas-de-aplicacion.md` si el cambio toca encuestas, moderación, reputación, pedidos de información o anonimización.
- Revisar archivos hermanos antes de crear nuevos patrones.
- Mantener los handlers delgados; la lógica de negocio compartida va en `src/actions/`.
- Si el cambio requiere migración, recordar que las migraciones son forward-only.
- No mezclar reformateos masivos con cambios de comportamiento.

### Paso 3 — Verificar localmente

Comandos base de este repositorio:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Si hay fallos:

- Errores de formato: `cargo fmt` y volver a verificar.
- Errores de lint: corregir warnings reales, no silenciarlos sin justificación.
- Tests: correr el test específico durante el desarrollo y la suite completa antes de pushear.
  ```bash
  cargo test auth
  cargo test --test information_requests
  ```

### Paso 4 — Commitear de forma ordenada

Revisar el diff y separar commits por intención. Ejemplo de una rama con varios commits:

```bash
git add database/migrations/...
git commit -m "fix(database): add missing index for ..."
git add src/models/...
git commit -m "fix(models): align relationship for ..."
git add tests/...
git commit -m "test(api): cover ..."
```

Reglas rápidas:

- Un commit no debería mezclar feature + formateo + docs salvo que sea inseparable.
- El mensaje sigue `docs/git-y-commits.md`.
- Si hay cambios sin commitear de otro contexto, no arrastrarlos: usar `git add -p` o `git stash`.

### Paso 5 — Subir y abrir el PR

```bash
git push -u origin mi-rama
```

En GitHub, crear el PR contra `main`. Título con Conventional Commit, por ejemplo:

```text
fix(auth): return 201 on registration
```

Plantilla sugerida para la descripción:

```markdown
## Resumen
- Qué problema resuelve o qué agrega.

## Cambios
- Lista breve de cambios principales.

## Cómo se probó
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## Notas / riesgos
- Decisiones tomadas, limitaciones o tareas pendientes.

## Checklist
- [ ] Tests agregados/actualizados
- [ ] Documentación actualizada
- [ ] CI en verde (o fallo conocido documentado)
- [ ] Sin secretos ni archivos temporales
```

Si todavía falta terminar algo, abrir el PR como **Draft** y pasarlo a Ready cuando esté completo.

### Paso 6 — CI y revisión

- Revisar el resultado de CI en cada push.
- Si CI falla, corregir en la misma rama con commits nuevos claros (`fix(auth): ...`, `test(api): ...`). Evitar mensajes tipo `fix ci`.
- Hacer una **auto-revisión** del diff completo antes de pedir review: buscar archivos olvidados, código muerto, TODOs, nombres poco claros.
- En equipo:
  - Pedir al menos una revisión.
  - Responder comentarios con cambios o explicación.
  - No mergear con comentarios bloqueantes abiertos.
  - Mantener el PR actualizado con `main` si se desactualizó.

### Paso 7 — Merge

Método recomendado para el día a día:

- **Squash and merge** para ramas cortas de un solo objetivo: deja un único commit limpio en `main` con el título Conventional Commit del PR.
- Si la rama tiene commits atómicos que conviene preservar en la historia (por ejemplo, una secuencia de migraciones/modelos/handlers), usar **Merge commit** o **Rebase and merge** según el caso.
- En PRs apilados, mergear de abajo hacia arriba y retargetear cada PR a `main` antes de mergear el siguiente.
- No borrar commits de `main` con force push.

### Paso 8 — Limpieza posterior

```bash
git switch main
git pull --ff-only
git branch -d mi-rama
```

En GitHub, borrar la rama remota si ya fue mergeada. Verificar que `main` siga pasando los checks y cerrar el issue asociado si existía.

## 3. Cómo trabajar solo vs en equipo

### Trabajando solo

- Igual conviene usar ramas cortas y PRs: te obliga a ordenar commits, correr CI y tener un registro de decisiones.
- Hacé auto-revisión del PR mirando el diff completo.
- Útil para no romper `main` mientras experimentás.
- Podés mergear tu propio PR si el CI está en verde.

### Trabajando en equipo

- `main` protegida: sin pushes directos, al menos una aprobación y CI obligatorio.
- PRs pequeños: menos de ~400 líneas si es posible; si crece demasiado, dividir.
- Revisar con foco en: comportamiento, tests faltantes, seguridad/autorización, consistencia de patrones y riesgos de migración.
- No reescribir historia de una rama si otra persona la está usando.
- Comunicar bloqueos o PRs apilados para que el equipo sepa el orden de merge.
- Usar issues/labels/milestones si el proyecto crece; mantener `main` siempre desplegable.

## 4. Construir un módulo completo de forma estructurada

Un módulo completo (por ejemplo, artículos, datasets, encuestas, análisis) suele tener estas capas. Se puede hacer en una rama y commitear por etapas; si es muy grande, separar en PRs encadenados:

1. **Base de datos**: migraciones y restricciones.
2. **Modelos**: struct, enums, relaciones, policies y factories si corresponde.
3. **Acciones**: lógica transaccional/de negocio en `src/actions/`.
4. **Validación/inputs**: structs con `#[laravel::input]` y `#[validate(...)]`.
5. **Handlers**: endpoints resource-oriented.
6. **Registro de módulos y rutas**: declarar en `src/http/handlers/mod.rs` y conectar en `src/routes/api.rs` con middlewares.
7. **Pruebas**: camino feliz, validación, autenticación, autorización, propiedad, conflictos y casos borde.
8. **Documentación**: README/API docs/reglas si cambia el contrato.
9. **Verificación**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

Evitar el patrón de dejar handlers nuevos sin declarar/enrutar en `main` cuando ya existe una forma de conectarlos y probarlos. Si se necesita guardar trabajo a medias, usar una rama WIP/draft PR y no presentarlo como funcionalidad terminada.

## 5. Cómo encarar trabajo acumulado (por si vuelve a pasar)

Si otra vez quedan muchos cambios sin commit:

1. Hacer backup del working tree (`git diff` + copia de archivos nuevos) antes de tocar nada.
2. Identificar dependencias entre archivos (por ejemplo, migraciones base antes de modelos).
3. Crear una rama base con el mínimo compartido y commits lógicos.
4. Apilar ramas para funcionalidades que dependen de esa base, o usar una sola rama con commits agrupados por capa si no hace falta PRs separados.
5. Verificar que cada commit/rama compile y documentar lo que quede pendiente.
6. No mezclar fixes de formato/tests con la reorganización si se puede evitar.

La limpieza inicial de este repo (PRs #1–#7) es un ejemplo de esa estrategia: base → auth → pedidos → cuentas → seeders → handlers WIP → docs.

## 6. Problemas conocidos actuales y cómo seguir

Al momento de escribir esta guía, `main` tiene todo el código integrado pero quedan estos frentes pendientes:

1. **Tests con estado `201 Created`**
   - `users_can_register_and_verify_their_email` en `tests/auth.rs` espera `200`.
   - `requesters_can_create_list_show_and_record_events` en `tests/information_requests.rs` espera `200`.
   - Decidir el contrato (parece acordarse `201` para creaciones) y actualizar tests o handlers en una rama `fix/...`.
2. **Formato pendiente**
   - `cargo fmt --check` falla en:
     - `src/actions/moderation.rs`
     - `src/http/guards.rs`
     - `src/http/handlers/tokens.rs`
   - Corregir en una rama `style/...` o `fix(...)` separada de cambios de lógica.
3. **Handlers WIP sin conectar**
   - Los handlers de artículos, datasets, encuestas, análisis, moderación, catálogos y OpenAPI están en el repo pero no declarados en `src/http/handlers/mod.rs` ni enrutados.
   - `openapi.rs` espera `docs/openapi.yaml` (inexistente) y `serde_yaml_ng` (falta en Cargo.toml).
   - Encauzar por dominio en ramas cortas (`feat/articles-module`, `feat/datasets-module`, etc.) con handlers + rutas + tests.
4. **Handlers de cuenta/tokens sin rutas**
   - `users.rs` y `tokens.rs` tienen handlers de perfil, cambio de email/password, anonimización y revocación de tokens que todavía no están expuestos en `src/routes/api.rs`.
   - Agregar rutas con middlewares y pruebas de autorización.
5. **Reglas de aplicación pendientes**
   - Revisar `docs/reglas-de-aplicacion.md` al implementar encuestas, moderación, reputación, pedidos y anonimización; agregar tests reales para cada invariante.

### Primeras ramas sugeridas

```bash
# Corregir los tests de 201
git switch main && git pull --ff-only
git switch -c fix/created-status-tests

# Formatear sin mezclar lógica
git switch main && git pull --ff-only
git switch -c style/rustfmt-pending

# Conectar un primer dominio, por ejemplo artículos
git switch main && git pull --ff-only
git switch -c feat/articles-module
```

## 7. Definition of Done para un PR

Un PR está listo cuando:

- [ ] El objetivo del PR está claro y acotado.
- [ ] Los cambios están en una rama creada desde `main` actualizado.
- [ ] Los commits siguen Conventional Commits y están ordenados.
- [ ] `cargo fmt --check` pasa.
- [ ] `cargo clippy --all-targets -- -D warnings` pasa.
- [ ] `cargo test` pasa (o el fallo preexistente está identificado y documentado).
- [ ] Hay pruebas nuevas/actualizadas para el comportamiento cambiado.
- [ ] La documentación relevante está actualizada.
- [ ] No hay secretos, archivos temporales ni cambios ajenos al objetivo.
- [ ] La descripción del PR explica resumen, pruebas y riesgos.
- [ ] Si el PR es WIP, está en Draft y claramente indicado.
