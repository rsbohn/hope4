# Repository Guidelines

## Project Structure & Module Organization
- `src/` — application code (group by feature or module).
- `tests/` — mirrors `src/` structure for unit/integration tests.
- `assets/` — static content (images, sounds, data files).
- `tools/` — scripts for build, lint, and release automation.
- `docs/` — design notes and user-facing documentation.

## Build, Test, and Development Commands
- `make setup` — install dependencies and prepare the local environment.
- `make run` — run the app locally in watch/dev mode.
- `make build` — produce an optimized build/artifacts.
- `make test` — run the full test suite with coverage when available.
- If a `Makefile` is absent, use the native tool directly, e.g.:
  - Node: `npm ci && npm run build`, `npm test`
  - Python: `python -m venv .venv && . .venv/bin/activate`, `pytest`
  - Rust: `cargo build --release`, `cargo test`

## Coding Style & Naming Conventions
- Indentation: 2 spaces for web configs; 4 spaces for Python; follow language norms elsewhere.
- Filenames: `snake_case` for Python, `kebab-case` for scripts/assets, `PascalCase` for classes/types.
- Formatting/Linting (use when applicable): Prettier + ESLint (JS/TS), Black + isort + Ruff/Flake8 (Python), rustfmt + clippy (Rust).
- Keep functions small and pure; prefer explicit over implicit; avoid global state.

## Testing Guidelines
- Place tests in `tests/` mirroring `src/` (e.g., `tests/foo/test_bar.py`, `src/foo/bar.py`).
- Use clear names: `test_*.py`, `*.test.ts`, or `*_test.rs` by language.
- Aim for ≥80% coverage on changed code; prioritize critical paths.
- Run locally with `make test` or the language-native test runner.

## Commit & Pull Request Guidelines
- Follow Conventional Commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`.
- Commits: small, focused, with imperative subject and brief body.
- PRs: clear description, linked issues (e.g., `Closes #123`), screenshots for UI, and notes on testing/risks.

## Security & Configuration
- Never commit secrets; use `.env` and provide `.env.example`.
- Prefer config via environment variables; document required vars in `README.md`.
- Run linters and tests before pushing; consider pre-commit hooks.

## Agent-Specific Instructions
- Keep patches minimal and scoped; avoid unrelated changes.
- Follow this guide’s structure; update docs when altering build or layout.
