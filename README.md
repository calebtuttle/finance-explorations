# Finance explorations

This repository is a monorepo of finance explorations. Each immediate child directory of the root is its own project. Projects may be web apps, servers, agents, spreadsheets, scripts, or other work.

The root holds a small amount of metadata so a person or agent can find the relevant project. Shared knowledge lives in [`docs/`](docs/).

## Layout

| Path | Role |
| --- | --- |
| [`docs/`](docs/) | Exploration notes, findings, and writeups about individual projects |
| [`AGENTS.md`](AGENTS.md) | Navigation notes for agents |
| Each other top-level directory | One project |

Reserved root names: `docs`, `README.md`, `AGENTS.md`, and `.gitignore`.

## Projects

| Project | Purpose | Status |
| --- | --- | --- |
| [`breakwater/`](breakwater/) | US personal and family financial risk review across eight areas | [Version 2](docs/projects/breakwater-v2-prd.md) Rust prototype |

## Add a project

1. Create one kebab-case directory at the repo root, for example `options-surface/`.
2. Add a `README.md` in that directory with the purpose, status, how to run it, and links to related docs.
3. Add a row to the project table above.
4. Keep that project's code, config, and dependencies inside its own folder.
5. Put longer writeups in [`docs/projects/`](docs/projects/) and exploration notes in [`docs/explorations/`](docs/explorations/).

Each project owns its own toolchain. If two projects later need the same code, add that shared code as its own top-level project.
