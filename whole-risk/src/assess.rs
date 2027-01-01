use crate::profile::{employment_label, industry_label, portfolio_label};
use crate::types::{
    ActionItem, Assessment, AutoAnswer, ConcentrationLevel, CoverageItem, CoverageStatus, Finding,
    FindingTone, Housing, IndustryTilt, PortfolioShape, Profile, Ternary,
};

fn coverage_from_ternary(
    id: &str,
    label: &str,
    value: Option<Ternary>,
    missing_detail: &str,
    present_detail: &str,
) -> CoverageItem {
    match value {
        Some(Ternary::Yes) => CoverageItem {
            id: id.into(),
            label: label.into(),
            status: CoverageStatus::InPlace,
            detail: present_detail.into(),
        },
        Some(Ternary::No) => CoverageItem {
            id: id.into(),
            label: label.into(),
            status: CoverageStatus::Gap,
            detail: missing_detail.into(),
        },
        _ => CoverageItem {
            id: id.into(),
            label: label.into(),
            status: CoverageStatus::Confirm,
            detail: "You were not sure. Version 1 treats this as a fact to confirm.".into(),
        },
    }
}

pub fn assess(profile: &Profile) -> Assessment {
    let mut coverage = vec![
        coverage_from_ternary(
            "health",
            "Health",
            profile.health,
            "No health coverage was reported.",
            "Health coverage is in place.",
        ),
        coverage_from_ternary(
            "disability",
            "Disability",
            profile.disability,
            "No income-replacement coverage was reported.",
            "Disability coverage is in place.",
        ),
    ];

    if profile.drives == Some(false) {
        coverage.push(CoverageItem {
            id: "auto".into(),
            label: "Auto".into(),
            status: CoverageStatus::NotApplicable,
            detail: "You said you do not drive.".into(),
        });
    } else {
        let auto_ternary = match profile.auto {
            Some(AutoAnswer::Yes) | Some(AutoAnswer::NoCar) => Some(Ternary::Yes),
            Some(AutoAnswer::No) => Some(Ternary::No),
            Some(AutoAnswer::Unsure) | None => None,
        };
        coverage.push(coverage_from_ternary(
            "auto",
            "Auto",
            auto_ternary,
            "You drive, and no auto coverage was reported.",
            "Auto coverage is in place.",
        ));
    }

    if profile.housing == Some(Housing::Neither) {
        coverage.push(CoverageItem {
            id: "home".into(),
            label: "Home / renters".into(),
            status: CoverageStatus::NotApplicable,
            detail: "You said you neither rent nor own.".into(),
        });
    } else {
        let owns = profile.housing == Some(Housing::Own);
        coverage.push(coverage_from_ternary(
            "home",
            if owns { "Homeowners" } else { "Renters" },
            profile.home_covered,
            if owns {
                "You own a home, and no homeowners coverage was reported."
            } else {
                "You rent, and no renters coverage was reported."
            },
            if owns {
                "Homeowners coverage is in place."
            } else {
                "Renters coverage is in place."
            },
        ));
    }

    coverage.push(coverage_from_ternary(
        "umbrella",
        "Umbrella",
        profile.umbrella,
        "No umbrella liability policy was reported.",
        "Umbrella coverage is in place.",
    ));

    let mut findings = Vec::new();
    let mut actions = Vec::new();
    let mut unanswered = Vec::new();

    for item in &coverage {
        if item.status == CoverageStatus::Gap && item.id != "umbrella" {
            findings.push(Finding {
                id: format!("gap-{}", item.id),
                title: format!("{} coverage looks missing", item.label),
                body: item.detail.clone(),
                tone: FindingTone::Gap,
            });
        }
        if item.status == CoverageStatus::Confirm {
            findings.push(Finding {
                id: format!("confirm-{}", item.id),
                title: format!("{} coverage needs a check", item.label),
                body: item.detail.clone(),
                tone: FindingTone::Watch,
            });
            unanswered.push(item.label.clone());
        }
    }

    if profile.umbrella == Some(Ternary::No) {
        findings.push(Finding {
            id: "umbrella-gap".into(),
            title: "Umbrella liability is not in place".into(),
            body: "Version 1 treats umbrella coverage as a review item, especially if you have income, a car, or a home to protect. This is not a finding that you must buy a policy.".into(),
            tone: FindingTone::Watch,
        });
    }

    let industry = profile
        .industry
        .map(industry_label)
        .unwrap_or("your industry");
    let same_industry = profile.industry_tilt == Some(IndustryTilt::Same);
    let employer_heavy =
        profile.portfolio == Some(PortfolioShape::Employer) || profile.equity == Some(Ternary::Yes);
    let concentrated_stocks = profile.portfolio == Some(PortfolioShape::Concentrated);

    let mut concentration_level = ConcentrationLevel::Low;
    let mut concentration_label = "Career and portfolio look less overlapping".to_string();
    let mut concentration_detail =
        "From these coarse answers, the portfolio does not appear heavily tied to the career industry."
            .to_string();

    if profile.industry_tilt == Some(IndustryTilt::Unsure) || profile.portfolio.is_none() {
        concentration_level = ConcentrationLevel::Unclear;
        concentration_label = "Concentration is not yet clear".into();
        concentration_detail =
            "Version 1 needs a clearer read on whether investments lean toward the career industry."
                .into();
    } else if same_industry && employer_heavy {
        concentration_level = ConcentrationLevel::High;
        concentration_label = "Career, equity, and portfolio overlap".into();
        concentration_detail = format!(
            "Your career is in {industry}, your pay includes equity, and the portfolio leans toward the same industry. A job shock and a portfolio shock can arrive together."
        );
    } else if same_industry
        || (employer_heavy && profile.industry_tilt != Some(IndustryTilt::Different))
    {
        concentration_level = ConcentrationLevel::High;
        concentration_label = "Career and portfolio look concentrated together".into();
        concentration_detail = format!(
            "Your career is in {industry}, and the investments you described lean toward that same exposure."
        );
    } else if concentrated_stocks || employer_heavy {
        concentration_level = ConcentrationLevel::Moderate;
        concentration_label =
            "The portfolio is concentrated, even if the industry differs".into();
        concentration_detail =
            "A few stocks or employer equity can dominate results even when the career industry is different."
                .into();
    }

    if matches!(
        concentration_level,
        ConcentrationLevel::High | ConcentrationLevel::Moderate
    ) {
        findings.push(Finding {
            id: "concentration".into(),
            title: concentration_label.clone(),
            body: concentration_detail.clone(),
            tone: if concentration_level == ConcentrationLevel::High {
                FindingTone::Gap
            } else {
                FindingTone::Watch
            },
        });
    } else if concentration_level == ConcentrationLevel::Low {
        findings.push(Finding {
            id: "concentration-ok".into(),
            title: "No strong career-industry overlap showed up".into(),
            body: concentration_detail.clone(),
            tone: FindingTone::Ok,
        });
    }

    if matches!(profile.life, Some(Ternary::No) | Some(Ternary::Unsure)) {
        findings.push(Finding {
            id: "life-context".into(),
            title: "Life insurance is recorded as context".into(),
            body: "Version 1 covers one individual. Life insurance becomes a stronger finding later, when dependents or shared obligations are in scope.".into(),
            tone: FindingTone::Watch,
        });
    }

    let essential_gaps: Vec<_> = coverage
        .iter()
        .filter(|item| item.status == CoverageStatus::Gap && item.id != "umbrella")
        .collect();
    if !essential_gaps.is_empty() {
        let labels = essential_gaps
            .iter()
            .map(|item| item.label.to_lowercase())
            .collect::<Vec<_>>()
            .join(", ");
        actions.push(ActionItem {
            id: "confirm-coverage".into(),
            title: "Confirm the missing coverage".into(),
            body: format!(
                "Check whether {labels} coverage exists through work, a spouse's plan, or an individual policy. Version 1 cannot see those documents."
            ),
        });
    }

    if profile.disability != Some(Ternary::Yes) {
        actions.push(ActionItem {
            id: "disability-check".into(),
            title: "Find out what replaces your income".into(),
            body: "Ask what share of pay continues if you cannot work, for how long, and whether the definition is own-occupation or any-occupation. Employer sick leave is not the same as disability coverage.".into(),
        });
    }

    if profile.umbrella != Some(Ternary::Yes) {
        actions.push(ActionItem {
            id: "umbrella-price".into(),
            title: "Decide whether umbrella coverage is worth pricing".into(),
            body: "If you have income, a car, or a home, an umbrella policy is a common next conversation with an insurer. Version 1 is only flagging the absence.".into(),
        });
    }

    if matches!(
        concentration_level,
        ConcentrationLevel::High | ConcentrationLevel::Moderate
    ) {
        actions.push(ActionItem {
            id: "concentration-look".into(),
            title: "Look at how much of net worth sits with the career".into(),
            body: format!(
                "Add employer equity, vested and unvested, to the rest of the {industry} exposure. Version 1 is not recommending a sale. It is asking you to see the overlap."
            ),
        });
    }

    if actions.is_empty() {
        actions.push(ActionItem {
            id: "keep-current".into(),
            title: "Keep the current picture under review".into(),
            body: "The coarse answers did not show an essential coverage gap or a strong career-industry overlap. Later versions will look at amounts, holdings, and the rest of the balance sheet.".into(),
        });
    }

    let gap_count = findings
        .iter()
        .filter(|finding| finding.tone == FindingTone::Gap)
        .count();
    let headline = if gap_count > 0 {
        "A few financial risks stand out from these coarse answers.".into()
    } else {
        "The coarse picture is mostly intact, with a few items to confirm.".into()
    };

    let employment = profile
        .employment
        .map(employment_label)
        .unwrap_or("employed in an unspecified way");
    let portfolio = profile
        .portfolio
        .map(portfolio_label)
        .unwrap_or("an unspecified mix");

    let health = match profile.health {
        Some(Ternary::Yes) => "in place",
        Some(Ternary::No) => "missing",
        _ => "unclear",
    };
    let disability = match profile.disability {
        Some(Ternary::Yes) => "in place",
        Some(Ternary::No) => "missing",
        _ => "unclear",
    };

    let picture = format!(
        "You described yourself as {employment} in {industry}. Health coverage is {health}. Disability coverage is {disability}. The portfolio is {portfolio}. {concentration_detail}"
    );

    Assessment {
        headline,
        picture,
        coverage,
        concentration_label,
        concentration_detail,
        concentration_level,
        findings,
        actions: actions.into_iter().take(4).collect(),
        unanswered,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::onboarding::apply_choice;
    use crate::profile::empty_profile;
    use crate::types::StepId;

    fn sample_profile() -> Profile {
        let mut profile = empty_profile();
        for (step, choice) in [
            (StepId::Health, "yes"),
            (StepId::Disability, "no"),
            (StepId::Drives, "yes"),
            (StepId::Auto, "yes"),
            (StepId::Housing, "rent"),
            (StepId::HomeCovered, "yes"),
            (StepId::Umbrella, "no"),
            (StepId::Life, "no"),
            (StepId::Industry, "technology"),
            (StepId::Employment, "employee"),
            (StepId::Equity, "yes"),
            (StepId::Portfolio, "employer"),
            (StepId::IndustryTilt, "same"),
        ] {
            profile = apply_choice(&profile, step, choice);
        }
        profile
    }

    #[test]
    fn sample_persona_flags_disability_gap_and_high_concentration() {
        let assessment = assess(&sample_profile());
        assert!(assessment
            .coverage
            .iter()
            .any(|item| item.id == "disability" && item.status == CoverageStatus::Gap));
        assert_eq!(assessment.concentration_level, ConcentrationLevel::High);
        assert!(assessment
            .coverage
            .iter()
            .any(|item| item.label == "Renters" && item.detail == "Renters coverage is in place."));
        assert!(assessment.findings.iter().any(|finding| finding.id == "concentration"));
        assert!(assessment.actions.len() <= 4);
    }
}
