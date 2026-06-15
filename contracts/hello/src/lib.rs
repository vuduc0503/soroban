#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};

#[contract]
pub struct CrossBorderWallet;

#[contractimpl]
impl CrossBorderWallet {
    // Nạp tiền vào ví theo loại tiền tệ (VD: VND, USD, THB)
    pub fn deposit(env: Env, user: Address, currency: Symbol, amount: u64) {
        user.require_auth();
        let mut current_balance: u64 = env.storage().instance().get(&currency).unwrap_or(0);
        current_balance += amount;
        env.storage().instance().set(&currency, &current_balance);
    }

    // Kiểm tra số dư của một loại tiền cụ thể trong ví
    pub fn get_balance(env: Env, currency: Symbol) -> u64 {
        env.storage().instance().get(&currency).unwrap_or(0)
    }

    // Hàm thanh toán: Trừ số dư ví sau khi Backend đã xử lý quét QR và quy đổi tỷ giá
    pub fn pay(env: Env, user: Address, source_currency: Symbol, amount_deducted: u64) {
        user.require_auth();
        let mut user_bal: u64 = env.storage().instance().get(&source_currency).unwrap_or(0);
        
        if user_bal >= amount_deducted {
            user_bal -= amount_deducted;
            env.storage().instance().set(&source_currency, &user_bal);
            
            // Note: Trong thực tế, Contract sẽ gọi DEX để hoán đổi (swap) 
            // và chuyển token đích cho người bán (Merchant).
        } else {
            panic!("Insufficient balance");
        }
    }
}