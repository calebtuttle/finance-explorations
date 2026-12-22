# finance-explorations

A monorepo of finance explorations. Projects can be web apps, servers, agents, spreadsheets, scripts, documentation, or other work.

## Layout

Each immediate child directory of the repo root is its own project, except `docs/`.

- `docs/` — finance exploration notes and writeups about individual projects
- `<project-name>/` — a self-contained project

Root files stay limited to navigation and repo-wide metadata.

## Projects

No projects yet.

| Name | Kind | Status | Purpose |
| --- | --- | --- | --- |

## Docs

See [docs/](docs/) for exploration notes and project writeups.

## Adding a project

1. Create a kebab-case directory at the repo root, such as `sec-filing-parser/`.
2. Add a `README.md` in that directory with purpose, status, how to run, and a link to `docs/projects/<name>.md` when a writeup exists.
3. Add a row to the project index above.
4. Keep dependencies, scripts, and config inside that project.
