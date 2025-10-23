#![no_std]

// use core::iter::Map;
use soroban_sdk::{contract, contractimpl, symbol_short, token, Address, Env, Map, Symbol};

const SELLER: Symbol = symbol_short!("seller");
const BUYER: Symbol = symbol_short!("buyer");
const TOTAL_BELANJA_HARI_INI: Symbol = symbol_short!("TotalBuy");
const INVOICE_COUNTER: Symbol = symbol_short!("inv_ctr");
const ORDER: Symbol = symbol_short!("order");


// const OWNER: Symbol = symbol_short!("owner");
// const INVOICE_COUNTER: Symbol = symbol_short!("inv_ctr");  // untuk auto-increment invoice ID
// const TOTAL_SALES: Symbol = symbol_short!("sales");

#[contract]
pub struct EcommerceContract;

#[contractimpl]
impl EcommerceContract {
    pub fn initialize(env: Env, to: Address, from: Address) {
        to.require_auth();
        //
        env.storage().instance().set(&SELLER, &to);
        env.storage().instance().set(&BUYER, &from);
        env.storage().instance().set(&INVOICE_COUNTER, &0u64);
        env.storage()
            .instance()
            .set(&TOTAL_BELANJA_HARI_INI, &1i128);

        // let orders : Map<Address, i128> = Map::new(&env); // ini nge track bayar berapa ke siapa
        // env.storage().instance().set(&ORDER, &orders);

        let orders: Map<Address, i128> = Map::new(&env);
        env.storage().instance().set(&ORDER, &orders);
    }

    pub fn bayar(env: Env, donor: Address, balance: i128, total: i128, token_address: Address) {
        donor.require_auth();

        if balance < total {
            panic!("Saldo kurang, bayar sesuai total tagihan");
        } else if balance > total {
            panic!("Pembayaran melebihi total tagihan");
        }

        // Set buyer and get seller from storage
        env.storage().instance().set(&BUYER, &donor);
        let seller: Address = env.storage().instance().get(&SELLER).unwrap();
        
        // Create token client and perform transfer
        let token_client: token::TokenClient<'_> = token::Client::new(&env, &token_address);
        token_client.transfer(&donor, &seller, &total);

        // Reset total belanja
        env.storage().instance().set(&TOTAL_BELANJA_HARI_INI, &0i128);
    }
}

mod test;
