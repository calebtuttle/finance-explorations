# Whole Risk PRD

Project: [`whole-risk/`](../../whole-risk/)

Status: version 1 implementation. This document describes version 1 in detail and later versions at a high level.

## 1. Purpose

Whole Risk is a US consumer webapp for financial risk management across a person's life. The user describes their situation. The platform returns an assessment of financial risk and, where useful, a few suggested actions.

The long-term aim is a much more sophisticated, much more tailored assessment. Version 1 stays coarse on purpose. It should still feel specific enough that a thoughtful adult can see a real gap or concentration, not a generic lecture.

## 2. Audience

The customer is more sophisticated than the average person and is not a professional money manager.

They can follow a conversation about insurance, compensation, and portfolio mix. They do not want a trading terminal, a jargon wall, or a beginner cartoon about compound interest.

Version 1 covers one signed-in individual in the United States. Households, partners, and dependents are later work.

## 3. Product principles

- Financial risk only. Every version stays on money: coverage, income, assets, liabilities, and related exposures.
- Report first. After onboarding, the user reads a written assessment. The dashboard is a visual summary of that same report.
- Chat for intake in version 1. Onboarding is a conversation. In future versions, a user should be able to connect their accounts, or an aggregator such as Monarch Money via MCP, to see their risk. Chat will still probably be necessary for onboarding accounts the user cannot connect online.
- Coarse before clever. Version 1 asks high-level questions and makes high-level findings.
- Educational, not advisory. Findings explain risk. Suggested actions name categories of next step. The product says clearly that this is not personalized financial, insurance, tax, or legal advice.
- Calm and specific. Language is plain. Findings point at this user's facts.
- Use the ChatGPT account the user already has. Sign-in and, when granted, model usage should come from Sign in with ChatGPT rather than a pasted API key.
- Use the required design system. Whole Risk must use [design-system-1](https://github.com/calebtuttle/design-system-1) (`dayfox-ds`) for visual design, tokens, and components.

## 4. Version 1

### 4.1 Job to be done

A user can sign in, answer a short chat about insurance, work, and investments, then read a first risk report and see a dashboard of the same picture.

Version 1 answers two questions well:

1. Does this person appear to have essential insurance coverage?
2. Is the investment portfolio highly concentrated in the same industry as the career, including employer stock or equity compensation?

### 4.2 Sign in with ChatGPT

The product uses [Sign in with ChatGPT](https://developers.openai.com/siwc/quickstart).

Two permissions stay separate:

| Permission | What the app receives | What it does not receive |
| --- | --- | --- |
| Identity (`openid profile email`) | A stable account identifier, name, email, and profile picture | ChatGPT conversations, memories, or an API key |
| ChatGPT plan usage (Responses API scopes, including `chatgpt.tokens.use.direct`) | The ability to complete eligible AI requests against the user's ChatGPT plan allowance or credits | The user's API key or ChatGPT conversation history |

The user can sign in without granting plan usage. If plan usage is declined, version 1 should still be able to complete onboarding with a fallback path to be chosen later. The prototype mocks both the sign-in and the plan-usage choice.

Availability is a product dependency. As of this draft, ChatGPT plan usage in commercial apps is a limited partner trial. Open-source and some private or local clients have a broader path. Whole Risk should treat partner approval as unresolved until OpenAI grants it. The PRD assumes the intended production path is Sign in with ChatGPT plus optional plan usage, not a user-pasted API key.

Users manage app usage and limits in ChatGPT settings. Whole Risk should explain that eligible chat turns count against that plan, and that the app does not see the rest of the user's ChatGPT activity.

### 4.3 Onboarding chat

Version 1 onboarding is a conversation. The chat collects coarse facts. It does not ask for policy numbers, deductibles, tickers, or account logins. Account connections and aggregators are later work.

**Insurance (yes / no / not sure), for the individual:**

- Health coverage
- Disability or income-replacement coverage
- Auto coverage, or no car
- Renters or homeowners coverage, matching whether they rent or own
- Umbrella liability coverage
- Life insurance, recorded as context

**Employment:**

- Industry of the career
- Employment type: employee, contractor, founder, or between roles
- Whether pay includes equity such as RSUs or employer stock

**Investments:**

- Rough portfolio shape: mostly broad funds; mix of funds and stocks; concentrated in a few stocks; heavy in employer stock or equity
- Whether the portfolio leans toward the same industry as the career

The chat may use suggested replies. Free text is allowed. "Not sure" is a valid answer and should produce a finding to confirm the fact, not a scolding.

### 4.4 Assessment

Version 1 assessment is rule-based and explainable. A later implementation may use the user's ChatGPT plan to phrase the report. The findings themselves should remain traceable to the answers.

**Essential coverage in version 1:**

- Health
- Disability or income replacement, because a career is usually the largest asset
- Auto, if the person drives
- Renters or homeowners, if they rent or own
- Umbrella, treated as a gap worth reviewing rather than a hard failure

Life insurance is recorded. It becomes a stronger finding only when later versions know about dependents or shared obligations.

**Concentration in version 1:**

Flag a finding when the career industry and the portfolio industry look the same, or when employer equity is a large part of pay or wealth. The point is correlated risk: a job shock and a portfolio shock can arrive together.

The assessment stays high-level. It does not grade policy quality, compute a coverage gap in dollars, or recommend a security to buy or sell.

### 4.5 Report

The first screen after onboarding is the report. It includes:

- A short overall picture
- Findings, each tied to the user's answers
- A few suggested actions, educational in tone
- What version 1 did not look at
- A disclaimer that this is educational risk awareness, not personalized advice

Suggested actions stay at the category level. Examples: confirm whether employer disability coverage exists and what share of income it replaces; review whether an umbrella policy is worth pricing; look at how much of net worth sits in the career industry and in employer stock.

### 4.6 Dashboard

The dashboard is a visual summary of the report, not a second analysis. It should show:

- Coverage status for the essential categories
- Career and portfolio concentration
- The same findings and actions, in shorter form
- A way back to the full report

A returning user in version 1 can reopen the latest report and dashboard. Editing answers and regenerating the report is useful, but saved accounts are out of scope for the first prototype.

### 4.7 Out of scope for version 1

- Household or partner profiles
- Named holdings, tickers, tax lots, or live prices
- Coverage amounts, deductibles, exclusions, and carrier quality
- Account aggregation or document upload
- Cash, debt, housing equity, taxes, retirement income, estate, longevity, inflation, crypto, prediction markets, or location risk, except as a one-line "not yet assessed"
- Advisor matching or product sales
- Live ChatGPT model calls. Sign in with ChatGPT is implemented on the server and stays mocked until OpenAI client credentials are configured
- A custom visual language that bypasses design-system-1

## 5. Later versions

All later versions remain financial-risk products. The difference is depth and breadth of assessment and recommendation. Recommendations stay educational unless a later decision changes the advice posture. Tailoring increases as the fact base gets richer.

Later versions should let a user connect accounts, or an aggregator such as Monarch Money via MCP, so Whole Risk can see holdings, balances, and related facts without asking the user to retype them. Chat remains available, and will still probably be necessary, for accounts and policies the user cannot connect online.

### 5.1 Version 2: deeper on the three pillars

Stay with insurance, employment, and investments, and get more careful.

- Insurance: coverage amounts, deductibles, waiting periods, own-occupation versus any-occupation disability, employer versus individual policies, and obvious exclusions.
- Employment: compensation mix, bonus and equity vesting, contractor income volatility, benefits that disappear if the job ends, and industry cyclicality.
- Investments: named holdings or funds, rough weights, employer-stock concentration, single-stock risk, and liquidity of RSUs or private shares.

The report can say not only that a gap exists, but how large and how it interacts with the job.

### 5.2 Version 3: the rest of the near-term balance sheet

Add the financial facts that decide whether a shock is survivable:

- Cash and emergency reserves
- Debt, including rate, payment, and collateral
- Housing costs and home equity
- Taxes that change take-home pay or the cost of selling a concentrated position
- Near-term obligations that insurance and investments do not cover

The assessment starts to connect coverage, income, and liquidity. A missing disability policy matters more when reserves are thin and fixed costs are high.

### 5.3 Version 4: full personal-finance risk picture

Broaden to the long-horizon financial risks the user asked to include:

- Retirement income and withdrawal risk
- Estate and beneficiary alignment
- Longevity
- Inflation
- Liability beyond the umbrella question
- Crypto and other high-volatility or custody-sensitive assets
- Prediction markets and similar speculative exposures
- Location: state insurance markets, tax residency, disaster and climate-related property risk, and other place-based financial exposures
- Other material financial exposures the user's facts surface

Version 4 should feel tailored: the same category can produce different findings for two people with different balance sheets, careers, and places. The product still explains risk and suggests categories of action. It does not become a professional planning engagement.

### 5.4 What later versions keep

- Chat as a way to gather and clarify facts, especially for accounts the user cannot connect online, with structured review of what the system believes
- Connected accounts, or an aggregator such as Monarch Money via MCP, as a later way to see risk from live financial data
- Report first, dashboard as summary
- Sign in with ChatGPT and optional plan usage, if partner access allows
- US individual as the core unit, with household support as an explicit later expansion if the product needs it
- A visible line between assessed facts, inferred findings, and open questions
- The same required design system: [design-system-1](https://github.com/calebtuttle/design-system-1)

## 6. Experience notes

Whole Risk must use [design-system-1](https://github.com/calebtuttle/design-system-1), published as `dayfox-ds`. That requirement applies to version 1 and every later version.

Use the system's tokens, typography, and components rather than a one-off visual language. Follow its constraints: Dayfox-inspired surfaces, Newsreader / Inter / JetBrains Mono, CVD-safe colors, no orange, no pill-shaped capsules, and upright subheaders. Prefer native design-system primitives such as top bar, page head, cards, buttons, inputs, tables, tags, status marks, and KPI cards.

Design for a sophisticated consumer:

- Short sentences, concrete nouns, no fake precision
- Findings that quote or paraphrase the user's own answers
- No performance charts that imply Whole Risk is a brokerage
- No mascot, streak, or gamified "risk score" in version 1
- A visible note wherever sign-in is mocked because OpenAI credentials are not configured

## 7. Success criteria for version 1

- A new user can finish onboarding in one sitting without preparing documents.
- The report names at least the coverage picture and the career-portfolio concentration picture.
- Suggested actions are few, specific to the answers, and clearly educational.
- The dashboard and the report describe the same findings.
- A reviewer can see how Sign in with ChatGPT and plan usage are supposed to work, even while those flows are mocked.
- The interface uses design-system-1 tokens and components.

## 8. Open questions

- When will Whole Risk be eligible for commercial Sign in with ChatGPT plan usage?
- If the user signs in but declines plan usage, what fallback runs the chat: a limited app-paid model, a non-chat form, or a pause until they grant usage?
- Which disability and umbrella gaps should version 1 treat as findings versus "confirm this"?
- Should the user be able to revise answers from the report without redoing the whole chat?
- At what later version, if any, should household finances enter the product?
- Which later version should add account connections or an aggregator such as Monarch Money via MCP?
- Which account types will still need chat because they cannot be connected online?

## 9. Glossary

- **Essential coverage:** the version 1 insurance set in section 4.4.
- **Career-industry concentration:** portfolio exposure that leans toward the same industry as the user's work.
- **Plan usage:** the optional Sign in with ChatGPT permission that lets eligible AI requests count against the user's ChatGPT plan.
- **Report:** the written version 1 assessment.
- **Dashboard:** the visual summary of that report.
- **design-system-1:** the required Whole Risk visual system, [github.com/calebtuttle/design-system-1](https://github.com/calebtuttle/design-system-1), consumed as `dayfox-ds`.
- **Account connection:** a later-version link to a user's financial accounts, or to an aggregator such as Monarch Money via MCP, so Whole Risk can assess risk from connected data.
