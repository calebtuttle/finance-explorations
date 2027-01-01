use crate::assess::assess;
use crate::ds::{Card, KpiCard, PageHead, Status, Tag, Topbar};
use crate::onboarding::{example, steps_for};
use crate::types::{Assessment, CoverageItem, CoverageStatus, SessionData, StepId, Tier};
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

#[derive(Clone, Copy)]
struct AppState {
    data: RwSignal<SessionData>,
    loaded: RwSignal<bool>,
    failed: RwSignal<bool>,
    mocked: RwSignal<Option<bool>>,
}

fn state() -> AppState {
    expect_context()
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let app = AppState {
        data: RwSignal::new(SessionData::default()),
        loaded: RwSignal::new(false),
        failed: RwSignal::new(false),
        mocked: RwSignal::new(None),
    };
    provide_context(app);
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use gloo_net::http::Request;
        leptos::task::spawn_local(async move {
            let result = async {
                Request::get("/api/session")
                    .send()
                    .await?
                    .json::<SessionData>()
                    .await
            }
            .await;
            match result {
                Ok(data) => {
                    app.data.set(data);
                    app.loaded.set(true);
                }
                Err(_) => app.failed.set(true),
            }
        });
        leptos::task::spawn_local(async move {
            if let Ok(response) = Request::get("/api/auth-config").send().await {
                if let Ok(config) = response.json::<serde_json::Value>().await {
                    app.mocked
                        .set(config["oauth_configured"].as_bool().map(|v| !v));
                }
            }
        });
    });
    view! {
        <Stylesheet id="leptos" href="/pkg/breakwater.css"/>
        <Title text="Breakwater"/>
        <Router>
            <div class="bw-app">
                <Topbar actions=view! {
                    {move || (app.mocked.get()==Some(true) || app.data.get().mocked_auth).then(|| view!{<Tag>"Mocked sign-in"</Tag>})}
                    {move || app.data.get().signed_in.then(|| view!{
                        <form method="post" action="/auth/logout">
                            <button class="ds-btn ds-btn-ghost ds-btn-sm">"Sign out and clear"</button>
                        </form>
                    })}
                }.into_any()/>
                {move || app.failed.get().then(|| view!{<p class="ds-container" role="alert">"Could not load this session. Reload the page to try again."</p>})}
                <Routes fallback=|| view! { <p>"Page not found."</p> }.into_view()>
                    <Route path=path!("/") view=LandingPage/>
                    <Route path=path!("/signin") view=SigninPage/>
                    <Route path=path!("/consent") view=ConsentPage/>
                    <Route path=path!("/chat") view=ChatPage/>
                    <Route path=path!("/report") view=|| view!{<Review sample=false dashboard=false/>}/>
                    <Route path=path!("/dashboard") view=|| view!{<Review sample=false dashboard=true/>}/>
                    <Route path=path!("/example") view=|| view!{<Review sample=true dashboard=false/>}/>
                    <Route path=path!("/example/dashboard") view=|| view!{<Review sample=true dashboard=true/>}/>
                </Routes>
            </div>
        </Router>
    }
}

#[component]
fn StartLink() -> impl IntoView {
    let data = state().data;
    view! {
        {move || {
            let session = data.get();
            let (path,label) = if !session.signed_in { ("/signin","Start a review") }
                else if session.profile.complete() {("/report","Open your report")}
                else {("/chat","Continue your review")};
            view!{ <a class="ds-btn ds-btn-primary" href=path>{label}</a> }
        }}
    }
}

#[component]
fn LandingPage() -> impl IntoView {
    view! {
        <main class="ds-container bw-landing">
            <section class="bw-hero">
                <div>
                    <p class="bw-kicker">"Personal finance  /  Risk review"</p>
                    <h1>"Where are your finances most exposed?"</h1>
                    <p class="bw-lede">"See how a change in income, an illness or a market downturn could affect you and the people who rely on you."</p>
                    <div class="bw-actions">
                        <StartLink/>
                        <a class="ds-btn ds-btn-outline" href="/example">"Read a sample report"</a>
                    </div>
                </div>
                <img src="/harbor.svg" alt="" width="480" height="330"/>
            </section>
            <section class="bw-intro ds-grid ds-grid-3">
                <div><h2>"One conversation"</h2><p>"Answer short questions about your finances in the US. Estimates are welcome. No account links or documents needed."</p></div>
                <div><h2>"Eight areas of risk"</h2><p>"Review insurance, work, investments, cash, debt, housing, retirement and your family’s financial arrangements together."</p></div>
                <div><h2>"A report to keep"</h2><p>"Read the findings, check what’s uncertain and print a copy to discuss with your family or advisor."</p></div>
            </section>
            <p class="bw-disclaimer">{DISCLAIMER}</p>
        </main>
    }
}

#[component]
fn SigninPage() -> impl IntoView {
    let mocked = state().mocked;
    view! {
        <main class="ds-container bw-narrow bw-stack">
            <PageHead title="Start your review".to_string() subtitle="One person answers, with the option to include family wellbeing."/>
            <Card>
                <p>{move || match mocked.get() {
                    Some(true)=>"This prototype simulates sign-in. No ChatGPT account is required. Use fictional information to try the review.",
                    Some(false)=>"Sign in with ChatGPT to identify yourself. Your ChatGPT conversations stay private.",
                    None=>"Checking sign-in availability…",
                }}</p>
                <p>"This prototype stores answers in a signed, unencrypted browser cookie for up to 14 days after your last update. Sign out to clear them from this browser."</p>
                <div class="bw-actions">
                    <a class="ds-btn ds-btn-primary" href="/consent">"Continue to sign-in"</a>
                    <a class="ds-btn ds-btn-ghost" href="/">"Back"</a>
                </div>
            </Card>
        </main>
    }
}

#[component]
fn ConsentPage() -> impl IntoView {
    view! {
        <main class="ds-container bw-narrow bw-stack">
            <PageHead title="Sign in with ChatGPT".to_string() subtitle="Using your ChatGPT plan is optional."/>
            <Card>
                <p>"This review uses fixed rules. Both options give you the full report, and this version makes no model calls."</p>
                <p>"If you allow plan usage, eligible future requests could count toward your ChatGPT allowance."</p>
                <div class="bw-actions">
                    <form method="post" action="/auth/start">
                        <button class="ds-btn ds-btn-outline" name="plan_usage" value="false" type="submit">"Sign in without plan usage"</button>
                    </form>
                    <form method="post" action="/auth/start">
                        <button class="ds-btn ds-btn-outline" name="plan_usage" value="true" type="submit">"Sign in and allow plan usage"</button>
                    </form>
                </div>
            </Card>
        </main>
    }
}

fn require_session(complete: bool) {
    let app = state();
    let navigate = use_navigate();
    Effect::new(move |_| {
        if app.loaded.get() {
            let data = app.data.get();
            if !data.signed_in {
                navigate("/signin", Default::default());
            } else if complete && !data.profile.complete() {
                navigate("/chat", Default::default());
            }
        }
    });
}

#[component]
fn ChatPage() -> impl IntoView {
    require_session(false);
    let data = state().data;
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new("");
    let saving = RwSignal::new(false);
    let editing = RwSignal::new(None::<StepId>);
    let edit = move |step| {
        draft.set(String::new());
        error.set("");
        editing.set(step);
    };
    let update = move |id, answer| {
        if saving.get_untracked() {
            return;
        }
        let mut next = data.get_untracked();
        next.profile.respond(id, answer);
        saving.set(true);
        error.set("");
        leptos::task::spawn_local(async move {
            if save_session(next.clone()).await.is_ok() {
                data.set(next);
                edit(None);
            } else {
                error.set("Could not save this change. Try again or reload to check your session.");
            }
            saving.set(false);
        });
    };
    view! {
        <main class="ds-container bw-chat bw-stack">
            {move || {
                let session = data.get();
                if !session.signed_in {return view!{<p>"Loading your review…"</p>}.into_any();}
                let p = session.profile;
                let steps = steps_for(&p);
                let change = editing.get();
                let i = steps.iter().position(|s| match change {
                    Some(id) => id == s.id,
                    None => !p.0.contains_key(&s.id),
                }).unwrap_or(steps.len());
                let previous = i.checked_sub(1).map(|n| &steps[n]);
                let back = previous.map(|q|q.id);
                let count = p.0.len();
                let panel = if let Some(step) = steps.get(i) {
                    let step = step.clone();
                    let options = step.choices;
                    let current = step.id;
                    view!{
                        <section aria-live="polite">
                            <p class="bw-kicker">{format!("Question {:02}  /  {}",i+1,step.section)}</p>
                            {if change.is_some() {
                                Some(view!{<p class="bw-previous">{format!("Your answer · {}",step.label(p.answer(current)).unwrap_or_default())}</p>})
                            } else {
                                previous.map(|q|view!{<p class="bw-previous">{format!("{}  ·  {}",q.prompt,q.label(p.answer(q.id)).unwrap_or_default())}</p>})
                            }}
                            <h1 class="ds-page-title">{step.prompt}</h1>
                            <div class="bw-actions bw-choices">
                                {options.iter().map(|&(id,label)| view!{
                                    <button class="ds-btn ds-btn-outline" type="button" disabled=move || saving.get()
                                      on:click=move |_| update(current,id)>{label}</button>
                                }).collect_view()}
                            </div>
                            <form class="bw-draft" on:submit=move |ev| {
                                ev.prevent_default();
                                match step.parse(&draft.get_untracked()) {
                                    Some(value)=>update(current,value),
                                    None=>error.set("Choose a reply or type a closer match."),
                                }
                            }>
                                <input class="ds-input" placeholder="Or type a short reply" aria-label="Your reply"
                                  prop:value=move || draft.get() disabled=move || saving.get()
                                  on:input=move |ev| draft.set(event_target_value(&ev))/>
                                <button class="ds-btn ds-btn-primary" disabled=move || saving.get()>"Send"</button>
                            </form>
                        </section>
                    }.into_any()
                } else {
                    view!{
                        <section>
                            <p class="bw-kicker">"Review complete"</p>
                            <h1 class="ds-page-title">"Your report is ready."</h1>
                            <p>"Check your answers below or go straight to your findings."</p>
                            <a class="ds-btn ds-btn-primary" href="/report">"Read your report"</a>
                        </section>
                    }.into_any()
                };
                view! {
                    <Card>
                        {panel}
                        <p role="alert" class="ds-error">{move || error.get()}</p>
                        {(i>0 || change.is_some()).then(|| view!{
                            <button class="ds-btn ds-btn-ghost ds-btn-sm" disabled=move || saving.get()
                              on:click=move |_| edit(if change.is_some(){None}else{back})>
                              {if change.is_some() {"Cancel edit"} else {"Back one question"}}
                            </button>
                        })}
                    </Card>
                    {(count>0).then(|| view!{
                        <details class="ds-card">
                            <summary>{format!("Review answers ({count})")}</summary>
                            <p class="ds-helper">"Changing an answer may change the follow-up questions. Other replies are saved."</p>
                            {steps.iter().filter(|q|p.0.contains_key(&q.id)).map(|q| {let id=q.id; view!{
                                <div class="ds-list-row">
                                    <div>{q.prompt}<br/><strong>{q.label(p.answer(q.id))}</strong></div>
                                    <button class="ds-btn ds-btn-outline ds-btn-sm" disabled=move || saving.get()
                                      on:click=move |_| edit(Some(id))>"Edit"</button>
                                </div>
                            }}).collect_view()}
                        </details>
                    })}
                }.into_any()
            }}
        </main>
    }
}

fn coverage_text(status: CoverageStatus) -> (&'static str, &'static str) {
    match status {
        CoverageStatus::InPlace => ("teal", "In place"),
        CoverageStatus::Missing => ("red", "Missing"),
        CoverageStatus::NotHeld => ("muted", "Not held"),
        CoverageStatus::Confirm => ("plum", "Confirm"),
        CoverageStatus::NotApplicable => ("muted", "Not applicable"),
        CoverageStatus::NotAssessed => ("muted", "Not assessed"),
    }
}

#[component]
fn Inventory(items: Vec<CoverageItem>) -> impl IntoView {
    view! {
        <section class="bw-policies">
            <h2>"Insurance inventory"</h2>
            <p class="ds-muted">"In place means you reported coverage. We haven’t checked whether it would be enough. Essential policies are the first group we review. Additional policies never count as missing essentials."</p>
            <div class="ds-grid ds-grid-2 bw-inventory">
                {[Tier::Essential,Tier::Additional].into_iter().map(|tier| {
                    let title = if tier==Tier::Essential {"Essential protection"} else {"Additional protection"};
                    let rows = items.iter().filter(|item| item.tier==tier).map(|item|{
                        let (tone,label) = coverage_text(item.status);
                        view!{
                            <div class="ds-list-row">
                                <div><strong class="ds-list-title">{item.label}</strong><div class="ds-list-meta">{item.detail}</div></div>
                                <Status tone=tone>{label}</Status>
                            </div>
                        }
                    }).collect_view();
                    view!{<Card title=title.to_string()>{rows}</Card>}
                }).collect_view()}
            </div>
        </section>
    }
}

#[component]
fn Review(sample: bool, dashboard: bool) -> impl IntoView {
    let data = state().data;
    if !sample {
        require_session(true);
    }
    let report = if sample { "/example" } else { "/report" };
    let summary = if sample {
        "/example/dashboard"
    } else {
        "/dashboard"
    };
    view! {
        <main class="ds-container bw-report bw-stack">
            {move || {
                let profile = if sample { example() } else {
                    let session = data.get();
                    if !session.signed_in || !session.profile.complete() {
                        return view!{<p>"Loading your review…"</p>}.into_any();
                    }
                    session.profile
                };
                let assessment = assess(&profile);
                let missing = assessment.missing();
                let Assessment {picture, coverage, findings, actions, unanswered, connections} = assessment;
                let intro = if dashboard {"Risk dashboard"} else {"Financial risk review"};
                let scope = if sample {"Sample report  /  Fictional household"} else {"Personal report  /  Self-reported answers"};
                let switch_view = move || {
                    if dashboard {view!{<a class="ds-btn ds-btn-outline" href=report>"Read the report"</a>}}
                    else {view!{<a class="ds-btn ds-btn-outline" href=summary>"Open dashboard"</a>}}
                };
                let areas = move || {
                    let findings = findings.clone();
                    view!{
                    <section class="bw-findings">
                        <h2>"Findings by area"</h2>
                        <div class=if dashboard {"ds-grid ds-grid-2"} else {"bw-areas"}>
                            {findings.into_iter().enumerate().map(|(i,f)| {
                                view!{
                                    <article class=if dashboard {"ds-card"} else {"bw-area"}>
                                        <h3><span class="ds-mono">{format!("{:02}",i+1)}</span>{f.area}</h3>
                                        <div>
                                            <strong>{f.title}</strong>
                                            {(!dashboard).then(||view!{<p>{f.body}</p>})}
                                        </div>
                                    </article>
                                }
                            }).collect_view()}
                        </div>
                    </section>
                    }
                };
                view!{
                    <header class="bw-review-head">
                        <div><p class="bw-kicker">{scope}</p><h1>{intro}</h1></div>
                        <nav class="bw-actions">{switch_view()}
                            {if sample {view!{<StartLink/>}.into_any()} else {
                                view!{<a class="ds-btn ds-btn-ghost" href="/chat">"Review answers"</a>}.into_any()
                            }}
                        </nav>
                    </header>
                    {if dashboard {
                        view!{
                            <div class="ds-grid ds-grid-3 bw-kpis">
                                <KpiCard label="Missing essentials".to_string() value=missing.to_string() sub="Reported insurance gaps".to_string()/>
                                <KpiCard label="Open questions".to_string() value=unanswered.len().to_string() sub="Answers marked uncertain".to_string()/>
                                <KpiCard label="Connections".to_string() value=connections.len().to_string() sub="Risks that may coincide".to_string()/>
                            </div>
                        }.into_any()
                    } else {view!{<p class="bw-lede">{picture}</p>}.into_any()}}
                    {dashboard.then(&areas)}
                    {(!connections.is_empty()).then(||view!{
                        <section class="bw-connections">
                            <h2>"Where risks overlap"</h2>
                            {connections.into_iter().map(|note|view!{<p>{note}</p>}).collect_view()}
                        </section>
                    })}
                    <section class="bw-checks">
                        <h2>"What to check next"</h2>
                        <ol>{actions.into_iter().map(|action|view!{<li>{action}</li>}).collect_view()}</ol>
                    </section>
                    {(!dashboard).then(areas)}
                    <Inventory items=coverage/>
                    {(!unanswered.is_empty()).then(||view!{
                        <section>
                            <h2>"Open questions"</h2>
                            <ul>{unanswered.into_iter().map(|q|view!{<li>{q}</li>}).collect_view()}</ul>
                        </section>
                    })}
                    <section class="bw-limits">
                        <h2>"Scope of this review"</h2>
                        <p>"This review uses one person’s answers and a standard order of checks. It does not verify policy terms, measure losses, project retirement income or evaluate taxes and legal documents."</p>
                        <p class="bw-disclaimer">{DISCLAIMER}</p>
                    </section>
                    <nav class="bw-actions">{switch_view()}<a class="ds-btn ds-btn-ghost" href="/">"Home"</a></nav>
                }.into_any()
            }}
        </main>
    }
}
