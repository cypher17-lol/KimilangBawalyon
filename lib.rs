#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol,
};

/// Storage keys
#[contracttype]
pub enum DataKey {
    Ride(u64),
}

/// Ride state
#[contracttype]
#[derive(Clone)]
pub struct Ride {
    pub rider: Address,
    pub driver: Address,
    pub fare: i128,
    pub started: bool,
    pub completed: bool,
}

#[contract]
pub struct JeepFareSync;

#[contractimpl]
impl JeepFareSync {

    /// Create a ride and lock fare
    pub fn create_ride(
        env: Env,
        ride_id: u64,
        rider: Address,
        driver: Address,
        fare: i128,
    ) {
        if env.storage().instance().has(&DataKey::Ride(ride_id)) {
            panic!("Ride already exists");
        }

        let ride = Ride {
            rider: rider.clone(),
            driver,
            fare,
            started: false,
            completed: false,
        };

        env.storage().instance().set(&DataKey::Ride(ride_id), &ride);

        env.events().publish(
            (symbol_short!("ride"), symbol_short!("created")),
            ride_id,
        );
    }

    /// Driver confirms ride start
    pub fn start_ride(env: Env, ride_id: u64) {
        let mut ride: Ride = env
            .storage()
            .instance()
            .get(&DataKey::Ride(ride_id))
            .expect("Ride not found");

        if ride.started {
            panic!("Already started");
        }

        ride.started = true;

        env.storage().instance().set(&DataKey::Ride(ride_id), &ride);

        env.events().publish(
            (symbol_short!("ride"), symbol_short!("start")),
            ride_id,
        );
    }

    /// Mark ride as completed and trigger payment
    pub fn complete_ride(env: Env, ride_id: u64) {
        let mut ride: Ride = env
            .storage()
            .instance()
            .get(&DataKey::Ride(ride_id))
            .expect("Ride not found");

        if !ride.started {
            panic!("Ride not started");
        }

        if ride.completed {
            panic!("Already completed");
        }

        ride.completed = true;

        env.storage().instance().set(&DataKey::Ride(ride_id), &ride);

        // Simulated payment event (replace with real SAC transfer in production)
        env.events().publish(
            (symbol_short!("pay"), ride.driver.clone()),
            ride.fare,
        );
    }

    /// Check ride status
    pub fn get_ride(env: Env, ride_id: u64) -> Ride {
        env.storage()
            .instance()
            .get(&DataKey::Ride(ride_id))
            .expect("Ride not found")
    }
}
