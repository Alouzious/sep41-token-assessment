#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, String};

use crate::our_token::{SibToken, SibTokenClient};

const INITIAL_SUPPLY: i128 = 1_000_000_000_000_000_000_000; 

struct SetUpResult<'a> {
    env: Env,
    client: SibTokenClient<'a>,
    admin: Address,
    sender: Address,
    receiver: Address,
}

fn setup<'a>() -> SetUpResult<'a> {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let sender = Address::generate(&env);
    let receiver = Address::generate(&env);

    let contract_id = env.register(SibToken, (&admin, &INITIAL_SUPPLY));
    let client = SibTokenClient::new(&env, &contract_id);

    SetUpResult {
        env,
        client,
        admin,
        sender,
        receiver,
    }
}


#[test]
fn test_name() {
    let s = setup();
    assert_eq!(s.client.name(), String::from_str(&s.env, "SibToken"));
}

#[test]
fn test_symbol() {
    let s = setup();
    let sym = s.client.symbol();
    assert_eq!(sym, String::from_str(&s.env, "SIB"));
    assert_ne!(sym, String::from_str(&s.env, "Sib"));
}

#[test]
fn test_decimals() {
    let s = setup();
    assert_eq!(s.client.decimals(), 18u32);
}


#[test]
fn test_constructor_mints_to_admin() {
    let s = setup();
    assert_eq!(s.client.balance(&s.admin), INITIAL_SUPPLY);
}

#[test]
fn test_total_supply_after_constructor() {
    let s = setup();
    assert_eq!(s.client.total_supply(), INITIAL_SUPPLY);
}

#[test]
fn test_mint_increases_balance_and_supply() {
    let s = setup();
    let mint_amount: i128 = 500_000_000_000_000_000_000; 

    s.client.mint(&s.sender, &mint_amount);

    assert_eq!(s.client.balance(&s.sender), mint_amount);
    assert_eq!(s.client.total_supply(), INITIAL_SUPPLY + mint_amount);
}


#[test]
fn test_balance_zero_for_new_address() {
    let s = setup();
    assert_eq!(s.client.balance(&s.sender), 0);
}

#[test]
fn test_transfer_moves_tokens() {
    let s = setup();
    let amount: i128 = 100_000_000_000_000_000_000; 
    s.client.mint(&s.sender, &amount);
    assert_eq!(s.client.balance(&s.sender), amount);

    s.client.transfer(&s.sender, &s.receiver, &amount);

    assert_eq!(s.client.balance(&s.sender), 0);
    assert_eq!(s.client.balance(&s.receiver), amount);
}

#[test]
#[should_panic]
fn test_transfer_fails_with_insufficient_funds() {
    let s = setup();
    s.client.transfer(&s.sender, &s.receiver, &1000);
}

#[test]
fn test_approve_sets_allowance() {
    let s = setup();
    let amount: i128 = 50_000_000_000_000_000_000;

    s.client.approve(&s.admin, &s.sender, &amount, &999999u32);

    assert_eq!(s.client.allowance(&s.admin, &s.sender), amount);
}

#[test]
fn test_allowance_zero_by_default() {
    let s = setup();
    assert_eq!(s.client.allowance(&s.sender, &s.receiver), 0);
}

#[test]
fn test_transfer_from_works() {
    let s = setup();
    let allowance: i128 = 200_000_000_000_000_000_000;
    let transfer_amount: i128 = 100_000_000_000_000_000_000;

    s.client.approve(&s.admin, &s.sender, &allowance, &999999u32);

    s.client.transfer_from(&s.sender, &s.admin, &s.receiver, &transfer_amount);

    assert_eq!(s.client.balance(&s.admin), INITIAL_SUPPLY - transfer_amount);
    assert_eq!(s.client.balance(&s.receiver), transfer_amount);
    assert_eq!(
        s.client.allowance(&s.admin, &s.sender),
        allowance - transfer_amount
    );
}

#[test]
#[should_panic]
fn test_transfer_from_fails_insufficient_allowance() {
    let s = setup();
    s.client.transfer_from(&s.sender, &s.admin, &s.receiver, &1000);
}

#[test]
#[should_panic]
fn test_transfer_from_fails_insufficient_funds() {
    let s = setup();
    s.client.approve(&s.sender, &s.admin, &5000, &999999u32);
    s.client.transfer_from(&s.admin, &s.sender, &s.receiver, &5000);
}


#[test]
fn test_burn_reduces_balance_and_supply() {
    let s = setup();
    let burn_amount: i128 = 100_000_000_000_000_000_000;

    s.client.burn(&s.admin, &burn_amount);

    assert_eq!(s.client.balance(&s.admin), INITIAL_SUPPLY - burn_amount);
    assert_eq!(s.client.total_supply(), INITIAL_SUPPLY - burn_amount);
}

#[test]
#[should_panic]
fn test_burn_fails_with_insufficient_funds() {
    let s = setup();
    // sender has 0 tokens
    s.client.burn(&s.sender, &1000);
}


#[test]
fn test_burn_from_works() {
    let s = setup();
    let allowance: i128 = 300_000_000_000_000_000_000;
    let burn_amount: i128 = 150_000_000_000_000_000_000;

    s.client.approve(&s.admin, &s.sender, &allowance, &999999u32);

    s.client.burn_from(&s.sender, &s.admin, &burn_amount);

    assert_eq!(s.client.balance(&s.admin), INITIAL_SUPPLY - burn_amount);
    assert_eq!(s.client.total_supply(), INITIAL_SUPPLY - burn_amount);
    assert_eq!(
        s.client.allowance(&s.admin, &s.sender),
        allowance - burn_amount
    );
}

#[test]
#[should_panic]
fn test_burn_from_fails_insufficient_allowance() {
    let s = setup();
    s.client.burn_from(&s.sender, &s.admin, &1000);
}