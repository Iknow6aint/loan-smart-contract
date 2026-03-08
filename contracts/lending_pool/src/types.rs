use soroban_sdk::{contracterror, contracttype, Address};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    InvalidDuration = 4,
    InvalidApr = 5,
    OfferNotFound = 6,
    OfferNotOpen = 7,
    LoanNotFound = 8,
    LoanNotActive = 9,
    Unauthorized = 10,
    LoanNotOverdue = 11,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OfferStatus {
    Open,
    Accepted,
    Cancelled,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoanStatus {
    Active,
    Repaid,
    Liquidated,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offer {
    pub id: u64,
    pub lender: Address,
    pub asset: Address,
    pub principal: i128,
    pub apr_bps: u32,
    pub duration_days: u32,
    pub status: OfferStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Loan {
    pub id: u64,
    pub offer_id: u64,
    pub lender: Address,
    pub borrower: Address,
    pub asset: Address,
    pub principal: i128,
    pub apr_bps: u32,
    pub start_ts: u64,
    pub due_ts: u64,
    pub repaid_amount: i128,
    pub status: LoanStatus,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    OfferCount,
    LoanCount,
    Offer(u64),
    Loan(u64),
}
