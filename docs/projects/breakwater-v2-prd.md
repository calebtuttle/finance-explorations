# Breakwater · Financial risk review

[Application](../../breakwater/) · [Version 1](breakwater-prd.md) · Version 2 product requirements

This replaces the roadmap in section 5 of the original PRD. See the [brand guide](breakwater-brand.md) for voice and visual design.

## Purpose

Help me understand what could disrupt my finances, who else would be affected, what protection I already have and what to check next.

A US consumer should be able to complete a review without documents and take the report to a conversation with a partner or advisor. A small advisory practice is a potential future customer. The report should stand on its own in a client meeting. V2 has one respondent and no advisor access, client roster, delegated authority or shared credentials.

## Experience

1. Explain the scope and offer a clearly fictional example before sign-in. Viewing the example must leave real answers untouched.
2. Keep the existing ChatGPT sign-in and separate plan choice. Either choice supports the full rules-based assessment. Identify mock sign-in. No model calls.
3. Ask one question at a time with equally weighted replies. Support short text, going back, resuming, and reviewing prior answers. Ask for bands and categories only. Avoid names of dependents, account numbers and policy identifiers.
4. Open a written report first. Summarize the respondent’s situation, show connected risks and a short list of concrete checks. State what remains unknown. Make the report legible on paper and on a phone.
5. Offer a dashboard with the same underlying findings, coverage inventory and actions. Never manufacture a score or another analysis. Let users return to the report or revise answers.

## Family scope

Ask whether to include family wellbeing. A yes extends the review to family health coverage, shared expenses, income continuity and beneficiaries. Separately ask everyone whether anyone relies on their earnings, financial support or unpaid care. Include people outside the household. Never assume marriage, children, financial dependence or another person's insurance from the first answer. Uncertainty stays visible.

One generic ordering applies to everyone. Branch on factual applicability. Do not estimate individual probabilities, rank users or infer adequacy from policy ownership.

## Minimum review

| Area | Facts to collect | What to explain |
| --- | --- | --- |
| Insurance and protection | Coverage inventory below | Distinguish missing, unknown and unassessed protection |
| Employment and income | Work status, reliance on earned income, income stability, number of sources, equity pay | Which expenses or people rely on continuing pay |
| Investments | Portfolio shape, employer stock, overlap with work, access to funds | Concentration, forced sales and simultaneous shocks to work and wealth |
| Liquidity | Months of essential spending available in cash | Time available to absorb an interruption, including family expenses |
| Debt and obligations | Payment pressure and rates that can change | Which commitments persist as income falls or payments rise |
| Housing and property | Rent or own, affordability, home equity concentration, local hazards | Fixed housing costs, wealth tied to property and disaster coverage questions |
| Retirement and longevity | Whether income has been compared with spending over a long retirement and rising prices | Distinguish a reviewed plan from an untested assumption |
| Family and estate | Family scope, dependence, continuity arrangements, beneficiary review | Who may lose support or need to manage finances |

Connect the answers. For instance, explain why a single paycheck, less than a month of cash and loan payments can create a shortfall together. Consider a caregiver without wages and an employee with stock in the employer. Acknowledge limits when facts are missing. Cash bands are descriptive. They do not define an appropriate savings target.

## Coverage display and rules

Keep importance, applicability and reported status separate. Use this fixed display order.

- **Essential protection** includes health, family health when included, long-term disability where earnings support spending, life where someone relies on income or care, auto for drivers and the matching renters or homeowners policy.
- **Additional protection** includes umbrella liability, short-term disability, long-term care, flood and earthquake. Also make professional liability, critical illness, pet, travel and identity theft visible as further considerations. A category outside the questionnaire is explicitly unassessed.

| User evidence | Display | Essential gap count |
| --- | --- | --- |
| Applicable policy reported | In place | 0 |
| Applicable essential policy absent | Missing | 1 |
| Additional policy absent | Not held | 0 |
| Answer or relevance uncertain | Confirm | 0 |
| Trigger absent | Not applicable, or show life as additional context when nobody depends on support | 0 |
| No question asked | Not assessed | 0 |

“Essential” identifies the first checks under this rubric. It makes no claim of legal obligation. Missing coverage is a prompt to examine exposure and alternatives. Show the risk each policy addresses. Neither reported coverage nor zero missing policies establishes financial security. A person with family but no reported dependents still sees life insurance and a family continuity review.

## Product voice and boundaries

Use the existing Dayfox design system. Generous margins, upright serif headings, quiet navy rules and small status marks suit both a private read and a client meeting. Titles describe the subject. Use plain statements such as “You reported one income source. Your cash would cover less than a month of essential expenses.” Follow with a question the reader can resolve. No alarm copy, streaks, sales prompts or promises of protection.

Keep known facts, inferences and open questions distinguishable. No quotes, product recommendations, coverage sizing, forecasts, legal conclusions, tax modeling, live data or implied monitoring. The prototype uses a signed browser cookie for compact replies. It is readable on the device. Provide a way to clear it. Production launch requires a separate privacy, authentication and retention review.

## Acceptance checks

- A renter without a car skips auto and sees only the matching housing policy. Changing an earlier answer cannot leave stale follow-ups.
- A family with a dependent and no life insurance sees a missing essential policy. An independent family sees the family questions without that automatic gap. An uncertain dependency prompts confirmation.
- Missing umbrella coverage never increases the essential count. Unknown answers never become negative answers. Both views use identical counts and priorities.
- An investment-free respondent skips portfolio follow-ups. Equity compensation alone never proves a concentrated holding.
- All eight areas have findings grounded in replies. Show up to four checks in a stable order. Include links between risks where supported.
- Refreshing a completed session preserves the assessment. Incomplete sessions cannot produce a report. The fictional example and the respondent’s session stay separate.

## Roadmap

| Version | Outcome |
| --- | --- |
| 1 | Individual insurance inventory and career concentration |
| 2 | Broad family-aware review across eight areas using a shared rubric |
| 3 | Personalized prioritization and quantified exposure using policy terms, spending, obligations, holding weights and liquidity |
| 4 | Scenario analysis covering job loss during a downturn, death, disability and long-term care, with explicit assumptions |
| 5 | Consented account connections, changes over time and periodic reassessment, with chat for missing facts |

Before building a firm workspace, test whether the report is useful in real advisor meetings and what review, permissions and recordkeeping they need.

## Background

The [NAIC life insurance guide](https://content.naic.org/consumer/life-insurance.htm) discusses financial dependence and the value of services. Its [disability overview](https://content.naic.org/article/consumer_insight_simplifying_complications_disability_insurance.htm) distinguishes short and long interruptions. The [CFPB emergency fund guide](https://www.consumerfinance.gov/an-essential-guide-to-building-an-emergency-fund/) explains why reserves depend on circumstances. The [FINRA stock award overview](https://syndication.finra.org/content/questions-employees-should-ask-about-stock-awards) covers vesting and restrictions. The insurance tiers and order are product decisions.
