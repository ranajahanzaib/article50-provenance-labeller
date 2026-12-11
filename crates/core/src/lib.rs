use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const POLICY_VERSION: &str = "eu-ai-act-article-50-2026-07-27";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Classification {
    HumanCreated,
    AiAssisted,
    AiGenerated,
    AiManipulated,
    Mixed,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OperatorRole {
    Provider,
    Deployer,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Declaration {
    pub classification: Classification,
    pub role: OperatorRole,
    pub realistic_deepfake: bool,
    pub artistic_context: bool,
    pub required_label_prepared: bool,
    pub machine_marking_available: bool,
    pub generator_market_entry: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assessment {
    pub verdict: String,
    pub policy_version: String,
    pub evaluated_at: DateTime<Utc>,
    pub triggered_rules: Vec<String>,
    pub missing_information: Vec<String>,
    pub required_actions: Vec<String>,
    pub warnings: Vec<String>,
    pub reasoning: String,
}

pub fn assess(d: &Declaration, evaluation_date: chrono::NaiveDate) -> Assessment {
    let synthetic = matches!(
        d.classification,
        Classification::AiGenerated | Classification::AiManipulated | Classification::Mixed
    );
    let mut rules = Vec::new();
    let mut missing = Vec::new();
    let mut actions = Vec::new();
    let mut warnings = vec![
        "This is a publishing-readiness aid, not legal advice or a compliance certification."
            .into(),
    ];

    let provider = matches!(d.role, OperatorRole::Provider | OperatorRole::Both);
    let deployer = matches!(d.role, OperatorRole::Deployer | OperatorRole::Both);
    let provider_effective =
        evaluation_date >= chrono::NaiveDate::from_ymd_opt(2026, 8, 2).unwrap();
    let market_entry = d
        .generator_market_entry
        .as_deref()
        .and_then(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok());
    let cutoff = chrono::NaiveDate::from_ymd_opt(2026, 8, 2).unwrap();
    let legacy_provider = market_entry.is_some_and(|date| date < cutoff);

    if d.classification == Classification::Unknown {
        missing.push("AI use classification is unknown".into());
    }
    if provider && synthetic && provider_effective && d.generator_market_entry.is_none() {
        missing.push(
            "Generator market-entry date is needed to apply the Article 111(4) provider transition"
                .into(),
        );
    }
    if provider
        && synthetic
        && provider_effective
        && d.generator_market_entry.is_some()
        && market_entry.is_none()
    {
        missing.push("Generator market-entry date must use YYYY-MM-DD".into());
    }
    if provider && synthetic && provider_effective && market_entry.is_some() && !legacy_provider {
        rules.push("EU-AI-ACT-50-2".into());
        if !d.machine_marking_available {
            missing.push("Provider machine-readable marking capability is unresolved".into());
        } else {
            actions.push("Apply and verify a supported machine-readable marking mechanism".into());
        }
    }
    if provider
        && synthetic
        && provider_effective
        && legacy_provider
        && evaluation_date >= chrono::NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()
    {
        rules.push("EU-AI-ACT-50-2".into());
        if !d.machine_marking_available {
            missing.push("Provider machine-readable marking capability is unresolved".into());
        } else {
            actions.push("Apply and verify a supported machine-readable marking mechanism".into());
        }
    }
    if deployer && synthetic && d.realistic_deepfake {
        rules.push("EU-AI-ACT-50-4".into());
        if !d.required_label_prepared {
            missing.push("Required deepfake disclosure has not been prepared".into());
        } else {
            actions.push("Publish with the prepared clear disclosure".into());
        }
        if d.artistic_context {
            warnings.push("Artistic or fictional context may affect how disclosure is provided; it does not automatically remove every obligation.".into());
        }
    }
    let verdict = if !missing.is_empty() {
        "HOLD_MISSING_DISCLOSURE"
    } else if !actions.is_empty() {
        "PUBLISH_WITH_LABEL"
    } else {
        "PUBLISH"
    };
    Assessment {
        verdict: verdict.into(), policy_version: POLICY_VERSION.into(), evaluated_at: Utc::now(),
        triggered_rules: rules, missing_information: missing, required_actions: actions,
        warnings,
        reasoning: "The recommendation follows the selected role, declared content context, and policy effective dates. User declarations are not independently verified.".into(),
    }
}

pub fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn declaration(role: OperatorRole, classification: Classification) -> Declaration {
        Declaration {
            classification,
            role,
            realistic_deepfake: true,
            artistic_context: false,
            required_label_prepared: false,
            machine_marking_available: false,
            generator_market_entry: None,
        }
    }
    #[test]
    fn non_substantial_ai_assistance_does_not_trigger_deepfake_rule() {
        let mut d = declaration(OperatorRole::Deployer, Classification::AiAssisted);
        d.realistic_deepfake = false;
        assert_eq!(
            assess(&d, chrono::NaiveDate::from_ymd_opt(2026, 8, 2).unwrap()).verdict,
            "PUBLISH"
        );
    }
    #[test]
    fn deepfake_without_label_is_held() {
        assert_eq!(
            assess(
                &declaration(OperatorRole::Deployer, Classification::AiManipulated),
                chrono::NaiveDate::from_ymd_opt(2026, 8, 2).unwrap()
            )
            .verdict,
            "HOLD_MISSING_DISCLOSURE"
        );
    }
    #[test]
    fn legacy_provider_cutoff_applies_only_after_december_second() {
        let mut d = declaration(OperatorRole::Provider, Classification::AiGenerated);
        d.generator_market_entry = Some("2026-01-01".into());
        let aug = assess(&d, chrono::NaiveDate::from_ymd_opt(2026, 8, 2).unwrap());
        let dec = assess(&d, chrono::NaiveDate::from_ymd_opt(2026, 12, 2).unwrap());
        assert!(aug.triggered_rules.is_empty());
        let dec1 = assess(&d, chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
        assert!(dec1.triggered_rules.is_empty());
        assert_eq!(dec.triggered_rules, vec!["EU-AI-ACT-50-2"]);
    }
}
