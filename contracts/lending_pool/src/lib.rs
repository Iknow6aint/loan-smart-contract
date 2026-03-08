#![no_std]

mod events;
mod storage;
mod types;

use soroban_sdk::{contract, contractimpl, Address, Env};
use storage::{
    get_admin, get_loan, get_offer, has_admin, next_loan_id, next_offer_id, set_admin, set_loan,
    set_offer,
};
use types::{DataKey, Error, Loan, LoanStatus, Offer, OfferStatus};

#[contract]
pub struct LendingPoolContract;

#[contractimpl]
impl LendingPoolContract {
    // One-time contract bootstrapping. Sets the admin and resets counters.
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        admin.require_auth();
        if has_admin(&env) {
            return Err(Error::AlreadyInitialized);
        }
        set_admin(&env, &admin);
        env.storage().instance().set(&DataKey::OfferCount, &0u64);
        env.storage().instance().set(&DataKey::LoanCount, &0u64);
        Ok(())
    }

    pub fn create_offer(
        env: Env,
        lender: Address,
        asset: Address,
        principal: i128,
        apr_bps: u32,
        duration_days: u32,
    ) -> Result<u64, Error> {
        // Lender signs offer creation so off-chain services can trust ownership.
        lender.require_auth();

        if principal <= 0 {
            return Err(Error::InvalidAmount);
        }
        if duration_days == 0 {
            return Err(Error::InvalidDuration);
        }
        if apr_bps == 0 {
            return Err(Error::InvalidApr);
        }

        // IDs are generated on-chain to avoid backend-generated ID conflicts.
        let offer_id = next_offer_id(&env);
        let offer = Offer {
            id: offer_id,
            lender: lender.clone(),
            asset,
            principal,
            apr_bps,
            duration_days,
            status: OfferStatus::Open,
        };

        set_offer(&env, &offer);
        events::emit_offer_created(&env, offer_id, &lender, principal);
        Ok(offer_id)
    }

    pub fn accept_offer(env: Env, borrower: Address, offer_id: u64) -> Result<u64, Error> {
        borrower.require_auth();

        let mut offer = get_offer(&env, offer_id)?;
        if offer.status != OfferStatus::Open {
            return Err(Error::OfferNotOpen);
        }

        // Accepting an offer mints an active loan record with deterministic due date.
        let loan_id = next_loan_id(&env);
        let now = env.ledger().timestamp();
        let due_ts = now + (offer.duration_days as u64 * 86_400);

        let loan = Loan {
            id: loan_id,
            offer_id,
            lender: offer.lender.clone(),
            borrower: borrower.clone(),
            asset: offer.asset.clone(),
            principal: offer.principal,
            apr_bps: offer.apr_bps,
            start_ts: now,
            due_ts,
            repaid_amount: 0,
            status: LoanStatus::Active,
        };

        offer.status = OfferStatus::Accepted;
        set_offer(&env, &offer);
        set_loan(&env, &loan);

        events::emit_loan_accepted(&env, loan_id, &borrower, offer_id);
        Ok(loan_id)
    }

    pub fn repay(env: Env, borrower: Address, loan_id: u64, amount: i128) -> Result<bool, Error> {
        borrower.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let mut loan = get_loan(&env, loan_id)?;
        if loan.borrower != borrower {
            return Err(Error::Unauthorized);
        }
        if loan.status != LoanStatus::Active {
            return Err(Error::LoanNotActive);
        }

        // Incremental repayment allows multiple partial repayment calls.
        loan.repaid_amount += amount;

        // State transition to Repaid happens only when principal + interest is fully covered.
        let total_due = Self::total_due(&loan);
        if loan.repaid_amount >= total_due {
            loan.status = LoanStatus::Repaid;
        }

        set_loan(&env, &loan);
        events::emit_loan_repaid(&env, loan_id, &borrower, amount);
        Ok(loan.status == LoanStatus::Repaid)
    }

    pub fn liquidate(env: Env, admin: Address, loan_id: u64) -> Result<bool, Error> {
        admin.require_auth();
        let expected_admin = get_admin(&env)?;
        if admin != expected_admin {
            return Err(Error::Unauthorized);
        }

        let mut loan = get_loan(&env, loan_id)?;
        if loan.status != LoanStatus::Active {
            return Err(Error::LoanNotActive);
        }

        // Liquidation is time-gated using on-chain ledger time.
        let now = env.ledger().timestamp();
        if now <= loan.due_ts {
            return Err(Error::LoanNotOverdue);
        }

        loan.status = LoanStatus::Liquidated;
        set_loan(&env, &loan);
        events::emit_loan_liquidated(&env, loan_id, &admin);
        Ok(true)
    }

    pub fn get_offer(env: Env, offer_id: u64) -> Result<Offer, Error> {
        get_offer(&env, offer_id)
    }

    pub fn get_loan(env: Env, loan_id: u64) -> Result<Loan, Error> {
        get_loan(&env, loan_id)
    }

    pub fn get_total_due(env: Env, loan_id: u64) -> Result<i128, Error> {
        let loan = get_loan(&env, loan_id)?;
        Ok(Self::total_due(&loan))
    }

    fn total_due(loan: &Loan) -> i128 {
        // Simple interest model for MVP:
        // principal * APR(bps) * days / (10_000 * 365)
        let interest = (loan.principal * loan.apr_bps as i128 * loan.duration_days_as_i128())
            / (10_000 * 365);
        loan.principal + interest
    }
}

trait LoanMath {
    fn duration_days_as_i128(&self) -> i128;
}

impl LoanMath for Loan {
    fn duration_days_as_i128(&self) -> i128 {
        let duration_secs = self.due_ts.saturating_sub(self.start_ts);
        (duration_secs / 86_400) as i128
    }
}

#[cfg(test)]
mod test;
