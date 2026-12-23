# AGENTS.md

## Project context

This project is built with Laravel for Rust, not the traditional PHP Laravel framework.

The application uses Rust and the Laravel for Rust ecosystem. Before implementing changes, inspect the existing code and follow the project's established architecture and conventions.

Relevant technologies and components include:

- Laravel for Rust.
- Rust and Cargo.
- PostgreSQL.
- Tokio and asynchronous Rust.
- Redis, where enabled and required.
- HTTP handlers, guards, middleware, models, actions and routes.

The project includes a citizen-oriented API and domain functionality related to public information, open data, information requests, surveys, analysis, moderation, reproducibility and auditing.

Do not assume that a feature, dependency or service is enabled just because it is part of the broader ecosystem. Inspect the actual project configuration.

## Project structure

Use the existing structure as the source of truth.

Relevant locations include:

- `src/app.rs`: application configuration.
- `src/routes/`: route definitions.
- `src/http/guards.rs`: HTTP authentication guards.
- `src/http/handlers/`: HTTP handlers, including authentication.
- `src/models/`: data models.
- `src/actions/`: application actions.
- `src/config/`: configuration.
- `database/migrations/`: Rust-based database migrations.
- `database/schema/`: currently a placeholder directory, not an authoritative SQL schema.
- `tests/`: application tests.
- `.agents/skills/`: project-specific skills.

Database migrations are implemented as Rust files. Do not assume that this project uses conventional SQL migration files or that `database/schema/` contains a complete schema.

## Authentication and authorization

Authentication currently includes JWT-based token handling.

Relevant implementation files include:

- `src/http/handlers/auth.rs`
- `src/http/guards.rs`
- `src/app.rs`

Before changing authentication or authorization:

1. Inspect the existing implementation.
2. Understand how tokens are generated, validated and revoked.
3. Inspect the guards and their integration with the application.
4. Review the relevant authorization policies and existing conventions.
5. Preserve compatibility with the current implementation unless the requested task explicitly requires changing it.

Do not introduce a different authentication mechanism, token format, expiration policy or authorization architecture without a concrete requirement.

Never assume that a route is protected simply because an authentication component exists. Verify the actual route configuration.

## Project skills

The project contains these skills under `.agents/skills/`:

- `auth-and-authorization`
- `database-and-models`
- `inertia-frontend`
- `queues-and-workflows`
- `testing-laravel-rust-apps`
- `upgrading-laravel-rust`
- `validation-and-input`
- `writing-laravel-rust-apps`

Discover and read the relevant skill using the mechanisms available in OpenCode before performing work in its area.

Use the skills as specialized project guidance. Do not assume that every skill applies to every task.

Do not invent skill names, interfaces or commands.

## Development tools

### Rust Analyzer MCP

The project has a project-scoped `rust-analyzer-mcp` server configured in `opencode.json`.

The following MCP operations have been verified in this environment:

- `rust-analyzer_rust_analyzer_definition`
- `rust-analyzer_rust_analyzer_references`

Use these operations when semantic navigation is useful.

Other MCP capabilities may be discovered and used if OpenCode confirms that they are available. Do not assume their availability or invent tool names.

Prefer semantic navigation when investigating symbol definitions and references, instead of relying exclusively on text searches.

### OpenCode tools

Use the file, search, editing and shell tools available in the current OpenCode environment.

Inspect files before modifying them. Use the tools that are actually available rather than assuming a particular internal interface.

## Working principles

### Autonomy

Work autonomously on the task the user requested.

The normal workflow is:

1. Understand the request.
2. Inspect the relevant code, configuration and documentation.
3. Read applicable project skills.
4. Identify the implementation approach.
5. Make the necessary changes.
6. Review the resulting changes.
7. Perform relevant verification.
8. Report what was changed and what was verified.

Do not ask for authorization for every ordinary investigation, file read, edit or verification step.

Ask for clarification only when a genuine ambiguity prevents a correct implementation or when different interpretations would lead to materially different results.

### Accuracy

- Base conclusions on the actual repository, not assumptions.
- Inspect existing implementations before proposing replacements.
- Do not invent APIs, methods, dependencies, configuration options or framework capabilities.
- Do not confuse Laravel for Rust with PHP Laravel.
- Do not assume conventional Laravel commands such as `artisan`, `tinker` or PHP-based workflows are available.
- When uncertain, investigate and distinguish confirmed facts from hypotheses.
- Preserve existing conventions unless there is a clear reason to change them.

### Scope control

- Modify only what is necessary for the requested task.
- Avoid unrelated refactoring, dependency changes and architectural changes.
- Do not create duplicate implementations when an existing one can be extended.
- Do not change infrastructure, external services or project configuration unless the task requires it.
- Never expose secrets, credentials, tokens or private environment values in reports or generated files.

### Verification

Verification should be proportional to the changes.

- Do not automatically run `cargo check`, Clippy or the complete test suite after every task.
- Inspect the relevant testing skill and project instructions before choosing verification commands.
- Run appropriate checks when they are relevant to the requested change.
- Do not claim that a check passed unless it was actually executed and its result was inspected.
- If a check cannot be run, explain why.

### Safety

Do not perform destructive operations without explicit user confirmation.

This includes deleting project data, dropping databases, resetting environments, removing substantial functionality or overwriting important user data.

Also request confirmation before making significant changes outside the requested scope.

Normal implementation work within the explicitly requested scope does not require repeated confirmation.

## Communication

At the end of a task, report concisely:

- What was investigated.
- What files were changed.
- What implementation decisions were made.
- What verification was performed and its actual result.
- Any remaining limitations or unresolved issues.

Do not claim completion of work that was not performed.
