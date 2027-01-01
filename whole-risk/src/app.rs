use crate::assess::assess;
use crate::ds::{Card, KpiCard, PageHead, Status, Tag, Topbar};
use crate::onboarding::{
    apply_choice, match_free_text, start_chat_messages, step_prompt, steps_for, DONE_PROMPT,
};
use crate::profile::empty_profile;
use crate::types::{
    ChatChoice, ChatMessage, ConcentrationLevel, CoverageItem, CoverageStatus, FindingTone,
    MessageRole, Profile, Screen, SessionData,
};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_navigate;
use leptos_router::path;

const DISCLAIMER: &str = "This is educational risk awareness. It is not personalized financial, insurance, tax, or legal advice.";

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" type="image/svg+xml" href="/favicon.svg"/>
                <link rel="preconnect" href="https://fonts.googleapis.com"/>
                <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="anonymous"/>
                <link
                    href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&family=Newsreader:opsz,wght@6..72,500;6..72,600&display=swap"
                    rel="stylesheet"
                />
                <link rel="stylesheet" href="/ds.min.css"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[server(LoadSession, "/api")]
pub async fn load_session() -> Result<SessionData, ServerFnError> {
    session_from_request().await
}

async fn save_session(data: SessionData) -> Result<(), String> {
    #[cfg(feature = "hydrate")]
    {
        let response = gloo_net::http::Request::post("/api/session")
            .json(&data)
            .map_err(|err| err.to_string())?
            .send()
            .await
            .map_err(|err| err.to_string())?;
        if response.ok() {
            Ok(())
        } else {
            Err(format!("session save failed: {}", response.status()))
        }
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = data;
        Ok(())
    }
}

#[server(AuthMode, "/api")]
pub async fn auth_mode() -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        Ok(crate::auth::oauth_configured())
    }
    #[cfg(not(feature = "ssr"))]
    {
        Ok(false)
    }
}

#[cfg(feature = "ssr")]
async fn session_from_request() -> Result<SessionData, ServerFnError> {
    let headers: axum::http::HeaderMap = leptos_axum::extract().await?;
    Ok(crate::session::session_from_headers(&headers))
}

#[cfg(not(feature = "ssr"))]
#[allow(dead_code)]
async fn session_from_request() -> Result<SessionData, ServerFnError> {
    Ok(SessionData::default())
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let session = RwSignal::new(SessionData::default());
    let loaded = RwSignal::new(false);

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(data) = load_session().await {
                session.set(data);
            }
            loaded.set(true);
        });
    });

    provide_context(session);
    provide_context(loaded);

    view! {
        <Stylesheet id="leptos" href="/pkg/whole-risk.css"/>
        <Title text="Whole Risk"/>
        <Router>
            <div class="wr-app">
                <Topbar actions=view! {
                    <Tag>"Mocked sign-in"</Tag>
                }.into_any()/>
                <Routes fallback=|| view! { <p>"Page not found."</p> }.into_view()>
                    <Route path=path!("/") view=LandingPage/>
                    <Route path=path!("/signin") view=SigninPage/>
                    <Route path=path!("/consent") view=ConsentPage/>
                    <Route path=path!("/consent-complete") view=ConsentCompletePage/>
                    <Route path=path!("/chat") view=ChatPage/>
                    <Route path=path!("/report") view=ReportPage/>
                    <Route path=path!("/dashboard") view=DashboardPage/>
                </Routes>
            </div>
        </Router>
    }
}

fn session() -> RwSignal<SessionData> {
    expect_context::<RwSignal<SessionData>>()
}

fn loaded() -> RwSignal<bool> {
    expect_context::<RwSignal<bool>>()
}

fn persist(data: SessionData) {
    session().set(data.clone());
    leptos::task::spawn_local(async move {
        let _ = save_session(data).await;
    });
}

fn redirect_if_signed_out() {
    let navigate = use_navigate();
    Effect::new(move |_| {
        if loaded().get() && !session().get().signed_in {
            navigate("/signin", Default::default());
        }
    });
}

#[component]
fn LandingPage() -> impl IntoView {
    view! {
        <main class="ds-container wr-stack">
            <PageHead
                title="See the financial risks that sit next to your career.".to_string()
                subtitle="Version 1 asks a short set of questions about insurance, work, and investments. You get a written report first, then a dashboard of the same findings."
                meta=view! { <span class="ds-head-meta">"US individual"</span> }.into_any()
            />
            <Card
                title="What this first version does".to_string()
                description="High-level categories, not a planning engagement.".to_string()
            >
                <ul>
                    <li>"For one person in the United States"</li>
                    <li>"Chat onboarding, then a report-first assessment"</li>
                    <li>"Educational findings, with a clear not-advice line"</li>
                </ul>
                <div class="wr-actions">
                    <a class="ds-btn ds-btn-primary" href="/signin">"Continue"</a>
                </div>
            </Card>
        </main>
    }
}

#[component]
fn SigninPage() -> impl IntoView {
    let oauth = RwSignal::new(false);
    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(configured) = auth_mode().await {
                oauth.set(configured);
            }
        });
    });

    view! {
        <main class="ds-container wr-narrow wr-stack">
            <PageHead
                title="Sign in with ChatGPT".to_string()
                subtitle=Signal::derive(move || {
                    if oauth.get() {
                        "Whole Risk uses the ChatGPT account you already have.".to_string()
                    } else {
                        "Whole Risk uses the ChatGPT account you already have. Sign-in is mocked until OpenAI client credentials are configured.".to_string()
                    }
                })
            />
            <Card>
                <p>
                    "A real integration shares your name, email, and profile picture. It does not share ChatGPT conversations or an API key."
                </p>
                <div class="wr-actions">
                    <a class="ds-btn ds-btn-primary" href="/consent">"Sign in with ChatGPT"</a>
                    <a class="ds-btn ds-btn-ghost" href="/">"Back"</a>
                </div>
            </Card>
        </main>
    }
}

#[component]
fn ConsentPage() -> impl IntoView {
    view! {
        <main class="ds-container wr-narrow wr-stack">
            <PageHead
                title="Use your ChatGPT plan?".to_string()
                subtitle="Sign-in and plan usage are separate permissions."
            />
            <Card>
                <p>
                    "If you allow plan usage, eligible chat turns in Whole Risk can count against your ChatGPT allowance. You can manage app limits in ChatGPT settings."
                </p>
                <div class="wr-stack">
                    <form method="post" action="/auth/start">
                        <input type="hidden" name="plan_usage" value="true"/>
                        <button class="ds-btn ds-btn-primary" type="submit">
                            "Sign in and allow plan usage"
                        </button>
                    </form>
                    <form method="post" action="/auth/start">
                        <input type="hidden" name="plan_usage" value="false"/>
                        <button class="ds-btn ds-btn-outline" type="submit">
                            "Sign in without plan usage"
                        </button>
                    </form>
                </div>
                <p class="ds-helper">
                    "If plan usage is declined, version 1 still continues so the report flow can be reviewed. A later version will need a real fallback."
                </p>
            </Card>
        </main>
    }
}

#[component]
fn ConsentCompletePage() -> impl IntoView {
    let navigate = use_navigate();
    Effect::new(move |_| {
        leptos::task::spawn_local({
            let navigate = navigate.clone();
            async move {
                if let Ok(mut data) = load_session().await {
                    data.profile = empty_profile();
                    data.messages = start_chat_messages();
                    data.step_index = 0;
                    data.chat_started = true;
                    let _ = save_session(data.clone()).await;
                    session().set(data);
                    navigate("/chat", Default::default());
                }
            }
        });
    });
    view! {
        <main class="ds-container wr-stack">
            <p>"Starting onboarding…"</p>
        </main>
    }
}

#[component]
fn ChatPage() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let chat_error = RwSignal::new(String::new());

    redirect_if_signed_out();

    let answer = move |choice: ChatChoice| {
        let mut data = session().get();
        let steps = steps_for(&data.profile);
        let Some(current) = steps.get(data.step_index).cloned() else {
            return;
        };
        data.profile = apply_choice(&data.profile, current.id, choice.id);
        let next_steps = steps_for(&data.profile);
        let next_index = data.step_index + 1;
        data.messages.push(ChatMessage {
            id: format!("a-{}", data.step_index),
            role: MessageRole::User,
            text: choice.label.to_string(),
        });
        if next_index < next_steps.len() {
            data.messages.push(ChatMessage {
                id: format!("q-{next_index}"),
                role: MessageRole::Assistant,
                text: step_prompt(&next_steps[next_index]),
            });
        } else {
            data.messages.push(ChatMessage {
                id: "done".into(),
                role: MessageRole::Assistant,
                text: DONE_PROMPT.into(),
            });
        }
        data.step_index = next_index;
        persist(data);
        draft.set(String::new());
        chat_error.set(String::new());
    };

    let submit_draft = move || {
        let data = session().get();
        let steps = steps_for(&data.profile);
        let Some(current) = steps.get(data.step_index) else {
            return;
        };
        match match_free_text(current, &draft.get()) {
            Some(choice) => answer(choice.clone()),
            None => chat_error.set("Choose one of the suggested replies, or type a close match.".into()),
        }
    };

    view! {
        <main class="ds-container">
            <PageHead
                title="Onboarding".to_string()
                subtitle=Signal::derive(move || {
                    if session().get().plan_usage == Some(true) {
                        "ChatGPT plan usage allowed for this session.".to_string()
                    } else {
                        "Signed in without ChatGPT plan usage.".to_string()
                    }
                })
                meta=view! {
                    <span class="ds-head-meta">
                        "Question "
                        <strong>
                            {move || {
                                let data = session().get();
                                let total = steps_for(&data.profile).len();
                                (data.step_index + 1).min(total).to_string()
                            }}
                        </strong>
                        {move || format!(" / {}", steps_for(&session().get().profile).len())}
                    </span>
                }.into_any()
            />
            <Card class="wr-chat">
                <div class="wr-thread">
                    <For
                        each=move || session().get().messages
                        key=|message| message.id.clone()
                        children=move |message| {
                            let class_name = if message.role == MessageRole::User {
                                "wr-bubble user"
                            } else {
                                "wr-bubble assistant"
                            };
                            let role = if message.role == MessageRole::Assistant {
                                "Whole Risk"
                            } else {
                                "You"
                            };
                            view! {
                                <article class=class_name>
                                    <p class="wr-role">{role}</p>
                                    <p>{message.text}</p>
                                </article>
                            }
                        }
                    />
                </div>
                {move || {
                    let data = session().get();
                    let steps = steps_for(&data.profile);
                    if data.step_index < steps.len() {
                        let current = steps[data.step_index].clone();
                        view! {
                            <div class="wr-composer">
                                <div class="wr-actions">
                                    {current.choices.iter().map(|choice| {
                                        let choice = choice.clone();
                                        let class_name = if choice.sample {
                                            "ds-btn ds-btn-primary ds-btn-sm"
                                        } else {
                                            "ds-btn ds-btn-outline ds-btn-sm"
                                        };
                                        let label = if choice.sample {
                                            format!("{} · Sample", choice.label)
                                        } else {
                                            choice.label.to_string()
                                        };
                                        view! {
                                            <button class=class_name type="button" on:click={
                                                let choice = choice.clone();
                                                move |_| answer(choice.clone())
                                            }>
                                                {label}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                                <form class="wr-draft" on:submit=move |ev| {
                                    ev.prevent_default();
                                    submit_draft();
                                }>
                                    <input
                                        class="ds-input"
                                        prop:value=move || draft.get()
                                        on:input=move |ev| draft.set(event_target_value(&ev))
                                        placeholder="Or type a short answer"
                                        aria-label="Your answer"
                                        aria-invalid=move || if chat_error.get().is_empty() { "false" } else { "true" }
                                    />
                                    <button class="ds-btn ds-btn-primary" type="submit">"Send"</button>
                                </form>
                                {move || {
                                    let error = chat_error.get();
                                    (!error.is_empty()).then(|| view! { <p class="ds-error">{error}</p> })
                                }}
                                <p class="ds-helper">
                                    "Sample-path replies are marked. Other answers change the report."
                                </p>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="wr-composer">
                                <a class="ds-btn ds-btn-primary" href="/report">"Read the first report"</a>
                            </div>
                        }.into_any()
                    }
                }}
            </Card>
        </main>
    }
}

fn coverage_tone(status: CoverageStatus) -> &'static str {
    match status {
        CoverageStatus::InPlace => "teal",
        CoverageStatus::Gap => "red",
        CoverageStatus::Confirm => "plum",
        CoverageStatus::NotApplicable => "muted",
    }
}

fn coverage_label(status: CoverageStatus) -> &'static str {
    match status {
        CoverageStatus::InPlace => "In place",
        CoverageStatus::Gap => "Gap",
        CoverageStatus::Confirm => "Confirm",
        CoverageStatus::NotApplicable => "Not applicable",
    }
}

fn concentration_tone(level: ConcentrationLevel) -> &'static str {
    match level {
        ConcentrationLevel::High => "red",
        ConcentrationLevel::Moderate => "plum",
        ConcentrationLevel::Low => "teal",
        ConcentrationLevel::Unclear => "muted",
    }
}

fn concentration_value(level: ConcentrationLevel) -> &'static str {
    match level {
        ConcentrationLevel::High => "high",
        ConcentrationLevel::Moderate => "moderate",
        ConcentrationLevel::Low => "low",
        ConcentrationLevel::Unclear => "unclear",
    }
}

fn finding_status(finding_id: &str, tone: FindingTone) -> (&'static str, &'static str) {
    if finding_id == "concentration" {
        return ("red", "High");
    }
    match tone {
        FindingTone::Gap => ("red", "Gap"),
        FindingTone::Ok => ("teal", "Clear"),
        FindingTone::Watch => ("plum", "Review"),
    }
}

fn current_assessment() -> crate::types::Assessment {
    assess(&session().get().profile)
}

#[component]
fn ReportPage() -> impl IntoView {
    redirect_if_signed_out();

    view! {
        <main class="ds-container wr-stack">
            {move || {
                let assessment = current_assessment();
                let findings = assessment.findings.clone();
                let actions = assessment.actions.clone();
                view! {
                    <PageHead
                        title=assessment.headline.clone()
                        subtitle="First risk report"
                    />
                    <Card>
                        <p>{assessment.picture.clone()}</p>
                    </Card>
                    <Card title="Findings".to_string()>
                        {findings.into_iter().map(|finding| {
                            let (tone, label) = finding_status(&finding.id, finding.tone);
                            view! {
                                <div class="wr-finding">
                                    <Status tone=tone>{label}</Status>
                                    <h3 class="ds-card-title">{finding.title}</h3>
                                    <p class="ds-card-desc">{finding.body}</p>
                                </div>
                            }
                        }).collect_view()}
                    </Card>
                    <Card title="Suggested actions".to_string()>
                        <ol>
                            {actions.into_iter().map(|action| {
                                view! {
                                    <li>
                                        <strong>{format!("{}.", action.title)}</strong>
                                        " "
                                        {action.body}
                                    </li>
                                }
                            }).collect_view()}
                        </ol>
                    </Card>
                }
            }}
            <Card
                title="Not assessed in version 1".to_string()
                description="Later versions go deeper on financial risk. This report does not grade policy quality or name securities.".to_string()
            >
                <p>
                    "Cash, debt, housing equity, taxes, retirement income, estate, longevity, inflation, crypto, prediction markets, and location risk are later work."
                </p>
            </Card>
            <p class="wr-disclaimer">{DISCLAIMER}</p>
            <div class="wr-actions">
                <a class="ds-btn ds-btn-primary" href="/dashboard">"Open the dashboard"</a>
                <a class="ds-btn ds-btn-outline" href="/consent">"Start the chat again"</a>
            </div>
        </main>
    }
}

#[component]
fn DashboardPage() -> impl IntoView {
    redirect_if_signed_out();

    view! {
        <main class="ds-container wr-stack">
            <PageHead
                title="Visual summary of the same report".to_string()
                subtitle="The dashboard restates the report. It does not add a second analysis."
                meta=view! {
                    <a class="ds-btn ds-btn-outline" href="/report">"Back to the report"</a>
                }.into_any()
            />
            {move || {
                let assessment = current_assessment();
                let gap_count = assessment
                    .coverage
                    .iter()
                    .filter(|item| item.status == CoverageStatus::Gap)
                    .count();
                let coverage = assessment.coverage.clone();
                let actions = assessment.actions.clone();
                let findings = assessment.findings.clone();
                view! {
                    <div class="ds-grid ds-grid-4">
                        <KpiCard
                            label="Coverage gaps".to_string()
                            value=gap_count.to_string()
                            delta={if gap_count > 0 { "Open".to_string() } else { "None".to_string() }}
                            delta_tone={if gap_count > 0 { "red" } else { "teal" }}
                            sub="Essential categories in version 1".to_string()
                        />
                        <KpiCard
                            label="Concentration".to_string()
                            value=concentration_value(assessment.concentration_level).to_string()
                            sub="Career and portfolio overlap".to_string()
                        />
                        <KpiCard
                            label="Findings".to_string()
                            value=assessment.findings.len().to_string()
                            sub="Same findings as the report".to_string()
                        />
                        <KpiCard
                            label="Suggested actions".to_string()
                            value=assessment.actions.len().to_string()
                            sub="Educational next steps".to_string()
                        />
                    </div>
                    <div class="ds-grid ds-grid-main">
                        <Card title="Coverage".to_string() description="Status from the coarse answers".to_string()>
                            <div class="ds-table-wrap">
                                <table class="ds-table">
                                    <thead>
                                        <tr>
                                            <th>"Category"</th>
                                            <th>"Detail"</th>
                                            <th>"Status"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {coverage.into_iter().map(|item: CoverageItem| {
                                            view! {
                                                <tr>
                                                    <td>{item.label}</td>
                                                    <td>{item.detail}</td>
                                                    <td>
                                                        <Status tone=coverage_tone(item.status)>
                                                            {coverage_label(item.status)}
                                                        </Status>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </Card>
                        <div class="wr-stack">
                            <Card title="Concentration".to_string()>
                                <Status tone=concentration_tone(assessment.concentration_level)>
                                    {concentration_value(assessment.concentration_level)}
                                </Status>
                                <h3 class="ds-card-title">{assessment.concentration_label.clone()}</h3>
                                <p class="ds-card-desc">{assessment.concentration_detail.clone()}</p>
                            </Card>
                            <Card title="Next actions".to_string()>
                                <ol>
                                    {actions.into_iter().map(|action| {
                                        view! { <li>{action.title}</li> }
                                    }).collect_view()}
                                </ol>
                            </Card>
                        </div>
                    </div>
                    <Card title="Findings".to_string()>
                        <ul>
                            {findings.into_iter().map(|finding| {
                                view! { <li>{finding.title}</li> }
                            }).collect_view()}
                        </ul>
                    </Card>
                }
            }}
            <p class="wr-disclaimer">{DISCLAIMER}</p>
        </main>
    }
}

#[allow(dead_code)]
fn _screen_marker(_: Screen, _: Profile) {}
