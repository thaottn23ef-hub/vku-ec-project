
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, String,
};

#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    FundAlreadyExists = 3,
    FundNotFound = 4,
    InvalidAmount = 5,
    DuplicatePayment = 6,
    InvalidPaymentId = 7,
    ArithmeticOverflow = 8,
}

#[contracttype]
#[derive(Clone)]
pub struct Fund {
    pub name: String,
    pub goal: i128,
    pub total: i128,
    pub created_at: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    Fund,
    Contribution(Address),
    Payment(Address, u64),
}

#[contract]
pub struct ClassFund;

#[contractimpl]
impl ClassFund {
    pub fn init(env: Env, admin: Address) -> Result<(), Error> {
        if env.storage().persistent().has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }
        admin.require_auth();
        env.storage().persistent().set(&DataKey::Admin, &admin);
        Ok(())
    }

    pub fn create_fund(env: Env, name: String, goal: i128) -> Result<(), Error> {
        let admin: Address = match env.storage().persistent().get(&DataKey::Admin) {
            Some(value) => value,
            None => return Err(Error::NotInitialized),
        };
        admin.require_auth();
        if env.storage().persistent().has(&DataKey::Fund) {
            return Err(Error::FundAlreadyExists);
        }
        if goal <= 0 {
            return Err(Error::InvalidAmount);
        }
        let fund = Fund {
            name,
            goal,
            total: 0,
            created_at: env.ledger().timestamp(),
        };
        env.storage().persistent().set(&DataKey::Fund, &fund);
        Ok(())
    }

    pub fn contribute(
        env: Env,
        member: Address,
        payment_id: u64,
        amount: i128,
    ) -> Result<(), Error> {
        member.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if payment_id == 0 {
            return Err(Error::InvalidPaymentId);
        }
        let payment_key = DataKey::Payment(member.clone(), payment_id);
        if env.storage().persistent().has(&payment_key) {
            return Err(Error::DuplicatePayment);
        }
        let mut fund: Fund = match env.storage().persistent().get(&DataKey::Fund) {
            Some(value) => value,
            None => return Err(Error::FundNotFound),
        };
        let contribution_key = DataKey::Contribution(member.clone());
        let previous: i128 = match env.storage().persistent().get(&contribution_key) {
            Some(value) => value,
            None => 0,
        };
        let new_contribution = previous
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        let new_total = fund
            .total
            .checked_add(amount)
            .ok_or(Error::ArithmeticOverflow)?;
        fund.total = new_total;
        env.storage()
            .persistent()
            .set(&contribution_key, &new_contribution);
        env.storage().persistent().set(&payment_key, &true);
        env.storage().persistent().set(&DataKey::Fund, &fund);
        Ok(())
    }

    pub fn get_total(env: Env) -> Result<i128, Error> {
        let fund: Fund = match env.storage().persistent().get(&DataKey::Fund) {
            Some(value) => value,
            None => return Err(Error::FundNotFound),
        };
        Ok(fund.total)
    }

    pub fn get_member_contribution(env: Env, member: Address) -> Result<i128, Error> {
        let _: Fund = match env.storage().persistent().get(&DataKey::Fund) {
            Some(value) => value,
            None => return Err(Error::FundNotFound),
        };
        let key = DataKey::Contribution(member);
        match env.storage().persistent().get(&key) {
            Some(value) => Ok(value),
            None => Ok(0),
        }
    }

    pub fn get_fund(env: Env) -> Result<Fund, Error> {
        match env.storage().persistent().get(&DataKey::Fund) {
            Some(value) => Ok(value),
            None => Err(Error::FundNotFound),
        }
    }
}
