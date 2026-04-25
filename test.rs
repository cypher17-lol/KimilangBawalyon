#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_happy_path_full_flow() {
    let env = Env::default();
    let contract_id = env.register_contract(None, JeepFareSync);
    let client = JeepFareSyncClient::new(&env, &contract_id);

    let rider = Address::random(&env);
    let driver = Address::random(&env);

    client.create_ride(&1, &rider, &driver, &50);
    client.start_ride(&1);
    client.complete_ride(&1);

    let ride = client.get_ride(&1);
    assert!(ride.started);
    assert!(ride.completed);
    assert_eq!(ride.fare, 50);
}

#[test]
#[should_panic(expected = "Ride already exists")]
fn test_duplicate_ride() {
    let env = Env::default();
    let contract_id = env.register_contract(None, JeepFareSync);
    let client = JeepFareSyncClient::new(&env, &contract_id);

    let rider = Address::random(&env);
    let driver = Address::random(&env);

    client.create_ride(&1, &rider, &driver, &50);
    client.create_ride(&1, &rider, &driver, &50);
}

#[test]
fn test_state_after_creation() {
    let env = Env::default();
    let contract_id = env.register_contract(None, JeepFareSync);
    let client = JeepFareSyncClient::new(&env, &contract_id);

    let rider = Address::random(&env);
    let driver = Address::random(&env);

    client.create_ride(&2, &rider, &driver, &75);

    let ride = client.get_ride(&2);
    assert_eq!(ride.fare, 75);
    assert!(!ride.started);
}
