#![no_std]
// Some contract entrypoints (`initialize`, `receive_message`) have wide, fixed
// ABIs; the `too_many_arguments` lint fires on the `#[contractimpl]`-generated
// code and cannot be addressed without changing the on-chain interface.
#![allow(clippy::too_many_arguments)]
use alloy_sol_types::{sol, SolValue};
use soroban_sdk::auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation};
use soroban_sdk::token::{self, Interface as _};
use soroban_sdk::xdr::FromXdr;
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, vec, Address, Bytes,
    BytesN, Env, IntoVal, Map, String, Symbol, Vec,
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
    // --- existing persistent variants — order kept byte-for-byte for storage
    // compatibility with a deployed `asterizm-token-example` instance on upgrade.
    Admin,
    Settings,
    Client,
    CoinClient,
    Balance(Address),
    Allowance(AllowanceDataKey),
    RefundTransferAccount(BytesN<32>),
    // --- new, PERSISTENT (per-key): absence of key = not allowlisted ---
    Allowlisted(Address),
    // --- new, INSTANCE storage ---
    Governance,
    Operator,
    GateActive,
    FrozenSet,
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
    // --- RWA gate ---
    RolesAlreadyInit = 6,  // init_roles called twice
    AccountNotAllowed = 7, // address not in allowlist while gate is active
    AccountFrozen = 8,     // address is frozen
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

// --- RWA gate helpers ----------------------------------------------------

// Master switch. Absence of the key (e.g. right after an upgrade) reads as
// `false` so the token behaves exactly as before until governance enables it.
fn read_gate_active(e: &Env) -> bool {
    e.storage()
        .instance()
        .get(&StorageKey::GateActive)
        .unwrap_or(false)
}

// Frozen accounts are stored as a single `Map<Address, ()>` in instance
// storage; freeze status = membership in the map. Instance storage shares the
// contract instance TTL, so the set is always live while the contract is.
fn read_frozen_set(e: &Env) -> Map<Address, ()> {
    e.storage()
        .instance()
        .get(&StorageKey::FrozenSet)
        .unwrap_or_else(|| Map::new(e))
}

// Compliance precondition check. Either returns without side effects, or
// reverts the whole transaction via `panic_with_error!`. `token::Interface`
// functions return `()`, so a typed `Err` is impossible there — panic is the
// only atomic-revert mechanism.
fn ensure_can_hold(e: &Env, addr: &Address) {
    // Gate disabled -> behave exactly as before the upgrade.
    if !read_gate_active(e) {
        return;
    }

    // Allowlist — persistent per-key entry.
    if !e
        .storage()
        .persistent()
        .has(&StorageKey::Allowlisted(addr.clone()))
    {
        panic_with_error!(e, Error::AccountNotAllowed);
    }

    // Freeze — instance Map, always live (see contract storage layout notes).
    if read_frozen_set(e).contains_key(addr.clone()) {
        panic_with_error!(e, Error::AccountFrozen);
    }

    // SUCCESS path only: the transaction will not revert here, so `extend_ttl`
    // commits durably. No `extend_ttl` before the panic branches above — it
    // would be rolled back together with the transaction.
    e.storage().persistent().extend_ttl(
        &StorageKey::Allowlisted(addr.clone()),
        BALANCE_LIFETIME_THRESHOLD,
        BALANCE_BUMP_AMOUNT,
    );
}

#[contract]
pub struct Token;

#[contractimpl]
impl Token {
    pub fn __constructor(
        e: Env,
        governance: Address,
        operator: Address,
        decimal: u32,
        name: String,
        symbol: String,
    ) {
        if decimal > 18 {
            panic!("Decimal must not be greater than 18");
        }
        // RWA roles live in instance storage. `Admin` is NOT written for fresh
        // deploys; the gate is left disabled (GateActive absent -> false).
        e.storage()
            .instance()
            .set(&StorageKey::Governance, &governance);
        e.storage().instance().set(&StorageKey::Operator, &operator);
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
        Self::governance(&e).require_auth();

        e.deployer().update_current_contract_wasm(new_wasm_hash);
    }

    // --- role management -------------------------------------------------

    // One-shot migration entrypoint for an already deployed
    // `asterizm-token-example` instance: populates `Governance`/`Operator`
    // after an upgrade. Authorized by the legacy `Admin` key.
    pub fn init_roles(e: Env, governance: Address, operator: Address) -> Result<(), Error> {
        if e.storage().instance().has(&StorageKey::Governance) {
            return Err(Error::RolesAlreadyInit);
        }

        let admin: Address = e
            .storage()
            .persistent()
            .get(&StorageKey::Admin)
            .ok_or(Error::Unauthorized)?;
        admin.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        e.storage()
            .instance()
            .set(&StorageKey::Governance, &governance);
        e.storage().instance().set(&StorageKey::Operator, &operator);

        // Admin kept post-migration only as historical init_roles authorizer;
        // inert — no function reads it after init_roles, which is one-shot.

        e.events().publish(
            (Symbol::new(&e, "roles_init"),),
            (governance, operator),
        );
        Ok(())
    }

    pub fn set_governance(e: Env, new_governance: Address) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        e.storage()
            .instance()
            .set(&StorageKey::Governance, &new_governance);

        e.events()
            .publish((Symbol::new(&e, "set_gov"),), new_governance);
    }

    pub fn set_operator(e: Env, new_operator: Address) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        e.storage()
            .instance()
            .set(&StorageKey::Operator, &new_operator);

        e.events()
            .publish((Symbol::new(&e, "set_oper"),), new_operator);
    }

    pub fn governance(e: &Env) -> Address {
        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        e.storage()
            .instance()
            .get(&StorageKey::Governance)
            .unwrap()
    }

    pub fn operator(e: &Env) -> Address {
        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        e.storage().instance().get(&StorageKey::Operator).unwrap()
    }

    // --- allowlist / freeze / gate --------------------------------------

    pub fn add_to_allowlist(e: Env, accounts: Vec<Address>) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        for acc in accounts.iter() {
            let key = StorageKey::Allowlisted(acc.clone());
            e.storage().persistent().set(&key, &true);
            e.storage().persistent().extend_ttl(
                &key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
            e.events().publish((Symbol::new(&e, "allow_add"),), acc);
        }
    }

    pub fn remove_from_allowlist(e: Env, accounts: Vec<Address>) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        for acc in accounts.iter() {
            e.storage()
                .persistent()
                .remove(&StorageKey::Allowlisted(acc.clone()));
            e.events().publish((Symbol::new(&e, "allow_rm"),), acc);
        }
    }

    // Optional maintenance: proactively extend TTL of allowlist entries for
    // long-idle holders. Non-panicking — silently skips absent keys.
    pub fn bump_allowlist(e: Env, accounts: Vec<Address>) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        for acc in accounts.iter() {
            let key = StorageKey::Allowlisted(acc);
            if e.storage().persistent().has(&key) {
                e.storage().persistent().extend_ttl(
                    &key,
                    BALANCE_LIFETIME_THRESHOLD,
                    BALANCE_BUMP_AMOUNT,
                );
            }
        }
    }

    pub fn freeze(e: Env, account: Address) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let mut frozen = read_frozen_set(&e);
        frozen.set(account.clone(), ());
        e.storage()
            .instance()
            .set(&StorageKey::FrozenSet, &frozen);

        e.events().publish((Symbol::new(&e, "frozen"),), account);
    }

    pub fn unfreeze(e: Env, account: Address) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let mut frozen = read_frozen_set(&e);
        frozen.remove(account.clone());
        e.storage()
            .instance()
            .set(&StorageKey::FrozenSet, &frozen);

        e.events().publish((Symbol::new(&e, "unfrozen"),), account);
    }

    pub fn set_gate_active(e: Env, active: bool) {
        Self::governance(&e).require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        e.storage().instance().set(&StorageKey::GateActive, &active);

        e.events().publish((Symbol::new(&e, "gate"),), active);
    }

    pub fn is_allowlisted(e: Env, account: Address) -> bool {
        e.storage()
            .persistent()
            .has(&StorageKey::Allowlisted(account))
    }

    pub fn is_frozen(e: Env, account: Address) -> bool {
        read_frozen_set(&e).contains_key(account)
    }

    pub fn is_gate_active(e: Env) -> bool {
        read_gate_active(&e)
    }

    pub fn set_client(env: Env, address: Address) {
        Self::governance(&env).require_auth();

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
        Self::governance(&env).require_auth();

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
        let governance = Self::governance(&e);
        governance.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        // RWA gate: minting to a non-compliant address is forbidden.
        ensure_can_hold(&e, &to);

        receive_balance(&e, to.clone(), amount);
        TokenUtils::new(&e).events().mint(governance, to, amount);
    }

    pub fn set_metadata(e: Env, decimal: u32, name: String, symbol: String) {
        if decimal > 18 {
            panic!("Decimal must not be greater than 18");
        }
        Self::governance(&e).require_auth();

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
        let operator = Self::operator(&env);
        operator.require_auth();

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

        // Decode the payload and derive the recipient address BEFORE the gate
        // and the Client call. Decoding is a pure operation with no side
        // effects, so reordering it above `client.receive_message` is safe and
        // does not touch `transfer_hash` or the args passed to the Client.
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
        let payload_dst_address = Address::from_xdr(&env, &bytes).unwrap();

        // RWA gate: the actual mint recipient must be compliant. Strictly
        // BEFORE `client.receive_message` — a blocked receive reverts the whole
        // transaction so the Client never sets `success_execute`, keeping a
        // later legitimate retry valid (SPEC §9.1).
        ensure_can_hold(&env, &payload_dst_address);

        let _: () = env.invoke_contract(
            &client_address,
            &Symbol::new(&env, "receive_message"),
            (
                operator.clone(),
                dst_address,
                tx_id,
                src_chain_id,
                src_address,
                transfer_hash,
                payload.clone(),
            )
                .into_val(&env),
        );

        receive_balance(
            &env,
            payload_dst_address.clone(),
            message_payload.amount as i128,
        );
        TokenUtils::new(&env).events().mint(
            operator,
            payload_dst_address,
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

        // RWA gate: a non-compliant sender cannot burn tokens for a transfer.
        ensure_can_hold(&env, &from);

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
        let operator = Self::operator(&env);
        operator.require_auth();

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
                operator.clone(),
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

            // Refund re-mint is restitution of the user's own previously burnt
            // funds — intentionally NOT gated (SPEC §4.3). A frozen account
            // still cannot move the returned tokens afterwards.
            receive_balance(
                &env,
                refund_account.user.clone(),
                refund_account.amount as i128,
            );
            TokenUtils::new(&env).events().mint(
                operator,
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
        Self::governance(&env).require_auth();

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
        Self::governance(&env).require_auth();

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
        Self::governance(&env).require_auth();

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
        Self::governance(&env).require_auth();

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

        // `approve` only records an allowance; no tokens move here. The actual
        // movement is gated in `transfer_from` — `approve` is intentionally
        // NOT gated (SPEC §4.3).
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

        // RWA gate: both holders must be compliant.
        ensure_can_hold(&e, &from);
        ensure_can_hold(&e, &to);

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

        // RWA gate: only the holders `from`/`to` are checked. `spender` is an
        // operator role that never holds the token (SPEC §4.3 / CTO #2).
        ensure_can_hold(&e, &from);
        ensure_can_hold(&e, &to);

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

        // RWA gate: a frozen / non-allowlisted account cannot burn (CTO #1).
        ensure_can_hold(&e, &from);

        spend_balance(&e, from.clone(), amount);
        TokenUtils::new(&e).events().burn(from, amount);
    }

    fn burn_from(e: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();

        e.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        check_nonnegative_amount(amount);

        // RWA gate: `from` (the holder) is checked; `spender` is not (CTO #2).
        ensure_can_hold(&e, &from);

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
