use whole_risk::assess::assess;
use whole_risk::onboarding::{example, steps_for};
use whole_risk::types::{
    Answer::{self, *},
    CoverageStatus::*,
    Profile,
    StepId::{self, *},
    Tier::*,
};

fn review(overrides: &[(StepId, Answer)]) -> Profile {
    let mut profile = Profile::default();
    loop {
        let steps = steps_for(&profile);
        let Some(q) = steps.get(profile.0.len()) else {
            break;
        };
        let answer = overrides
            .iter()
            .find(|(id, _)| *id == q.id)
            .map(|(_, a)| *a)
            .unwrap_or(q.sample);
        assert!(q.label(answer).is_some());
        profile.respond(q.id, answer);
        assert!(profile.valid());
    }
    assert!(profile.complete());
    profile
}

#[test]
fn example_is_an_eight_area_report_with_bounded_actions() {
    let p = example();
    assert_eq!(p, review(&[]));
    let a = assess(&p);
    assert_eq!(a.findings.len(), 8);
    assert_eq!(a.missing(), 2);
    assert_eq!(a.unanswered.len(), 3);
    assert!((1..=4).contains(&a.actions.len()));
    assert!(a.connections.iter().any(|s| s.contains("debt payments")));
    assert!(a.connections.iter().any(|s| s.contains("downturn")));
    assert!(a
        .coverage
        .iter()
        .any(|c| c.label == "Renters" && c.status == InPlace));
    assert_eq!(a, assess(&p));
}

#[test]
fn family_is_independent_of_reliance_on_income_or_care() {
    for family in [Yes, No] {
        for (support, tier, status) in [
            (Yes, Essential, Missing),
            (No, Additional, NotHeld),
            (Unsure, Essential, Confirm),
        ] {
            let p = review(&[
                (Family, family),
                (Dependents, support),
                (Earnings, No),
                (Life, No),
            ]);
            assert_eq!(p.0.contains_key(&FamilyHealth), family == Yes);
            assert!(!p.0.contains_key(&Disability));
            let a = assess(&p);
            assert_eq!(a.missing(), usize::from(support == Yes));
            assert!(a
                .coverage
                .iter()
                .any(|c| c.label == "Life" && c.status == status && c.tier == tier));
            assert_eq!(
                a.connections.iter().any(|s| s.contains("support or care")),
                support == Yes
            );
        }
    }
}

#[test]
fn additional_and_unknown_coverage_do_not_count_as_gaps() {
    let p = review(&[
        (Life, Unsure),
        (Disability, Yes),
        (Umbrella, No),
        (FamilyHealth, Unsure),
    ]);
    let a = assess(&p);
    assert_eq!(a.missing(), 0);
    assert!(a
        .coverage
        .iter()
        .any(|c| c.label == "Umbrella liability" && c.status == NotHeld));
    assert!(a.coverage.iter().any(|c| c.status == NotAssessed));
    assert!(a
        .coverage
        .iter()
        .any(|c| c.label == "Life" && c.status == Confirm));
    assert!(a.picture.contains("confirmation"));
}

#[test]
fn inactive_exposures_skip_questions() {
    let p = review(&[
        (Housing, Neither),
        (Drives, No),
        (Employment, Retired),
        (Portfolio, NoneHeld),
        (Debt, NoDebt),
    ]);
    for id in [
        HomeCovered,
        HousingPressure,
        HomeEquity,
        Hazard,
        Flood,
        Quake,
        Auto,
        Industry,
        Equity,
        IndustryTilt,
        Locked,
        Variable,
    ] {
        assert!(!p.0.contains_key(&id));
    }
    assert!(assess(&p)
        .coverage
        .iter()
        .any(|c| c.label == "Auto" && c.status == NotApplicable));
}

#[test]
fn equity_pay_does_not_imply_exposure_to_employer_stock() {
    let a = assess(&review(&[
        (Equity, Yes),
        (Portfolio, Index),
        (IndustryTilt, No),
    ]));
    assert!(a.findings[2].title.contains("broad funds"));
    assert!(!a.connections.iter().any(|s| s.contains("downturn")));
}

#[test]
fn edits_remove_only_obsolete_replies_and_block_incomplete_reports() {
    let mut p = example();
    p.respond(Housing, Own);
    assert!(!p.complete());
    assert!(!p.0.contains_key(&HomeCovered));
    assert_eq!(p.answer(Portfolio), Employer);
    p.respond(HomeCovered, No);
    p.respond(HomeEquity, Yes);
    p.respond(Hazard, Yes);
    assert!(p.complete());
    assert!(assess(&p)
        .coverage
        .iter()
        .any(|c| c.label == "Homeowners" && c.status == Missing));
    assert!(assess(&p)
        .connections
        .iter()
        .any(|n| n.contains("net worth")));
    p.respond(Drives, No);
    assert!(!p.0.contains_key(&Auto));
    p.respond(Family, No);
    for id in [FamilyHealth, Sources, Cash, Continuity] {
        assert!(!p.0.contains_key(&id));
    }
    assert!(!p.complete());
    assert_eq!(p.answer(Employment), Employee);
}

#[test]
fn invalid_or_inapplicable_answers_fail_validation() {
    let mut p = example();
    p.0.insert(Drives, No);
    assert!(!p.valid());
    p.0.remove(&Auto);
    assert!(p.valid());
    p.0.insert(Debt, Employee);
    assert!(!p.valid());
}

#[test]
fn short_text_matches_unambiguous_replies_only() {
    let steps = steps_for(&example());
    assert_eq!(steps[0].parse(" yes "), Some(Yes));
    assert_eq!(steps[0].parse("idk"), None);
    let cash = steps.iter().find(|q| q.id == Cash).unwrap();
    assert_eq!(cash.parse("months"), None);
    assert_eq!(cash.parse("not sure"), Some(Unsure));
    assert_eq!(cash.parse(""), None);
}

#[cfg(feature = "ssr")]
#[test]
fn complete_session_round_trips_in_one_cookie() {
    use whole_risk::session::{decode_session, encode_session, session_cookie_header};
    use whole_risk::types::SessionData;
    let data = SessionData {
        signed_in: true,
        profile: review(&[(Housing, Own), (Debt, Strained)]),
        display_name: Some("Example user".into()),
        email: Some("example@example.com".into()),
        ..Default::default()
    };
    assert!(session_cookie_header(&data).as_bytes().len() < 4096);
    assert_eq!(decode_session(&encode_session(&data)), Some(data));
}
