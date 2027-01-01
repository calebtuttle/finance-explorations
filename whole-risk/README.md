# Whole Risk

Whole Risk is a consumer webapp for financial risk management across a person's life. Version 1 is a US individual product: chat onboarding about insurance, employment, and investments, then a written risk report and a dashboard summary.

This directory is a fullstack Rust app. The UI is [Leptos](https://leptos.dev/) with server-side rendering and WASM hydration. The server is Axum. There is no Vite or React app.

The interface uses [design-system-1](https://github.com/calebtuttle/design-system-1) (`dayfox-ds`) through its CSS tokens and component classes. The design system is CSS-first and supports plain HTML, so the Leptos views use the same primitives as the earlier React prototype.

## Status

Version 1 implementation. Sign in with ChatGPT is wired on the server and stays mocked until `OPENAI_CLIENT_ID` and `OPENAI_REDIRECT_URI` are set. The onboarding chat and assessment run in this app. ChatGPT plan usage is recorded as a session choice; live model calls are later work.

The product requirements live in [`docs/projects/whole-risk-prd.md`](../docs/projects/whole-risk-prd.md).

## Run locally

```bash
cd whole-risk
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo leptos watch
```

Open [http://127.0.0.1:3000](http://127.0.0.1:3000). Click through:

1. Landing
2. Sign in with ChatGPT, including the separate choice to use the ChatGPT plan
3. Chat onboarding
4. First risk report
5. Dashboard

Suggested replies include a sample path for a US software employee with RSUs, employer health insurance, and a tech-heavy portfolio. Other answers change the report and dashboard.

```bash
cargo test --features ssr
cargo leptos build --release
```

## Environment

Copy [`.env.example`](.env.example) if you want a local checklist. The server reads process environment variables:

| Variable | Purpose |
| --- | --- |
| `PORT` | When set, the server listens on `0.0.0.0:$PORT` |
| `SESSION_SECRET` | HMAC key for the session cookie. Set this in production |
| `OPENAI_CLIENT_ID` | Enables real Sign in with ChatGPT |
| `OPENAI_CLIENT_SECRET` | Confidential-client secret, if OpenAI issued one |
| `OPENAI_REDIRECT_URI` | Registered callback, for example `https://your-host/auth/callback` |

Until those OpenAI variables are set, the consent buttons create a mocked signed-in session.

## Free deploy

The intended zero-cost host is [Render](https://render.com/docs/free). Render can deploy this Origin repository. Use the free web service plan, root directory `whole-risk`, and the included [`Dockerfile`](Dockerfile).

Free Render services sleep after 15 idle minutes and take about a minute to wake. That is acceptable for this stage. Do not attach free Render Postgres: it expires after 30 days. Version 1 keeps the current session in a signed cookie.

## Related docs

- [Whole Risk PRD](../docs/projects/whole-risk-prd.md)
- [design-system-1](https://github.com/calebtuttle/design-system-1)
