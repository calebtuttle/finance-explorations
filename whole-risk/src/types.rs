use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum StepId {
    Family,
    Dependents,
    Earnings,
    Sources,
    Employment,
    Stable,
    Industry,
    Equity,
    Health,
    FamilyHealth,
    Disability,
    Life,
    Drives,
    Auto,
    Housing,
    HomeCovered,
    Umbrella,
    ShortTerm,
    LongCare,
    Flood,
    Quake,
    Portfolio,
    IndustryTilt,
    Locked,
    Cash,
    Debt,
    Variable,
    HousingPressure,
    HomeEquity,
    Hazard,
    Retirement,
    Continuity,
    Beneficiaries,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    Yes,
    No,
    Unsure,
    Rent,
    Own,
    Neither,
    Employee,
    Contractor,
    Founder,
    Between,
    Retired,
    Technology,
    Finance,
    Healthcare,
    Energy,
    Other,
    Index,
    Mixed,
    Concentrated,
    Employer,
    NoneHeld,
    UnderOne,
    OneToThree,
    ThreeToSix,
    SixPlus,
    Manageable,
    Strained,
    NoDebt,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile(pub BTreeMap<StepId, Answer>);

#[derive(Clone, Debug)]
pub struct ChatStep {
    pub id: StepId,
    pub section: &'static str,
    pub prompt: &'static str,
    pub choices: &'static [(Answer, &'static str)],
    pub sample: Answer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Essential,
    Additional,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverageStatus {
    InPlace,
    Missing,
    NotHeld,
    Confirm,
    NotApplicable,
    NotAssessed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageItem {
    pub label: &'static str,
    pub detail: &'static str,
    pub tier: Tier,
    pub status: CoverageStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub area: &'static str,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub picture: String,
    pub coverage: Vec<CoverageItem>,
    pub findings: Vec<Finding>,
    pub actions: Vec<String>,
    pub unanswered: Vec<&'static str>,
    pub connections: Vec<&'static str>,
}

impl Assessment {
    pub fn missing(&self) -> usize {
        self.coverage
            .iter()
            .filter(|c| c.status == CoverageStatus::Missing)
            .count()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionData {
    pub signed_in: bool,
    pub plan_usage: Option<bool>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub subject: Option<String>,
    pub mocked_auth: bool,
    // V1 stored question text and different answer types. Never reinterpret those replies.
    #[serde(default, rename = "review_v2")]
    pub profile: Profile,
}
