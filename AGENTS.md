# Agent notes

This repository is a monorepo of finance explorations. Treat the root as a map, then work inside the relevant project directory.

## How to navigate

1. Read [`README.md`](README.md) for the project index.
2. Open the matching top-level project directory.
3. Read that project's `README.md` before changing code or data.
4. Use [`docs/`](docs/) for exploration notes, findings, and longer project writeups.

Each immediate child directory of the root is its own project, except `docs/`. Reserved root files are `README.md`, `AGENTS.md`, and `.gitignore`.

## Project rules

- Keep a project's code, config, dependencies, and local docs inside that project's directory.
- Give every project a `README.md` with purpose, status, how to run it, and links to related docs.
- Use kebab-case for project directory names.
- Update the project table in the root `README.md` when adding or changing a project.
- Put cross-project notes and lasting exploration writeups under `docs/`.
- Let each project own its toolchain. Add shared code as its own top-level project when two projects need it.
