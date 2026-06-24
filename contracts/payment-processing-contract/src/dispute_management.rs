use soroban_sdk::{Env, String, Vec};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DisputeStatus {
    Open,
    Investigating,
    ResolvedUphold,
    ResolvedOverturn,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DisputeResolution {
    Uphold,
    Overturn,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisputeRecord {
    pub dispute_id: String,
    pub refund_id: String,
    pub initiator: String,
    pub reason: String,
    pub status: DisputeStatus,
    pub evidence: Vec<String>,
    pub history: Vec<String>,
    pub admin_review_queue: bool,
    pub appeal_count: u32,
}

pub fn create_dispute(
    env: &Env,
    dispute_id: &str,
    refund_id: &str,
    initiator: &str,
    reason: &str,
) -> DisputeRecord {
    let mut history = Vec::new(env);
    history.push_back(String::from_str(env, "dispute_created"));

    DisputeRecord {
        dispute_id: String::from_str(env, dispute_id),
        refund_id: String::from_str(env, refund_id),
        initiator: String::from_str(env, initiator),
        reason: String::from_str(env, reason),
        status: DisputeStatus::Open,
        evidence: Vec::new(env),
        history,
        admin_review_queue: true,
        appeal_count: 0,
    }
}

pub fn add_evidence(env: &Env, dispute: &mut DisputeRecord, evidence: &str) {
    dispute.evidence.push_back(String::from_str(env, evidence));
    dispute.history.push_back(String::from_str(env, "evidence_added"));
}

pub fn investigate_dispute(env: &Env, dispute: &mut DisputeRecord, note: &str) {
    dispute.status = DisputeStatus::Investigating;
    dispute.history.push_back(String::from_str(env, note));
}

pub fn resolve_dispute(
    env: &Env,
    dispute: &mut DisputeRecord,
    resolution: DisputeResolution,
) -> Result<(), String> {
    match resolution {
        DisputeResolution::Uphold => {
            dispute.status = DisputeStatus::ResolvedUphold;
        }
        DisputeResolution::Overturn => {
            dispute.status = DisputeStatus::ResolvedOverturn;
            dispute.appeal_count += 1;
        }
    }
    dispute.history.push_back(String::from_str(env, "resolved"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_full_dispute_lifecycle() {
        let env = Env::default();
        let mut dispute = create_dispute(&env, "dispute-1", "refund-1", "payer", "refund rejected");

        add_evidence(&env, &mut dispute, "receipt.png");
        investigate_dispute(&env, &mut dispute, "merchant response reviewed");
        resolve_dispute(&env, &mut dispute, DisputeResolution::Overturn).unwrap();

        assert!(dispute.admin_review_queue);
        assert_eq!(dispute.evidence.len(), 1);
        assert_eq!(dispute.appeal_count, 1);
        assert_eq!(dispute.history.len(), 4);
    }
}
