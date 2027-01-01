use crate::onboarding::steps_for;
use crate::types::{
    Answer, Assessment, CoverageItem, CoverageStatus, Finding, Profile, StepId, Tier,
};
use Answer::*;
use CoverageStatus::*;
use StepId::*;
use Tier::*;

fn coverage(p: &Profile) -> Vec<CoverageItem> {
    let mut items = Vec::new();
    let mut policy = |step, label, detail, tier, applies| {
        let status = match (applies, p.answer(step)) {
            (No, _) => NotApplicable,
            (Unsure, _) | (_, Unsure) => Confirm,
            (_, Yes) => InPlace,
            (_, No) if tier == Essential => Missing,
            (_, No) => NotHeld,
            _ => NotAssessed,
        };
        items.push(CoverageItem {
            label,
            detail,
            tier,
            status,
        });
    };
    policy(Health, "Health", "Your medical expenses", Essential, Yes);
    if p.yes(Family) {
        policy(
            FamilyHealth,
            "Family health",
            "Medical expenses for the rest of your family",
            Essential,
            Yes,
        );
    }
    policy(
        Disability,
        "Long-term disability",
        "Extended loss of earnings",
        Essential,
        p.answer(Earnings),
    );
    let life_tier = if p.answer(Dependents) == No {
        Additional
    } else {
        Essential
    };
    policy(
        Life,
        "Life",
        "Support or care that others would lose",
        life_tier,
        if p.answer(Dependents) == Unsure {
            Unsure
        } else {
            Yes
        },
    );
    policy(
        Auto,
        "Auto",
        "Driving liability and vehicle losses",
        Essential,
        p.answer(Drives),
    );
    let housed = match p.answer(Housing) {
        Own | Rent => Yes,
        Neither => No,
        _ => Unsure,
    };
    let home = match p.answer(Housing) {
        Own => "Homeowners",
        Rent => "Renters",
        _ => "Home or renters",
    };
    policy(
        HomeCovered,
        home,
        "Property loss and personal liability",
        Essential,
        housed,
    );
    policy(
        Umbrella,
        "Umbrella liability",
        "Liability above underlying limits",
        Additional,
        Yes,
    );
    policy(
        ShortTerm,
        "Short-term disability",
        "Temporary loss of earnings",
        Additional,
        p.answer(Earnings),
    );
    policy(
        LongCare,
        "Long-term care",
        "Extended help with daily living",
        Additional,
        Yes,
    );
    policy(
        Flood,
        "Flood",
        "Flood damage to property",
        Additional,
        housed,
    );
    policy(
        Quake,
        "Earthquake",
        "Earthquake damage to property",
        Additional,
        housed,
    );
    for (label, detail) in [
        (
            "Professional liability",
            "Claims related to professional services",
        ),
        ("Critical illness", "Costs following a qualifying diagnosis"),
        ("Pet", "Veterinary expenses"),
        ("Travel", "Trip disruptions and emergencies"),
        ("Identity theft", "Costs of recovering from identity theft"),
    ] {
        items.push(CoverageItem {
            label,
            detail,
            tier: Additional,
            status: NotAssessed,
        });
    }
    items
}

fn connections(p: &Profile) -> Vec<&'static str> {
    let mut notes = Vec::new();
    if p.yes(Sources) && p.answer(Cash) == UnderOne {
        notes.push(if matches!(p.answer(Debt), Manageable|Strained) {
            "If your one income source stopped, your cash would cover less than a month of essentials while debt payments continued."
        } else {
            "You rely on one income source. If it stopped, your cash would cover less than a month of essential spending."
        });
    }
    if p.yes(Dependents) && p.answer(Life) == No {
        notes.push("Someone relies on your financial support or care. You reported no life insurance. Other resources would need to cover the loss of that support.");
    }
    if p.yes(Earnings) && p.answer(Disability) == No && (p.yes(Dependents) || p.yes(Family)) {
        notes.push("You rely on earnings and reported no long-term disability insurance. An extended illness could affect both your own expenses and the support available to others.");
    }
    if p.yes(IndustryTilt) || (p.answer(Portfolio) == Employer && p.0.contains_key(&Industry)) {
        notes.push("A downturn could reduce both your earnings and the value of your investments just when you might need to draw on them.");
    }
    if p.yes(Locked) && matches!(p.answer(Cash), UnderOne | OneToThree) {
        notes.push("Cash covers less than three months of expenses. Restrictions could delay access to investments after that cash runs out.");
    }
    if p.yes(HomeEquity) && p.yes(Hazard) {
        notes.push("Most of your wealth is in your home. Local property damage could affect both your housing and your net worth.");
    }
    notes
}

fn finding(area: &'static str, title: impl Into<String>, body: impl Into<String>) -> Finding {
    Finding {
        area,
        title: title.into(),
        body: body.into(),
    }
}

pub fn assess(p: &Profile) -> Assessment {
    let coverage = coverage(p);
    let missing: Vec<_> = coverage
        .iter()
        .filter(|c| c.status == Missing)
        .map(|c| c.label)
        .collect();
    let unanswered: Vec<_> = steps_for(p)
        .iter()
        .filter(|s| p.answer(s.id) == Unsure)
        .map(|s| s.prompt)
        .collect();
    let mut findings = Vec::new();
    let mut actions = Vec::new();
    let mut check = |when: bool, text: &str| {
        if when {
            actions.push(text.to_owned());
        }
    };

    let protection = if missing.is_empty() {
        "No essential policy was reported missing".into()
    } else {
        format!("Missing protection · {}", missing.join(", "))
    };
    findings.push(finding("Insurance and protection",protection,
        if coverage.iter().any(|c| c.tier==Essential && c.status==Confirm) {
            "Some essential coverage or its relevance still needs confirmation. The inventory below separates those questions from known gaps."
        } else {
            "The inventory below shows which policies you reported. Coverage limits, terms and exclusions still need a separate review."
        }));
    check(
        missing
            .iter()
            .any(|name| !matches!(*name, "Long-term disability" | "Life")),
        &format!(
            "Review how you would pay for losses in these areas without insurance — {}.",
            missing.join(", ").to_lowercase()
        ),
    );
    check(p.yes(Dependents) && p.answer(Life)!=Yes,"List the expenses and care others would need to replace if you died, along with resources available to them.");
    check(
        p.yes(Earnings) && p.answer(Disability) != Yes,
        "Check how much pay would continue during an extended illness and for how long.",
    );
    check(p.answer(Dependents)==Unsure,"Identify who relies on your financial support or unpaid work before assessing the role of life insurance.");

    check(
        p.yes(Family) && p.answer(FamilyHealth) == Unsure,
        "Confirm which family members have health coverage through work or another plan.",
    );
    let work = match p.answer(Employment) {
        Employee => "an employee",
        Contractor => "an independent contractor",
        Founder => "a business owner",
        Between => "between roles",
        Retired => "retired or outside the workforce",
        _ => "unsure of your work status",
    };
    let sector = match p.answer(Industry) {
        Technology => " in technology",
        Healthcare => " in healthcare",
        Finance => " in finance",
        Energy => " in energy",
        _ => "",
    };
    let income = match p.answer(Sources) {
        Yes => "Reliance on one income source",
        No => "No reliance on a single income source",
        _ => "Income sources need a closer look",
    };
    let stability = match p.answer(Stable) {
        Yes=>"You described income as steady month to month.",
        No=>"Income varies from month to month, so fixed payments may be harder to meet in a lean month.",
        _=>"Monthly income stability is unclear.",
    };
    let equity = match p.0.get(&Equity) {
        Some(Yes) => {
            " Equity is part of your pay. Its value and vesting schedule were not measured."
        }
        Some(Unsure) => " Equity compensation is uncertain.",
        _ => "",
    };
    findings.push(finding(
        "Employment and income",
        income,
        format!("You are {work}{sector}. {stability}{equity}"),
    ));

    let portfolio = match p.answer(Portfolio) {
        Index => "Mostly broad funds",
        Mixed => "Funds and individual stocks",
        Concentrated => "A few stocks dominate",
        Employer => "Employer stock dominates",
        NoneHeld => "No investments reported",
        _ => "Portfolio mix unclear",
    };
    let overlap = match p.0.get(&IndustryTilt) {
        Some(Yes) => "Your portfolio leans toward the same industry as your work.",
        Some(No) => "You reported no strong tilt toward your industry.",
        Some(Unsure) => "Overlap with your industry is uncertain.",
        _ if p.answer(Portfolio) == NoneHeld => {
            "There are no holdings to review for concentration."
        }
        _ => "The review did not compare holdings with an active career.",
    };
    let access = match p.0.get(&Locked) {
        Some(Yes) => " You reported restrictions on selling a large share of your investments.",
        Some(No) => " You reported no major restrictions on selling.",
        Some(Unsure) => " Access to these investments is uncertain.",
        _ => "",
    };
    findings.push(finding(
        "Investments",
        portfolio,
        format!("{overlap}{access}"),
    ));

    let cash = match p.answer(Cash) {
        UnderOne => "Less than one month",
        OneToThree => "One to under three months",
        ThreeToSix => "Three to under six months",
        SixPlus => "Six months or more",
        _ => "Unknown cash reserve",
    };
    let scope = if p.yes(Family) {
        "your family’s"
    } else {
        "your"
    };
    findings.push(finding("Liquidity",cash,format!("This estimate compares accessible cash with {scope} essential spending. The estimate does not count potential investment sales.")));
    check(matches!(p.answer(Cash),UnderOne|OneToThree|Unsure) || p.answer(Stable)==No,
        "Compare accessible cash with essential bills and debt payments if income stops. Include anyone you support.");
    check(p.yes(IndustryTilt) || matches!(p.answer(Portfolio),Employer|Concentrated),
        "Compare your largest holdings with your sources of pay. List unvested awards separately from shares you can sell.");
    check(
        p.yes(Locked),
        "Check when restricted investments can be sold and which expenses may come due first.",
    );

    let debt = match p.answer(Debt) {
        NoDebt => "No required debt payments",
        Strained => "Debt payments strain the budget",
        Manageable => "Payments feel manageable today",
        _ => "Payment burden unclear",
    };
    let rates = match p.0.get(&Variable) {
        Some(Yes)=>"At least one interest rate can change. Higher payments could leave less for essentials.",
        Some(No)=>"You reported no variable rates. Required payments still matter during a loss of income.",
        Some(Unsure)=>"You were unsure which rates could change.",
        _=>"No debt payments were included in this review.",
    };
    findings.push(finding("Debt and obligations", debt, rates));
    check(
        p.answer(Debt) == Strained || p.yes(Variable),
        "List payment amounts, due dates and when interest rates can change.",
    );

    let housing = match (p.answer(Housing), p.answer(HousingPressure)) {
        (Neither, _) => "Neither renting nor owning",
        (_, Yes) => "Housing costs strain the budget",
        (_, Unsure) => "Housing affordability unclear",
        (Own, No) => "Homeowner with manageable housing costs",
        _ => "Rent feels manageable",
    };
    let wealth = match p.0.get(&HomeEquity) {
        Some(Yes) => "Most of your net worth is tied up in your home. ",
        Some(No) => "You reported that your home represents at most half of your net worth. ",
        Some(Unsure) => "The share of wealth in your home is uncertain. ",
        _ => "",
    };
    let hazard = match p.0.get(&Hazard) {
        Some(Yes)=>"You identified a local hazard. Compare it with the events covered by your policies.",
        Some(No)=>"You reported no particular hazard concern. Local exposure was not independently verified.",
        Some(Unsure)=>"Local hazards remain an open question.", _=>"Housing costs and local hazards were outside this review.",
    };
    findings.push(finding(
        "Housing and property",
        housing,
        format!("{wealth}{hazard}"),
    ));
    check(
        p.yes(Hazard),
        "Compare local hazards with the specific events and belongings covered by your policies.",
    );
    check(p.yes(HousingPressure),"Separate required housing costs from other spending and compare them with reliable income.");

    let retirement = match p.answer(Retirement) {
        Yes => "Retirement spending reviewed",
        No => "Long-term spending remains untested",
        _ => "Retirement assumptions unclear",
    };
    findings.push(finding("Retirement and longevity",retirement,"Rising prices can change how far retirement income goes. This review does not project how long assets will last."));
    let support = match p.answer(Dependents) {
        Yes => "Others rely on your support or care",
        No => "No one relies on your income or care",
        _ => "Dependence on your support is unclear",
    };
    let bills = match p.answer(Continuity) {
        Yes => "You said someone could manage essential bills.",
        No => "You reported no backup for paying essential bills.",
        _ => "It is unclear who could handle essential bills.",
    };
    let heirs = match p.answer(Beneficiaries) {
        Yes => "You have reviewed beneficiaries.",
        No => "You have yet to review beneficiaries.",
        Neither => "You reported no applicable accounts or policies.",
        _ => "Beneficiary details need confirmation.",
    };
    findings.push(finding(
        "Family and estate",
        support,
        format!("{bills} {heirs}"),
    ));
    check(
        p.answer(Continuity) != Yes,
        "Identify who could handle essential payments if you were unable to manage them.",
    );
    check(
        matches!(p.answer(Beneficiaries), No | Unsure),
        "Check that the beneficiaries listed on accounts and policies match your intentions.",
    );
    check(p.answer(Retirement)!=Yes,"Compare expected income with spending later in retirement, allowing for changes in prices.");
    check(
        !unanswered.is_empty(),
        "Review the open questions below and confirm the answers you can.",
    );
    if actions.is_empty() {
        actions.push("Compare the limits and exclusions of reported policies with the losses you could absorb.".into());
    }
    actions.truncate(4);
    let audience = if p.yes(Family) {
        "you and your family"
    } else {
        "you"
    };
    let reserve = if p.answer(Cash) == Unsure {
        "You were unsure how long your cash would last.".to_string()
    } else {
        format!(
            "You reported {} of essential expenses in accessible cash.",
            cash.to_lowercase()
        )
    };
    let summary = match missing.len() {
        0 if coverage
            .iter()
            .any(|c| c.tier == Essential && c.status == Confirm) =>
        {
            "Some essential coverage still needs confirmation.".to_string()
        }
        0 => "You reported all applicable essential policies in place.".to_string(),
        1 => format!(
            "You reported one missing essential policy — {}.",
            missing[0].to_lowercase()
        ),
        n => format!("You reported {n} gaps in essential coverage."),
    };
    let picture = format!("This review covers {audience}. {reserve} {summary}");
    Assessment {
        picture,
        coverage,
        findings,
        actions,
        unanswered,
        connections: connections(p),
    }
}
