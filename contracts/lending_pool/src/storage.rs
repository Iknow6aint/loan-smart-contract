use soroban_sdk::{Address, Env};

use crate::types::{DataKey, Error, Loan, Offer};

pub fn has_admin(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

pub fn get_admin(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(Error::NotInitialized)
}

pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

pub fn next_offer_id(env: &Env) -> u64 {
    let current: u64 = env.storage().instance().get(&DataKey::OfferCount).unwrap_or(0);
    let next = current + 1;
    env.storage().instance().set(&DataKey::OfferCount, &next);
    next
}

pub fn next_loan_id(env: &Env) -> u64 {
    let current: u64 = env.storage().instance().get(&DataKey::LoanCount).unwrap_or(0);
    let next = current + 1;
    env.storage().instance().set(&DataKey::LoanCount, &next);
    next
}

pub fn set_offer(env: &Env, offer: &Offer) {
    env.storage().persistent().set(&DataKey::Offer(offer.id), offer);
}

pub fn get_offer(env: &Env, offer_id: u64) -> Result<Offer, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Offer(offer_id))
        .ok_or(Error::OfferNotFound)
}

pub fn set_loan(env: &Env, loan: &Loan) {
    env.storage().persistent().set(&DataKey::Loan(loan.id), loan);
}

pub fn get_loan(env: &Env, loan_id: u64) -> Result<Loan, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Loan(loan_id))
        .ok_or(Error::LoanNotFound)
}
