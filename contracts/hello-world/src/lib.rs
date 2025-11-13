#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to track individual donation records
#[contracttype]
#[derive(Clone)]
pub struct Donation {
    pub donation_id: u64,
    pub donor: Address,
    pub recipient_charity: String,
    pub amount: i128,
    pub timestamp: u64,
    pub purpose: String,
}

// Structure to track overall charity statistics
#[contracttype]
#[derive(Clone)]
pub struct CharityStats {
    pub total_donations: u64,
    pub total_amount: i128,
    pub active_donors: u64,
}

// Mapping donation ID to donation record
#[contracttype]
pub enum DonationBook {
    Donation(u64)
}

// Symbol for tracking total donation count
const DONATION_COUNT: Symbol = symbol_short!("D_COUNT");

// Symbol for charity statistics
const CHARITY_STATS: Symbol = symbol_short!("C_STATS");

#[contract]
pub struct CharityTransparencyContract;

#[contractimpl]
impl CharityTransparencyContract {

    // Function to record a new donation
    pub fn record_donation(
        env: Env, 
        donor: Address, 
        recipient_charity: String, 
        amount: i128, 
        purpose: String
    ) -> u64 {
        // Require donor authentication
        donor.require_auth();

        // Get current donation count
        let mut donation_count: u64 = env.storage().instance().get(&DONATION_COUNT).unwrap_or(0);
        donation_count += 1;

        // Get current timestamp
        let timestamp = env.ledger().timestamp();

        // Create donation record
        let donation = Donation {
            donation_id: donation_count,
            donor: donor.clone(),
            recipient_charity: recipient_charity.clone(),
            amount,
            timestamp,
            purpose,
        };

        // Update charity statistics
        let mut stats = Self::get_charity_stats(env.clone());
        stats.total_donations += 1;
        stats.total_amount += amount;
        stats.active_donors += 1; // Simplified - in production, track unique donors

        // Store donation record
        env.storage().instance().set(&DonationBook::Donation(donation_count), &donation);
        
        // Update donation count
        env.storage().instance().set(&DONATION_COUNT, &donation_count);
        
        // Update statistics
        env.storage().instance().set(&CHARITY_STATS, &stats);

        // Extend TTL for data persistence
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Donation recorded with ID: {}", donation_count);

        donation_count
    }

    // Function to view a specific donation by ID
    pub fn view_donation(env: Env, donation_id: u64) -> Donation {
        let key = DonationBook::Donation(donation_id);
        
        env.storage().instance().get(&key).unwrap_or(Donation {
            donation_id: 0,
            donor: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            recipient_charity: String::from_str(&env, "Not_Found"),
            amount: 0,
            timestamp: 0,
            purpose: String::from_str(&env, "Not_Found"),
        })
    }

    // Function to get overall charity statistics
    pub fn get_charity_stats(env: Env) -> CharityStats {
        env.storage().instance().get(&CHARITY_STATS).unwrap_or(CharityStats {
            total_donations: 0,
            total_amount: 0,
            active_donors: 0,
        })
    }

    // Function to get total donation count
    pub fn get_donation_count(env: Env) -> u64 {
        env.storage().instance().get(&DONATION_COUNT).unwrap_or(0)
    }
}