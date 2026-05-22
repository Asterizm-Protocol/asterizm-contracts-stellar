#![no_std]

use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contracterror, contractimpl, contracttype, vec, Address, BytesN, Env, IntoVal,
    Symbol,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitializerSettings {
    pub is_initialized: bool,
    pub manager: Address,
    pub local_chain_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockedAccount {
    pub is_blocked: bool,
    pub chain_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageKey {
    Admin,
    Settings,
    BlockedLocal(u64, Address),
    BlockedOther(u64, BytesN<32>),
    OutgoingTransfer(Address, BytesN<32>),
    IncomingTransfer(Address, BytesN<32>),
    Client,
    Relayer,
}

pub(crate) const DAY_IN_LEDGERS: u32 = 17280;
pub(crate) const INSTANCE_BUMP_AMOUNT: u32 = 7 * DAY_IN_LEDGERS;
pub(crate) const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

pub(crate) const BALANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
pub(crate) const BALANCE_LIFETIME_THRESHOLD: u32 = BALANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[contracterror]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
pub enum Error {
    NoSettings = 1,
    DestinationAddressIsBlocked = 2,
    SourceAddressIsBlocked = 3,
    SettingsAlreadyExists = 4,
    Unauthorized = 5,
    OutgoingTransferAlreadyExists = 6,
    IncomingTransferAlreadyExists = 7,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateInitializerSettingsEvent {
    pub manager: Address,
    pub local_chain_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateInitializerSettingsEvent {
    pub manager: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockedAccountLocalEvent {
    pub chain_id: u64,
    pub user_address: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockedAccountOtherEvent {
    pub chain_id: u64,
    pub user_address: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutgoingTransferEvent {
    pub transfer_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IncomingTransferEvent {
    pub transfer_hash: BytesN<32>,
}

#[contractimpl]
impl AsterizmInitializer {
    fn emit_create_initializer_settings_event(env: &Env, manager: Address, local_chain_id: u64) {
        env.events().publish(
            (Symbol::new(&env, "create_settings"),),
            CreateInitializerSettingsEvent {
                manager,
                local_chain_id,
            },
        );
    }

    fn emit_update_initializer_settings_event(env: &Env, manager: Address) {
        env.events().publish(
            (Symbol::new(&env, "update_settings"),),
            UpdateInitializerSettingsEvent { manager },
        );
    }

    fn emit_block_account_local_event(env: &Env, chain_id: u64, user_address: Address) {
        env.events().publish(
            (Symbol::new(&env, "block_account_local"),),
            BlockedAccountLocalEvent {
                chain_id,
                user_address,
            },
        );
    }

    fn emit_block_account_other_event(env: &Env, chain_id: u64, user_address: BytesN<32>) {
        env.events().publish(
            (Symbol::new(&env, "block_account_other"),),
            BlockedAccountOtherEvent {
                chain_id,
                user_address,
            },
        );
    }

    fn emit_outgoing_event(env: &Env, transfer_hash: BytesN<32>) {
        env.events().publish(
            (Symbol::new(&env, "outgoing_transfer"),),
            OutgoingTransferEvent { transfer_hash },
        );
    }

    fn emit_incoming_event(env: &Env, transfer_hash: BytesN<32>) {
        env.events().publish(
            (Symbol::new(&env, "incoming_transfer"),),
            IncomingTransferEvent { transfer_hash },
        );
    }
}

#[contract]
pub struct AsterizmInitializer;

#[contractimpl]
impl AsterizmInitializer {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().persistent().set(&StorageKey::Admin, &admin);
    }

    pub fn upgrade(e: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = e.storage().persistent().get(&StorageKey::Admin).unwrap();
        admin.require_auth();

        e.deployer().update_current_contract_wasm(new_wasm_hash);
    }

    pub fn set_admin(env: Env, new_admin: Address) {
        Self::admin(env.clone()).require_auth();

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
    }

    pub fn admin(env: Env) -> Address {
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

    // Set trusted Relayer contract address
    pub fn set_relayer(env: Env, address: Address) {
        Self::admin(env.clone()).require_auth();
        env.storage()
            .persistent()
            .set(&StorageKey::Relayer, &address);

        env.storage().persistent().extend_ttl(
            &StorageKey::Relayer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }

    // Set trusted Client contract address
    pub fn set_client(env: Env, address: Address) {
        Self::admin(env.clone()).require_auth();

        env.storage()
            .persistent()
            .set(&StorageKey::Client, &address);

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }

    pub fn initialize(env: Env, manager: Address, local_chain_id: u64) -> Result<(), Error> {
        Self::admin(env.clone()).require_auth();

        if env.storage().persistent().has(&StorageKey::Settings) {
            return Err(Error::SettingsAlreadyExists);
        }

        let settings = InitializerSettings {
            is_initialized: true,
            manager,
            local_chain_id,
        };
        env.storage()
            .persistent()
            .set(&StorageKey::Settings, &settings);

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Self::emit_create_initializer_settings_event(
            &env,
            settings.manager,
            settings.local_chain_id,
        );

        Ok(())
    }

    pub fn update_settings(env: Env, new_manager: Address) -> Result<(), Error> {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let mut settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .ok_or(Error::NoSettings)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        settings.manager.require_auth();
        settings.manager = new_manager;
        env.storage()
            .persistent()
            .set(&StorageKey::Settings, &settings);
        Self::emit_update_initializer_settings_event(&env, settings.manager);

        Ok(())
    }

    pub fn block_account_local(
        env: Env,
        chain_id: u64,
        user_address: Address,
    ) -> Result<(), Error> {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .ok_or(Error::NoSettings)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        settings.manager.require_auth();

        let blocked_account = BlockedAccount {
            is_blocked: true,
            chain_id,
        };

        let key = StorageKey::BlockedLocal(chain_id, user_address.clone());
        env.storage().persistent().set(&key, &blocked_account);

        env.storage().persistent().extend_ttl(
            &key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Self::emit_block_account_local_event(&env, chain_id, user_address);

        Ok(())
    }

    pub fn block_account_other(
        env: Env,
        chain_id: u64,
        user_address: BytesN<32>,
    ) -> Result<(), Error> {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .ok_or(Error::NoSettings)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        settings.manager.require_auth();

        let blocked_account = BlockedAccount {
            is_blocked: true,
            chain_id,
        };

        let key = StorageKey::BlockedOther(chain_id, user_address.clone());
        env.storage().persistent().set(&key, &blocked_account);

        env.storage().persistent().extend_ttl(
            &key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Self::emit_block_account_other_event(&env, chain_id, user_address);

        Ok(())
    }

    pub fn unblock_account_local(
        env: Env,
        chain_id: u64,
        user_address: Address,
    ) -> Result<(), Error> {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .ok_or(Error::NoSettings)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        settings.manager.require_auth();

        let key = StorageKey::BlockedLocal(chain_id, user_address);
        env.storage().persistent().remove(&key);

        Ok(())
    }

    pub fn unblock_account_other(
        env: Env,
        chain_id: u64,
        user_address: BytesN<32>,
    ) -> Result<(), Error> {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .ok_or(Error::NoSettings)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        settings.manager.require_auth();

        let key = StorageKey::BlockedOther(chain_id, user_address);
        env.storage().persistent().remove(&key);

        Ok(())
    }

    pub fn send_message(
        env: Env,
        authorizer: Address,
        relay_owner: Address,
        dst_chain_id: u64,
        src_address: Address,
        dst_address: BytesN<32>,
        tx_id: u128,
        transfer_hash: BytesN<32>,
        transfer_result_notify_flag: bool,
        value: u64,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let client_addr: Address = env.storage().persistent().get(&StorageKey::Client).unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if authorizer != client_addr {
            return Err(Error::Unauthorized);
        }

        // Check if destination is blocked
        let dst_blocked_key = StorageKey::BlockedOther(dst_chain_id, dst_address.clone());
        if env.storage().persistent().has(&dst_blocked_key) {
            env.storage().persistent().extend_ttl(
                &dst_blocked_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );

            return Err(Error::DestinationAddressIsBlocked);
        }

        let settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .ok_or(Error::NoSettings)?;

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        // Check if source is blocked
        let src_blocked_key =
            StorageKey::BlockedLocal(settings.local_chain_id, src_address.clone());
        if env.storage().persistent().has(&src_blocked_key) {
            env.storage().persistent().extend_ttl(
                &src_blocked_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );

            return Err(Error::SourceAddressIsBlocked);
        }

        let relayer: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Relayer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Relayer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: relayer.clone(),
                    fn_name: Symbol::new(&env, "send_message"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        relay_owner.to_val(),
                        dst_chain_id.into_val(&env),
                        src_address.to_val(),
                        dst_address.to_val(),
                        tx_id.into_val(&env),
                        transfer_result_notify_flag.into_val(&env),
                        transfer_hash.to_val(),
                        value.into_val(&env),
                    ],
                },
                // `sub_invocations` can be used to authorize even deeper
                // calls.
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &relayer,
            &Symbol::new(&env, "send_message"),
            (
                env.current_contract_address(),
                relay_owner,
                dst_chain_id,
                src_address.clone(),
                dst_address,
                tx_id,
                transfer_result_notify_flag,
                transfer_hash.clone(),
                value,
            )
                .into_val(&env),
        );

        // Mark this transfer as initiated
        let transfer_key = StorageKey::OutgoingTransfer(src_address, transfer_hash.clone());
        if env.storage().persistent().has(&transfer_key) {
            env.storage().persistent().extend_ttl(
                &transfer_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
            return Err(Error::OutgoingTransferAlreadyExists);
        }
        env.storage().persistent().set(&transfer_key, &true);

        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Self::emit_outgoing_event(&env, transfer_hash);

        Ok(())
    }

    pub fn resend_message(
        env: Env,
        authorizer: Address,
        relay_owner: Address,
        src_address: Address,
        transfer_hash: BytesN<32>,
        value: u64,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let client_addr: Address = env.storage().persistent().get(&StorageKey::Client).unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if authorizer != client_addr {
            return Err(Error::Unauthorized);
        }

        let relayer: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Relayer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Relayer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: relayer.clone(),
                    fn_name: Symbol::new(&env, "resend_message"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        relay_owner.to_val(),
                        src_address.to_val(),
                        transfer_hash.to_val(),
                        value.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &relayer,
            &Symbol::new(&env, "resend_message"),
            (
                env.current_contract_address(),
                relay_owner,
                src_address.clone(),
                transfer_hash.clone(),
                value,
            )
                .into_val(&env),
        );

        Self::emit_outgoing_event(&env, transfer_hash);

        Ok(())
    }

    pub fn init_transfer(
        env: Env,
        authorizer: Address,
        dst_address: Address,
        src_address: BytesN<32>,
        src_chain_id: u64,
        tx_id: u128,
        transfer_hash: BytesN<32>,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let relayer_addr: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Relayer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Relayer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if authorizer != relayer_addr {
            return Err(Error::Unauthorized);
        }

        let settings: InitializerSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        // Check if destination is blocked
        let dst_blocked_key =
            StorageKey::BlockedLocal(settings.local_chain_id, dst_address.clone());
        if env.storage().persistent().has(&dst_blocked_key) {
            env.storage().persistent().extend_ttl(
                &dst_blocked_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );

            return Err(Error::DestinationAddressIsBlocked);
        }

        // Check if source is blocked
        let src_blocked_key = StorageKey::BlockedOther(src_chain_id, src_address.clone());
        if env.storage().persistent().has(&src_blocked_key) {
            env.storage().persistent().extend_ttl(
                &src_blocked_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
            return Err(Error::SourceAddressIsBlocked);
        }

        let client: Address = env.storage().persistent().get(&StorageKey::Client).unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client.clone(),
                    fn_name: Symbol::new(&env, "init_receive_message"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        dst_address.to_val(),
                        src_address.to_val(),
                        src_chain_id.into_val(&env),
                        tx_id.into_val(&env),
                        transfer_hash.to_val(),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client,
            &Symbol::new(&env, "init_receive_message"),
            (
                env.current_contract_address(),
                dst_address.clone(),
                src_address,
                src_chain_id,
                tx_id,
                transfer_hash.clone(),
            )
                .into_val(&env),
        );

        let transfer_key = StorageKey::IncomingTransfer(dst_address, transfer_hash.clone());
        if env.storage().persistent().has(&transfer_key) {
            env.storage().persistent().extend_ttl(
                &transfer_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
            return Err(Error::IncomingTransferAlreadyExists);
        }
        env.storage().persistent().set(&transfer_key, &true);
        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        Self::emit_incoming_event(&env, transfer_hash);

        Ok(())
    }

    pub fn transfer_sending_result(
        env: Env,
        authorizer: Address,
        dst_address: Address,
        transfer_hash: BytesN<32>,
        status_code: u32,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let relayer_addr: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Relayer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Relayer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if authorizer != relayer_addr {
            return Err(Error::Unauthorized);
        }

        let client: Address = env.storage().persistent().get(&StorageKey::Client).unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Client,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: client.clone(),
                    fn_name: Symbol::new(&env, "transfer_sending_result"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        dst_address.to_val(),
                        transfer_hash.to_val(),
                        status_code.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &client,
            &Symbol::new(&env, "transfer_sending_result"),
            (
                env.current_contract_address(),
                dst_address.clone(),
                transfer_hash.clone(),
                status_code,
            )
                .into_val(&env),
        );

        Ok(())
    }
}

mod test;
