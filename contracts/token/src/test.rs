#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, testutils::Ledger, Address, Env};

// 📦 1. Test: Initialize contract successfully
#[test]
fn test_initialize_ecommerce() {
    // Setup test environment
    let env = Env::default();
    let contract_id = env.register(EcommerceContract, ());
    let client = EcommerceContractClient::new(&env, &contract_id);

    // Create mock addresses
    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);

    // Mock auth agar tidak perlu require_auth beneran
    env.mock_all_auths();

    // Call initialize
    client.initialize(&seller, &buyer);

    // Verify data tersimpan dengan benar
    let stored_seller: Address = env.storage().instance().get(&SELLER).unwrap();
    let stored_buyer: Address = env.storage().instance().get(&BUYER).unwrap();
    let total_belanja: i128 = env.storage().instance().get(&TOTAL_BELANJA_HARI_INI).unwrap();
    let invoice_counter: u64 = env.storage().instance().get(&INVOICE_COUNTER).unwrap();

    assert_eq!(stored_seller, seller);
    assert_eq!(stored_buyer, buyer);
    assert_eq!(total_belanja, 1i128);
    assert_eq!(invoice_counter, 0u64);
}

// 💰 2. Test: Payment success (balance == total)
#[test]
fn test_bayar_sukses() {
    let env = Env::default();
    let contract_id = env.register(EcommerceContract, ());
    let client = EcommerceContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let token_address = Address::generate(&env);

    env.mock_all_auths();

    // Initialize
    client.initialize(&seller, &buyer);

    // Call bayar dengan balance == total
    client.bayar(&buyer, &200i128, &200i128, &token_address);

    // Setelah bayar, total belanja harus reset ke 0
    let total_belanja: i128 = env.storage().instance().get(&TOTAL_BELANJA_HARI_INI).unwrap();
    assert_eq!(total_belanja, 0i128);
}

// 🚫 3. Test: Payment gagal karena saldo kurang
#[test]
#[should_panic(expected = "Saldo kurang")]
fn test_bayar_saldo_kurang() {
    let env = Env::default();
    let contract_id = env.register(EcommerceContract, ());
    let client = EcommerceContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let token_address = Address::generate(&env);

    env.mock_all_auths();

    client.initialize(&seller, &buyer);

    // Saldo < total → panic
    client.bayar(&buyer, &100i128, &200i128, &token_address);
}

// 🚫 4. Test: Payment gagal karena melebihi total tagihan
#[test]
#[should_panic(expected = "Pembayaran melebihi total tagihan")]
fn test_bayar_melebihi_total() {
    let env = Env::default();
    let contract_id = env.register(EcommerceContract, ());
    let client = EcommerceContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer = Address::generate(&env);
    let token_address = Address::generate(&env);

    env.mock_all_auths();

    client.initialize(&seller, &buyer);

    // Saldo > total → panic
    client.bayar(&buyer, &300i128, &200i128, &token_address);
}

// 🧾 5. Test: Buyer berubah setelah bayar
#[test]
fn test_buyer_updated_after_payment() {
    let env = Env::default();
    let contract_id = env.register(EcommerceContract, ());
    let client = EcommerceContractClient::new(&env, &contract_id);

    let seller = Address::generate(&env);
    let buyer1 = Address::generate(&env);
    let buyer2 = Address::generate(&env);
    let token_address = Address::generate(&env);

    env.mock_all_auths();

    client.initialize(&seller, &buyer1);

    // Buyer pertama bayar
    client.bayar(&buyer1, &100i128, &100i128, &token_address);

    // Buyer kedua bayar lagi
    client.bayar(&buyer2, &100i128, &100i128, &token_address);

    // Buyer terakhir yang tersimpan seharusnya buyer2
    let stored_buyer: Address = env.storage().instance().get(&BUYER).unwrap();
    assert_eq!(stored_buyer, buyer2);
}

// 🎓 TODO STUDENT EXERCISE:
// - test_invoice_counter_increment()
// - test_orders_map_created()
// - test_total_belanja_reset_after_payment()
// - test_seller_cannot_be_changed_without_auth()
