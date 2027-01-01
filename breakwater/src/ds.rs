use leptos::prelude::*;

#[component]
pub fn Topbar(actions: AnyView) -> impl IntoView {
    view! {
        <header class="ds-topbar">
            <div class="ds-topbar-inner">
                <a href="/" class="ds-brand">
                    <img src="/favicon.svg" alt="" width="22" height="22"/>
                    "Breakwater"
                </a>
                <div class="ds-row">{actions}</div>
            </div>
        </header>
    }
}

#[component]
pub fn PageHead(
    title: String,
    #[prop(optional, into)] subtitle: Option<Signal<String>>,
    #[prop(optional)] meta: Option<AnyView>,
) -> impl IntoView {
    view! {
        <div class="ds-page-head">
            <div>
                <h1 class="ds-page-title">{title}</h1>
                {subtitle.map(|text| view! { <p class="ds-page-sub">{move || text.get()}</p> })}
            </div>
            {meta}
        </div>
    }
}

#[component]
pub fn Card(
    #[prop(optional)] title: Option<String>,
    #[prop(optional)] description: Option<String>,
    #[prop(optional)] class: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let class_name = match class {
        Some(extra) => format!("ds-card {extra}"),
        None => "ds-card".to_string(),
    };
    view! {
        <div class=class_name>
            {(title.is_some() || description.is_some()).then(|| {
                view! {
                    <div class="ds-card-head">
                        <div>
                            {title.clone().map(|text| view! { <h2 class="ds-card-title">{text}</h2> })}
                            {description.clone().map(|text| view! { <p class="ds-card-desc">{text}</p> })}
                        </div>
                    </div>
                }
            })}
            {children()}
        </div>
    }
}

#[component]
pub fn Tag(children: Children) -> impl IntoView {
    view! { <span class="ds-tag">{children()}</span> }
}

#[component]
pub fn Status(tone: &'static str, children: Children) -> impl IntoView {
    let class_name = format!("ds-status ds-status-{tone}");
    view! {
        <span class=class_name>
            <span class="ds-status-sq" aria-hidden="true"></span>
            {children()}
        </span>
    }
}

#[component]
pub fn KpiCard(
    label: String,
    value: String,
    #[prop(optional)] delta: Option<String>,
    #[prop(optional)] delta_tone: Option<&'static str>,
    #[prop(optional)] sub: Option<String>,
) -> impl IntoView {
    let tone = delta_tone.unwrap_or("muted");
    view! {
        <div class="ds-card ds-kpi">
            <div class="ds-kpi-top">
                <span class="ds-kpi-label">{label}</span>
                {delta.map(|text| {
                    let class_name = format!("ds-delta ds-delta-{tone}");
                    view! { <span class=class_name>{text}</span> }
                })}
            </div>
            <div class="ds-kpi-val">{value}</div>
            {sub.map(|text| view! { <div class="ds-kpi-sub">{text}</div> })}
        </div>
    }
}
