extern crate std;

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{types::LoanStatus, LendingPoolContract, LendingPoolContractClient};

#[test]
fn create_accept_and_repay_flow() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(LendingPoolContract, ());
    let client = LendingPoolContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let lender = Address::generate(&env);
    let borrower = Address::generate(&env);
    let asset = Address::generate(&env);

    client.initialize(&admin);

    let offer_id = client.create_offer(&lender, &asset, &1_000_000, &1200, &30);
    let loan_id = client.accept_offer(&borrower, &offer_id);

    let total_due = client.get_total_due(&loan_id);
    let repaid = client.repay(&borrower, &loan_id, &total_due);

    assert!(repaid);
    let loan = client.get_loan(&loan_id);
    assert_eq!(loan.status, LoanStatus::Repaid);
}
