use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Screen {
    Landing,
    Signin,
    Consent,
    Chat,
    Report,
    Dashboard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ternary {
    Yes,
    No,
    Unsure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AutoAnswer {
    Yes,
    No,
    NoCar,
    Unsure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Housing {
    Rent,
    Own,
    Neither,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Employment {
    Employee,
    Contractor,
    Founder,
    Between,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PortfolioShape {
    Index,
    Mixed,
    Concentrated,
    Employer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IndustryTilt {
    Same,
    Different,
    Unsure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Industry {
    Technology,
    Finance,
    Healthcare,
    Energy,
    Other,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub health: Option<Ternary>,
    pub disability: Option<Ternary>,
    pub drives: Option<bool>,
    pub auto: Option<AutoAnswer>,
    pub housing: Option<Housing>,
    pub home_covered: Option<Ternary>,
    pub umbrella: Option<Ternary>,
    pub life: Option<Ternary>,
    pub industry: Option<Industry>,
    pub employment: Option<Employment>,
    pub equity: Option<Ternary>,
    pub portfolio: Option<PortfolioShape>,
    pub industry_tilt: Option<IndustryTilt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatChoice {
    pub id: &'static str,
    pub label: &'static str,
    pub sample: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepId {
    Intro,
    Health,
    Disability,
    Drives,
    Auto,
    Housing,
    HomeCovered,
    Umbrella,
    Life,
    Industry,
    Employment,
    Equity,
    Portfolio,
    IndustryTilt,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatStep {
    pub id: StepId,
    pub prompt: String,
    pub helper: Option<String>,
    pub choices: Vec<ChatChoice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverageStatus {
    InPlace,
    Gap,
    Confirm,
    NotApplicable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageItem {
    pub id: String,
    pub label: String,
    pub status: CoverageStatus,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FindingTone {
    Gap,
    Watch,
    Ok,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub title: String,
    pub body: String,
    pub tone: FindingTone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionItem {
    pub id: String,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConcentrationLevel {
    High,
    Moderate,
    Low,
    Unclear,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assessment {
    pub headline: String,
    pub picture: String,
    pub coverage: Vec<CoverageItem>,
    pub concentration_label: String,
    pub concentration_detail: String,
    pub concentration_level: ConcentrationLevel,
    pub findings: Vec<Finding>,
    pub actions: Vec<ActionItem>,
    pub unanswered: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub role: MessageRole,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MessageRole {
    Assistant,
    User,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionData {
    pub signed_in: bool,
    pub plan_usage: Option<bool>,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub subject: Option<String>,
    pub mocked_auth: bool,
    pub profile: Profile,
    pub messages: Vec<ChatMessage>,
    pub step_index: usize,
    pub chat_started: bool,
}
