use crate::types::{Employment, Industry, PortfolioShape, Profile};

pub fn empty_profile() -> Profile {
    Profile::default()
}

pub fn industry_label(industry: Industry) -> &'static str {
    match industry {
        Industry::Technology => "technology",
        Industry::Finance => "finance",
        Industry::Healthcare => "healthcare",
        Industry::Energy => "energy",
        Industry::Other => "another industry",
    }
}

pub fn employment_label(employment: Employment) -> &'static str {
    match employment {
        Employment::Employee => "a W-2 employee",
        Employment::Contractor => "an independent contractor",
        Employment::Founder => "a founder",
        Employment::Between => "between roles",
    }
}

pub fn portfolio_label(portfolio: PortfolioShape) -> &'static str {
    match portfolio {
        PortfolioShape::Index => "mostly broad index funds",
        PortfolioShape::Mixed => "a mix of funds and individual stocks",
        PortfolioShape::Concentrated => "concentrated in a few stocks",
        PortfolioShape::Employer => "heavy in employer stock or equity compensation",
    }
}
