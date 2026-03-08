use soroban_sdk::{Address, Env};

pub fn emit_offer_created(env: &Env, offer_id: u64, lender: &Address, principal: i128) {
    env.events()
        .publish(("offer_created", offer_id), (lender.clone(), principal));
}

pub fn emit_loan_accepted(env: &Env, loan_id: u64, borrower: &Address, offer_id: u64) {
    env.events()
        .publish(("loan_accepted", loan_id), (borrower.clone(), offer_id));
}

pub fn emit_loan_repaid(env: &Env, loan_id: u64, borrower: &Address, amount: i128) {
    env.events()
        .publish(("loan_repaid", loan_id), (borrower.clone(), amount));
}

pub fn emit_loan_liquidated(env: &Env, loan_id: u64, admin: &Address) {
    env.events()
        .publish(("loan_liquidated", loan_id), admin.clone());
}
