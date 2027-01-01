use crate::types::{Answer, ChatStep, Profile, StepId};
use Answer::*;
use StepId::*;

const STANDARD: &[(Answer, &str)] = &[(Yes, "Yes"), (No, "No"), (Unsure, "Not sure")];
const BINARY: &[(Answer, &str)] = &[(Yes, "Yes"), (No, "No")];

impl ChatStep {
    pub fn label(&self, value: Answer) -> Option<&'static str> {
        self.choices
            .iter()
            .find(|(id, _)| *id == value)
            .map(|(_, label)| *label)
    }

    pub fn parse(&self, text: &str) -> Option<Answer> {
        let text = text.trim().to_lowercase();
        let query = match text.as_str() {
            "" => return None,
            "y" | "yeah" => "yes",
            "n" | "nope" => "no",
            "unsure" | "idk" | "i don't know" => "not sure",
            other => other,
        };
        if let Some((id, _)) = self
            .choices
            .iter()
            .find(|(_, label)| label.eq_ignore_ascii_case(query))
        {
            return Some(*id);
        }
        if query.len() < 3 {
            return None;
        }
        let mut matches = self
            .choices
            .iter()
            .filter(|(_, label)| label.to_lowercase().contains(query));
        let first = matches.next()?.0;
        matches.next().is_none().then_some(first)
    }
}

pub fn steps_for(p: &Profile) -> Vec<ChatStep> {
    let mut steps = Vec::new();
    let mut ask = |section, id, prompt, choices: &'static [(Answer, &'static str)], sample| {
        steps.push(ChatStep {
            section,
            id,
            prompt,
            choices,
            sample,
        });
    };
    let family = p.yes(Family);
    let household = "People and income";
    ask(
        household,
        Family,
        "Should this review include your family’s financial wellbeing?",
        BINARY,
        Yes,
    );
    ask(household, Dependents, "Does anyone rely on your income, financial support or unpaid care, even outside your household?", STANDARD, Yes);
    ask(
        household,
        Earnings,
        "Do you rely on your own earnings to cover essential expenses?",
        STANDARD,
        Yes,
    );
    ask(
        household,
        Sources,
        if family {
            "Does your family rely on a single source of income?"
        } else {
            "Do you rely on a single source of income?"
        },
        STANDARD,
        Yes,
    );
    ask(
        household,
        Employment,
        "Which best describes your current work?",
        &[
            (Employee, "Employee"),
            (Contractor, "Independent contractor"),
            (Founder, "Business owner"),
            (Between, "Between roles"),
            (Retired, "Retired or outside the workforce"),
        ],
        Employee,
    );
    ask(
        household,
        Stable,
        "Is the income you count on fairly steady from month to month?",
        STANDARD,
        Yes,
    );
    let working = matches!(p.answer(Employment), Employee | Contractor | Founder);
    if working {
        ask(
            household,
            Industry,
            "Which industry do you work in?",
            &[
                (Technology, "Technology"),
                (Finance, "Finance"),
                (Healthcare, "Healthcare"),
                (Energy, "Energy"),
                (Other, "Another industry"),
            ],
            Technology,
        );
        ask(
            household,
            Equity,
            "Does your pay include company equity, such as stock or RSUs?",
            STANDARD,
            Yes,
        );
    }

    let core = "Essential protection";
    ask(core, Health, "Do you have health insurance?", STANDARD, Yes);
    if family {
        ask(
            core,
            FamilyHealth,
            "Does everyone else in your family have health coverage?",
            STANDARD,
            Unsure,
        );
    }
    if p.answer(Earnings) != No {
        ask(
            core,
            Disability,
            "Do you have long-term disability insurance to replace earnings if you cannot work?",
            STANDARD,
            No,
        );
    }
    ask(
        "Life insurance",
        Life,
        "Do you have life insurance, through work or elsewhere?",
        STANDARD,
        No,
    );
    ask(core, Drives, "Do you drive?", BINARY, Yes);
    if p.yes(Drives) {
        ask(core, Auto, "Do you have auto insurance?", STANDARD, Yes);
    }
    ask(
        core,
        Housing,
        "Do you rent or own your home?",
        &[(Rent, "I rent"), (Own, "I own"), (Neither, "Neither")],
        Rent,
    );
    let housed = matches!(p.answer(Housing), Own | Rent);
    if housed {
        ask(
            core,
            HomeCovered,
            if p.answer(Housing) == Own {
                "Do you have homeowners insurance?"
            } else {
                "Do you have renters insurance?"
            },
            STANDARD,
            Yes,
        );
    }
    let extra = "Additional protection";
    ask(
        extra,
        Umbrella,
        "Do you have umbrella insurance for liability beyond your underlying policies?",
        STANDARD,
        No,
    );
    if p.answer(Earnings) != No {
        ask(
            extra,
            ShortTerm,
            "Do you have short-term disability insurance?",
            STANDARD,
            Yes,
        );
    }
    ask(
        extra,
        LongCare,
        "Do you have long-term care insurance?",
        STANDARD,
        No,
    );
    if housed {
        ask(
            extra,
            Flood,
            "Do you have flood coverage for your home or belongings?",
            STANDARD,
            No,
        );
        ask(
            extra,
            Quake,
            "Do you have earthquake coverage for your home or belongings?",
            STANDARD,
            No,
        );
    }

    let assets = "Investments and cash";
    ask(
        assets,
        Portfolio,
        "Which description best fits your investments?",
        &[
            (Index, "Mostly broad funds"),
            (Mixed, "A mix of funds and individual stocks"),
            (Concentrated, "Mostly a few stocks"),
            (Employer, "Mostly employer stock"),
            (NoneHeld, "No investments"),
            (Unsure, "Not sure"),
        ],
        Employer,
    );
    if p.answer(Portfolio) != NoneHeld {
        if working {
            ask(
                assets,
                IndustryTilt,
                "Are your investments concentrated in the industry you work in?",
                STANDARD,
                Yes,
            );
        }
        ask(assets, Locked, "Would restrictions or lockups prevent you from selling a large part of your investments?", STANDARD, No);
    }
    ask(
        assets,
        Cash,
        if family {
            "How long would accessible cash cover your family’s essential expenses?"
        } else {
            "How long would accessible cash cover your essential expenses?"
        },
        &[
            (UnderOne, "Less than 1 month"),
            (OneToThree, "1 to under 3 months"),
            (ThreeToSix, "3 to under 6 months"),
            (SixPlus, "6 months or more"),
            (Unsure, "Not sure"),
        ],
        UnderOne,
    );

    let costs = "Debt and housing";
    ask(
        costs,
        Debt,
        "How do required debt payments, including any mortgage, fit into your budget?",
        &[
            (NoDebt, "No debt payments"),
            (Manageable, "Manageable"),
            (Strained, "A strain"),
            (Unsure, "Not sure"),
        ],
        Manageable,
    );
    if p.answer(Debt) != NoDebt {
        ask(
            costs,
            Variable,
            "Can the interest rate on any of those debts change?",
            STANDARD,
            Yes,
        );
    }
    if housed {
        ask(
            costs,
            HousingPressure,
            "Are housing costs difficult to meet alongside other essentials?",
            STANDARD,
            No,
        );
        if p.answer(Housing) == Own {
            ask(
                costs,
                HomeEquity,
                "Is most of your net worth tied up in your home?",
                STANDARD,
                Yes,
            );
        }
        ask(
            costs,
            Hazard,
            "Are floods, earthquakes or other natural hazards a concern where you live?",
            STANDARD,
            Unsure,
        );
    }
    let later = "Retirement and estate";
    ask(later, Retirement, "Have you compared expected retirement income with expenses over a long retirement, including rising prices?", STANDARD, No);
    ask(
        later,
        Continuity,
        if family {
            "Could someone in your family manage essential bills if you were unable to?"
        } else {
            "Could someone you trust manage essential bills if you were unable to?"
        },
        STANDARD,
        Unsure,
    );
    ask(
        later,
        Beneficiaries,
        "Have you reviewed who would receive your accounts and policy benefits?",
        &[
            (Yes, "Yes"),
            (No, "No"),
            (Neither, "No such accounts or policies"),
            (Unsure, "Not sure"),
        ],
        No,
    );
    steps
}

pub fn example() -> Profile {
    let mut profile = Profile::default();
    while let Some(step) = steps_for(&profile).get(profile.0.len()) {
        profile.0.insert(step.id, step.sample);
    }
    profile
}
