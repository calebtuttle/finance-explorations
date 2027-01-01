use crate::profile::empty_profile;
use crate::types::{
    AutoAnswer, ChatChoice, ChatMessage, ChatStep, Employment, Housing, Industry, IndustryTilt,
    MessageRole, PortfolioShape, Profile, StepId, Ternary,
};

pub const INTRO_PROMPT: &str = "I will ask a short set of high-level questions about insurance, work, and investments. Version 1 stays coarse on purpose. Answer for yourself, not a household. Suggested replies include a sample path for a software employee with RSUs.";

pub const DONE_PROMPT: &str = "That is enough for a first report. I stayed at a high level: essential coverage, your work, and whether the portfolio leans toward the same industry as your career.";

fn choice(id: &'static str, label: &'static str, sample: bool) -> ChatChoice {
    ChatChoice { id, label, sample }
}

pub fn steps_for(profile: &Profile) -> Vec<ChatStep> {
    let mut steps = vec![
        ChatStep {
            id: StepId::Health,
            prompt: "Do you currently have health insurance?".into(),
            helper: Some(
                "Employer plans count. Version 1 only needs to know whether coverage is in place."
                    .into(),
            ),
            choices: vec![
                choice("yes", "Yes, through my employer", true),
                choice("yes-other", "Yes, through another plan", false),
                choice("no", "No", false),
                choice("unsure", "Not sure", false),
            ],
        },
        ChatStep {
            id: StepId::Disability,
            prompt: "Do you have disability insurance that would replace income if you could not work?"
                .into(),
            helper: Some(
                "This can be an employer plan or an individual policy. Short-term sick leave alone is not the same thing."
                    .into(),
            ),
            choices: vec![
                choice("yes", "Yes", false),
                choice("no", "No", true),
                choice("unsure", "Not sure", false),
            ],
        },
        ChatStep {
            id: StepId::Drives,
            prompt: "Do you drive a car?".into(),
            helper: None,
            choices: vec![choice("yes", "Yes", true), choice("no", "No", false)],
        },
    ];

    if profile.drives == Some(true) {
        steps.push(ChatStep {
            id: StepId::Auto,
            prompt: "Do you have auto insurance?".into(),
            helper: None,
            choices: vec![
                choice("yes", "Yes", true),
                choice("no", "No", false),
                choice("unsure", "Not sure", false),
            ],
        });
    }

    steps.push(ChatStep {
        id: StepId::Housing,
        prompt: "Do you rent or own your home?".into(),
        helper: None,
        choices: vec![
            choice("rent", "I rent", true),
            choice("own", "I own", false),
            choice("neither", "Neither", false),
        ],
    });

    if matches!(profile.housing, Some(Housing::Rent) | Some(Housing::Own)) {
        steps.push(ChatStep {
            id: StepId::HomeCovered,
            prompt: if profile.housing == Some(Housing::Rent) {
                "Do you have renters insurance?".into()
            } else {
                "Do you have homeowners insurance?".into()
            },
            helper: None,
            choices: vec![
                choice("yes", "Yes", true),
                choice("no", "No", false),
                choice("unsure", "Not sure", false),
            ],
        });
    }

    steps.extend([
        ChatStep {
            id: StepId::Umbrella,
            prompt: "Do you have an umbrella liability policy?".into(),
            helper: Some("This is extra liability coverage above auto or home policies.".into()),
            choices: vec![
                choice("yes", "Yes", false),
                choice("no", "No", true),
                choice("unsure", "Not sure", false),
            ],
        },
        ChatStep {
            id: StepId::Life,
            prompt: "Do you have life insurance?".into(),
            helper: Some(
                "Version 1 records this as context. It becomes a stronger finding later, when dependents are in scope."
                    .into(),
            ),
            choices: vec![
                choice("yes", "Yes", false),
                choice("no", "No", true),
                choice("unsure", "Not sure", false),
            ],
        },
        ChatStep {
            id: StepId::Industry,
            prompt: "Which industry is your career concentrated in?".into(),
            helper: None,
            choices: vec![
                choice("technology", "Technology / software", true),
                choice("finance", "Finance", false),
                choice("healthcare", "Healthcare", false),
                choice("energy", "Energy", false),
                choice("other", "Another industry", false),
            ],
        },
        ChatStep {
            id: StepId::Employment,
            prompt: "How are you employed right now?".into(),
            helper: None,
            choices: vec![
                choice("employee", "W-2 employee", true),
                choice("contractor", "Independent contractor", false),
                choice("founder", "Founder", false),
                choice("between", "Between roles", false),
            ],
        },
        ChatStep {
            id: StepId::Equity,
            prompt: "Does your pay include equity, such as RSUs or employer stock?".into(),
            helper: None,
            choices: vec![
                choice("yes", "Yes, including RSUs", true),
                choice("no", "No", false),
                choice("unsure", "Not sure", false),
            ],
        },
        ChatStep {
            id: StepId::Portfolio,
            prompt: "Which description is closest to your investment portfolio?".into(),
            helper: None,
            choices: vec![
                choice("index", "Mostly broad index funds", false),
                choice("mixed", "A mix of funds and individual stocks", false),
                choice("concentrated", "Concentrated in a few stocks", false),
                choice("employer", "Heavy in employer stock or equity", true),
            ],
        },
        ChatStep {
            id: StepId::IndustryTilt,
            prompt: "Does the portfolio lean toward the same industry as your career?".into(),
            helper: None,
            choices: vec![
                choice("same", "Yes, same industry", true),
                choice("different", "No, a different mix", false),
                choice("unsure", "Not sure", false),
            ],
        },
    ]);

    steps
}

fn parse_ternary(choice_id: &str) -> Option<Ternary> {
    match choice_id {
        "yes" | "yes-other" => Some(Ternary::Yes),
        "no" => Some(Ternary::No),
        "unsure" => Some(Ternary::Unsure),
        _ => None,
    }
}

pub fn apply_choice(profile: &Profile, step_id: StepId, choice_id: &str) -> Profile {
    let mut next = profile.clone();
    match step_id {
        StepId::Health => next.health = parse_ternary(choice_id),
        StepId::Disability => next.disability = parse_ternary(choice_id),
        StepId::Drives => {
            next.drives = match choice_id {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            };
            if choice_id == "no" {
                next.auto = Some(AutoAnswer::NoCar);
            }
        }
        StepId::Auto => {
            next.auto = match choice_id {
                "yes" => Some(AutoAnswer::Yes),
                "no" => Some(AutoAnswer::No),
                "unsure" => Some(AutoAnswer::Unsure),
                _ => None,
            }
        }
        StepId::Housing => {
            next.housing = match choice_id {
                "rent" => Some(Housing::Rent),
                "own" => Some(Housing::Own),
                "neither" => Some(Housing::Neither),
                _ => None,
            };
            if choice_id == "neither" {
                next.home_covered = None;
            }
        }
        StepId::HomeCovered => next.home_covered = parse_ternary(choice_id),
        StepId::Umbrella => next.umbrella = parse_ternary(choice_id),
        StepId::Life => next.life = parse_ternary(choice_id),
        StepId::Industry => {
            next.industry = match choice_id {
                "technology" => Some(Industry::Technology),
                "finance" => Some(Industry::Finance),
                "healthcare" => Some(Industry::Healthcare),
                "energy" => Some(Industry::Energy),
                "other" => Some(Industry::Other),
                _ => None,
            }
        }
        StepId::Employment => {
            next.employment = match choice_id {
                "employee" => Some(Employment::Employee),
                "contractor" => Some(Employment::Contractor),
                "founder" => Some(Employment::Founder),
                "between" => Some(Employment::Between),
                _ => None,
            }
        }
        StepId::Equity => next.equity = parse_ternary(choice_id),
        StepId::Portfolio => {
            next.portfolio = match choice_id {
                "index" => Some(PortfolioShape::Index),
                "mixed" => Some(PortfolioShape::Mixed),
                "concentrated" => Some(PortfolioShape::Concentrated),
                "employer" => Some(PortfolioShape::Employer),
                _ => None,
            }
        }
        StepId::IndustryTilt => {
            next.industry_tilt = match choice_id {
                "same" => Some(IndustryTilt::Same),
                "different" => Some(IndustryTilt::Different),
                "unsure" => Some(IndustryTilt::Unsure),
                _ => None,
            }
        }
        StepId::Intro => {}
    }
    next
}

pub fn match_free_text<'a>(step: &'a ChatStep, text: &str) -> Option<&'a ChatChoice> {
    let normalized = text.trim().to_lowercase();
    if normalized.is_empty() {
        return None;
    }

    if let Some(exact) = step
        .choices
        .iter()
        .find(|choice| choice.label.to_lowercase() == normalized)
    {
        return Some(exact);
    }

    if ["yes", "y", "yeah"].contains(&normalized.as_str()) {
        return step.choices.iter().find(|choice| choice.id.starts_with("yes"));
    }
    if ["no", "n", "nope"].contains(&normalized.as_str()) {
        return step.choices.iter().find(|choice| choice.id == "no");
    }
    if ["not sure", "unsure", "idk", "i don't know"].contains(&normalized.as_str()) {
        return step.choices.iter().find(|choice| choice.id == "unsure");
    }

    step.choices
        .iter()
        .find(|choice| choice.label.to_lowercase().contains(&normalized))
}

pub fn start_chat_messages() -> Vec<ChatMessage> {
    let first = steps_for(&empty_profile())
        .into_iter()
        .next()
        .expect("onboarding has a first question");
    vec![
        ChatMessage {
            id: "intro".into(),
            role: MessageRole::Assistant,
            text: INTRO_PROMPT.into(),
        },
        ChatMessage {
            id: "q-0".into(),
            role: MessageRole::Assistant,
            text: first.prompt,
        },
    ]
}

pub fn step_prompt(step: &ChatStep) -> String {
    match &step.helper {
        Some(helper) => format!("{} {}", step.prompt, helper),
        None => step.prompt.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_path_includes_auto_and_renters() {
        let mut profile = empty_profile();
        profile.drives = Some(true);
        profile.housing = Some(Housing::Rent);
        let ids: Vec<_> = steps_for(&profile).into_iter().map(|step| step.id).collect();
        assert!(ids.contains(&StepId::Auto));
        assert!(ids.contains(&StepId::HomeCovered));
    }

    #[test]
    fn free_text_yes_matches_first_yes_choice() {
        let steps = steps_for(&empty_profile());
        let matched = match_free_text(&steps[0], "yes").unwrap();
        assert_eq!(matched.id, "yes");
    }
}
