# Whole Risk

Whole Risk is a US consumer app for reviewing financial risks. One person answers questions about insurance, income, investments, cash, debt, housing, retirement and estate arrangements. They can include their family and separately identify reliance on financial support or unpaid care.

This directory is a fullstack Rust app. The UI is [Leptos](https://leptos.dev/) with server-side rendering and WASM hydration. The server is Axum. There is no Vite or React app.

The interface uses [design-system-1](https://github.com/calebtuttle/design-system-1) (`dayfox-ds`) through its CSS tokens and component classes. The design system is CSS-first and supports plain HTML, so the Leptos views use the same primitives as the earlier React prototype.

## Status

Version 2 prototype. A single set of rules drives a printable written report and dashboard. The review describes interactions between risks and separates missing essential protection, additional policies and open questions. It does not measure coverage adequacy, assign probabilities or provide financial advice. Advisor accounts, account connections and monitoring are outside v2.

Sign in with ChatGPT stays mocked until the client ID and redirect URI are set. Plan usage is a separate choice. Both paths work without model calls. Use fictional data. The browser stores category answers in a signed, unencrypted cookie for up to 14 days from the last update. Sign out to clear it. Version 1 answers do not carry over. Review authentication, privacy and storage before using real client information.

## Run locally

```bash
cd whole-risk
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo leptos watch
```

Open [the app](http://127.0.0.1:3000) or [the fictional example](http://127.0.0.1:3000/example). The example leaves your own answers untouched.

1. Choose **Start a review**, then sign in with or without plan usage.
2. Select replies or type a short match. Questions adjust as you go. Open **Review answers** to edit a reply. Revisit any follow-up whose meaning changed.
3. Read the report. Use the browser print command to print or save a PDF. Open the dashboard for a summary.
4. Return to the home page to resume. Sign out and clear the session to start over.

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

Free Render services sleep after 15 idle minutes and take about a minute to wake. That is acceptable for this stage. Do not attach free Render Postgres: it expires after 30 days. The prototype uses a signed session cookie.

## Related docs

- [Version 2 PRD and roadmap](../docs/projects/whole-risk-v2-prd.md)
- [Breakwater naming and brand notes](../docs/projects/whole-risk-brand.md)
- [Historical version 1 PRD](../docs/projects/whole-risk-prd.md)
- [design-system-1](https://github.com/calebtuttle/design-system-1)
