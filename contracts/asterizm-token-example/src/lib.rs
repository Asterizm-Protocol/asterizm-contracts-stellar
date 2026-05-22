#![no_std]
use alloy_sol_types::{sol, SolValue};
use soroban_sdk::auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation};
use soroban_sdk::token::{self, Interface as _};
use soroban_sdk::xdr::FromXdr;
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, vec, Address, Bytes, BytesN, Env, IntoVal,
    String, Symbol,
};
use soroban_token_sdk::metadata::TokenMetadata;
use soroban_token_sdk::TokenUtils;

use crate::allowance::{read_allowance, spend_allowance, write_allowance};
use crate::balance::{read_balance, receive_balance, spend_balance};
use crate::metadata::{read_decimal, read_name, read_symbol, write_metadata};

mod allowance;
mod balance;
mod metadata;

fn check_nonnegative_amount(amount: i128) {
    if amount < 0 {
        panic!("negative amount is not allowed: {}", amount)
    }
}

pub(crate) const DAY_IN_LEDGERS: u32 = 17280;
pub(crate) const INSTANCE_BUMP_AMOUNT: u32 = 7 * DAY_IN_LEDGERS;
pub(crate) const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

pub(crate) const BALANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
pub(crate) const BALANCE_LIFETIME_THRESHOLD: u32 = BALANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[derive(Clone)]
#[contracttype]
pub struct AllowanceDataKey {
    pub from: Address,
    pub spender: Address,
}

#[contracttype]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}

#[derive(Clone)]
#[contracttype]
pub enum StorageKey {
    Admin,
    Settings,
    Client,
    CoinClient,
    Balance(Address),
    Allowance(AllowanceDataKey),
    RefundTransferAccount(BytesN<32>),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddTransferEvent {
    pub amount: u64,
    pub user_address: Address,
}

sol! {
    struct MessagePayloadEth {
        uint256 dst_address;
        uint256 amount;
        uint256 tx_id;
    }
}

#[derive(Clone)]
#[contracttype]
pub struct MessagePayload {
    pub dst_address: BytesN<32>,
    pub amount: u64,
    pub tx_id: u128,
}

#[derive(Clone)]
#[contracttype]
pub struct CoinClient {
    pub fee_receiver_address: Address,
    pub fee: i128,
    pub tx_id: u128,
    pub refund_fee: i128,
}

#[derive(Clone)]
#[contracttype]
pub struct RefundTransferAccount {
    pub user: Address,
    pub amount: u64,
}

#[contracterror]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
pub enum Error {
    NoSettings = 1,
    RefundRequestNotFound = 2,
    Unauthorized = 3,
    NoClient = 4,
    NoCoinClient = 5,
}

fn serialize_message_payload(env: &Env, payload: MessagePayload) -> Bytes {
    let dst_address = alloy_primitives::U256::from_be_bytes(payload.dst_address.to_array());
    let amount = alloy_primitives::U256::from(payload.amount);
    let tx_id = alloy_primitives::U256::from(payload.tx_id);

    let output = MessagePayloadEth {
        dst_address,
        amount,
        tx_id,
    };
    let output_encoded = output.abi_encode_packed();
    Bytes::from_slice(env, &output_encoded)
}

fn deserialize_message_payload(env: &Env, bytes: &Bytes) -> MessagePayload {
    let payload =
        MessagePayloadEth::abi_decode_sequence(bytes.to_buffer::<96>().as_slice()).unwrap();
    let dst_address = BytesN::from_array(env, &payload.dst_address.to_be_bytes::<32>());
    let amount = payload.amount.to::<u64>();
    let tx_id = payload.tx_id.to::<u128>();
    MessagePayload {
        dst_address,
        amount,
        tx_id,
    }
}

#[contract]
pub struct Token;

#[contractimpl]
impl Token {
    pub fn __constructor(e: Env, admin: Address, decimal: u32, name: String, symbol: String) {
        if decimal > 18 {
            panic!("Decimal must not be greater than 18");
        }
        e.storage().persistent().set(&StorageKey::Admin, &admin);
        write_metadata(
            &e,
            TokenMetadata {
                decimal,
                name,
                symbol,
            },
        )
    }

    pub fn upgrade(e: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = e.storage().persistent().get(&StorageKey::Admin).unwrap();
        admin.require_auth();

        e.deployer().update_current_contract_wasm(new_wasm_hash);
    }

    pub fn set_admin(env: &Env, new_admin: Address) {
        let admin = Self::admin(&env);
        admin.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage()
            .persistent()
            .set(&StorageKey::Admin, &new_admin);

        env.storage().persistent().extend_ttl(
            &StorageKey::Admin,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        TokenUtils::new(&env).events().set_admin(admin, new_admin);
    }

    pub fn admin(env: &Env) -> Address {
        let admin = env
            .storage()
            .persistent()
            .get::<_, Address>(&StorageKey::Admin)
            .unwrap();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Admin,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        admin
    }

    pub fn set_client(env: Env, address: Address) {
        Self::admin(&env).require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage()
            .persistent()
            .set(&StorageKey::Client, &address);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }

    pub fn initialize(
        env: Env,
        fee_receiver_address: Address,
        relay_owner: Address,
        notify_transfer_sending_result: bool,
        disable_hash_validation: bool,
        refund_enabled: bool,
        fee: i128,
        refund_fee: i128,
    ) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "create_client"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        relay_owner.to_val(),
                        notify_transfer_sending_result.into_val(&env),
                        disable_hash_validation.into_val(&env),
                        refund_enabled.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "create_client"),
            (
                env.current_contract_address(),
                relay_owner,
                notify_transfer_sending_result,
                disable_hash_validation,
                refund_enabled,
            )
                .into_val(&env),
        );

        let coin_client = CoinClient {
            fee_receiver_address,
            fee,
            tx_id: 0,
            refund_fee,
        };
        env.storage()
            .persistent()
            .set(&StorageKey::CoinClient, &coin_client);

        env.storage().persistent().extend_ttl(
            &StorageKey::CoinClient,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Ok(())
    }

    pub fn mint(e: Env, to: Address, amount: i128) {
        check_nonnegative_amount(amount);
        let admin = Self::admin(&e);
        admin.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        receive_balance(&e, to.clone(), amount);
        TokenUtils::new(&e).events().mint(admin, to, amount);
    }

    pub fn set_metadata(e: Env, decimal: u32, name: String, symbol: String) {
        if decimal > 18 {
            panic!("Decimal must not be greater than 18");
        }
        let admin: Address = e.storage().persistent().get(&StorageKey::Admin).unwrap();
        admin.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        write_metadata(&e, TokenMetadata { decimal, name, symbol });
    }

    pub fn receive_message(
        env: Env,
        dst_address: Address,
        tx_id: u128,
        src_chain_id: u64,
        src_address: BytesN<32>,
        transfer_hash: BytesN<32>,
        payload: Bytes,
    ) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "receive_message"),
            (
                Self::admin(&env),
                dst_address,
                tx_id,
                src_chain_id,
                src_address,
                transfer_hash,
                payload.clone(),
            )
                .into_val(&env),
        );

        let message_payload = deserialize_message_payload(&env, &payload);

        let mut address_bytes = [0u8; 32];

        message_payload
            .dst_address
            .copy_into_slice(&mut address_bytes);

        let mut address = [0u8; 32 + 12];
        let prev = [0u8, 0, 0, 0x12, 0, 0, 0, 0, 0, 0, 0, 0];
        address[0..12].copy_from_slice(&prev);
        address[12..32 + 12].copy_from_slice(&address_bytes);
        let bytes = Bytes::from_slice(&env, &address);
        let dst_address = Address::from_xdr(&env, &bytes).unwrap();

        receive_balance(&env, dst_address.clone(), message_payload.amount as i128);
        TokenUtils::new(&env).events().mint(
            Self::admin(&env),
            dst_address,
            message_payload.amount as i128,
        );

        Ok(())
    }

    pub fn send_message(
        env: Env,
        from: Address,
        dst_chain_id: u64,
        dst_address: BytesN<32>,
        amount: i128,
        tx_id: u128,
    ) -> Result<(), Error> {
        from.require_auth();
        check_nonnegative_amount(amount);

        spend_balance(&env, from.clone(), amount);
        TokenUtils::new(&env).events().burn(from.clone(), amount);

        let CoinClient {
            fee_receiver_address,
            fee,
            ..
        } = env
            .storage()
            .persistent()
            .get(&StorageKey::CoinClient)
            .ok_or(Error::NoCoinClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::CoinClient,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if fee > 0 {
            spend_balance(&env, from.clone(), fee);
            receive_balance(&env, fee_receiver_address.clone(), fee);
            TokenUtils::new(&env)
                .events()
                .transfer(from.clone(), fee_receiver_address, fee);
        }
        let amount = amount as u64;

        let message_payload = MessagePayload {
            dst_address,
            amount,
            tx_id,
        };
        let message_payload = serialize_message_payload(&env, message_payload);

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "init_send_msg"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        dst_chain_id.into_val(&env),
                        message_payload.into_val(&env),
                        tx_id.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let transfer_hash: BytesN<32> = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "init_send_msg"),
            (
                env.current_contract_address(),
                dst_chain_id,
                message_payload,
                tx_id,
            )
                .into_val(&env),
        );

        let refund_account = RefundTransferAccount { user: from, amount };
        env.storage().persistent().set(
            &StorageKey::RefundTransferAccount(transfer_hash.clone()),
            &refund_account,
        );

        env.storage().persistent().extend_ttl(
            &StorageKey::RefundTransferAccount(transfer_hash),
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Ok(())
    }

    pub fn add_refund_request(
        env: Env,
        from: Address,
        transfer_hash: BytesN<32>,
    ) -> Result<(), Error> {
        from.require_auth();

        let refund_key = StorageKey::RefundTransferAccount(transfer_hash.clone());
        let refund_account: RefundTransferAccount = env
            .storage()
            .persistent()
            .get(&refund_key)
            .ok_or(Error::RefundRequestNotFound)?;

        if refund_account.user != from {
            return Err(Error::Unauthorized);
        }

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "add_refund_req"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        transfer_hash.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "add_refund_req"),
            (env.current_contract_address(), transfer_hash).into_val(&env),
        );
        Ok(())
    }

    pub fn process_refund_request(
        env: Env,
        transfer_hash: BytesN<32>,
        status: bool,
    ) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "process_refund_req"),
            (
                Self::admin(&env),
                env.current_contract_address(),
                transfer_hash.clone(),
                status,
            )
                .into_val(&env),
        );

        if status {
            let refund_key = StorageKey::RefundTransferAccount(transfer_hash.clone());
            let refund_account: RefundTransferAccount = env
                .storage()
                .persistent()
                .get(&refund_key)
                .ok_or(Error::RefundRequestNotFound)?;

            receive_balance(
                &env,
                refund_account.user.clone(),
                refund_account.amount as i128,
            );
            TokenUtils::new(&env).events().mint(
                Self::admin(&env),
                refund_account.user.clone(),
                refund_account.amount as i128,
            );

            let CoinClient {
                fee_receiver_address,
                refund_fee,
                ..
            } = env
                .storage()
                .persistent()
                .get(&StorageKey::CoinClient)
                .ok_or(Error::NoCoinClient)?;

            env.storage().persistent().extend_ttl(
                &StorageKey::CoinClient,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );

            if refund_fee > 0 {
                spend_balance(&env, refund_account.user.clone(), refund_fee);
                receive_balance(&env, fee_receiver_address.clone(), refund_fee);
                TokenUtils::new(&env).events().transfer(
                    refund_account.user.clone(),
                    fee_receiver_address,
                    refund_fee,
                );
            }
        }

        Ok(())
    }

    pub fn create_trusted_addr(env: Env, chain_id: u64, address: BytesN<32>) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "create_trusted_addr"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        chain_id.into_val(&env),
                        address.to_val(),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "create_trusted_addr"),
            (env.current_contract_address(), chain_id, address).into_val(&env),
        );

        Ok(())
    }

    pub fn remove_trusted_addr(env: Env, chain_id: u64) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "remove_trusted_addr"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        chain_id.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "remove_trusted_addr"),
            (env.current_contract_address(), chain_id).into_val(&env),
        );

        Ok(())
    }

    pub fn create_sender(env: Env, address: Address) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "create_sender"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        address.to_val(),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "create_sender"),
            (env.current_contract_address(), address).into_val(&env),
        );

        Ok(())
    }

    pub fn remove_sender(env: Env, address: Address) -> Result<(), Error> {
        Self::admin(&env).require_auth();

        let client_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Client)
            .ok_or(Error::NoClient)?;

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client_address.clone(),
                    fn_name: Symbol::new(&env, "remove_sender"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        address.to_val(),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "remove_sender"),
            (env.current_contract_address(), address).into_val(&env),
        );

        Ok(())
    }
}

#[contractimpl]
impl token::Interface for Token {
    fn allowance(e: Env, from: Address, spender: Address) -> i128 {
        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        read_allowance(&e, from, spender).amount
    }

    fn approve(e: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32) {
        from.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        check_nonnegative_amount(amount);

        write_allowance(&e, from.clone(), spender.clone(), amount, expiration_ledger);
        TokenUtils::new(&e)
            .events()
            .approve(from, spender, amount, expiration_ledger);
    }

    fn balance(e: Env, id: Address) -> i128 {
        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        read_balance(&e, id)
    }

    fn transfer(e: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        check_nonnegative_amount(amount);

        spend_balance(&e, from.clone(), amount);
        receive_balance(&e, to.clone(), amount);
        TokenUtils::new(&e).events().transfer(from, to, amount);
    }

    fn transfer_from(e: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        check_nonnegative_amount(amount);

        spend_allowance(&e, from.clone(), spender, amount);
        spend_balance(&e, from.clone(), amount);
        receive_balance(&e, to.clone(), amount);
        TokenUtils::new(&e).events().transfer(from, to, amount)
    }

    fn burn(e: Env, from: Address, amount: i128) {
        from.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        check_nonnegative_amount(amount);

        spend_balance(&e, from.clone(), amount);
        TokenUtils::new(&e).events().burn(from, amount);
    }

    fn burn_from(e: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        check_nonnegative_amount(amount);

        spend_allowance(&e, from.clone(), spender, amount);
        spend_balance(&e, from.clone(), amount);
        TokenUtils::new(&e).events().burn(from, amount)
    }

    fn decimals(e: Env) -> u32 {
        read_decimal(&e)
    }

    fn name(e: Env) -> String {
        read_name(&e)
    }

    fn symbol(e: Env) -> String {
        read_symbol(&e)
    }
}

mod test;
