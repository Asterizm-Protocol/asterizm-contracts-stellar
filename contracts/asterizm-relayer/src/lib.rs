#![no_std]
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contracterror, contractimpl, contracttype, vec,
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Symbol,
};

use crate::{chain::Chain, custom_relayer::CustomRelayer, settings::Settings};

mod chain;
mod custom_relayer;
mod settings;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageKey {
    Admin,
    Settings,
    CustomRelayer(Address),
    Chain(u64),
    Initializer,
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
    RelayerAlreadyExists = 2,
    NoCustomRelayerFound = 3,
    ChainAlreadyExists = 4,
    NoChainFound = 5,
    InsufficientFunds = 6,
    Unauthorized = 7,
    AlreadyInitialized = 8,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrSendMessageRequestDto {
    pub src_chain_id: u64,
    pub src_address: Address,
    pub dst_chain_id: u64,
    pub dst_address: BytesN<32>,
    pub tx_id: u128,
    pub transfer_result_notify_flag: bool,
    pub transfer_hash: BytesN<32>,
    pub relay_owner: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrTransferMessageRequestDto {
    pub src_chain_id: u64,
    pub src_address: Address,
    pub dst_chain_id: u64,
    pub dst_address: Address,
    pub tx_id: u128,
    pub transfer_hash: BytesN<32>,
    pub relay_owner: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SendRelayerFee {
    pub relay_account_owner: Address,
    pub fee: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SendMessageEvent {
    pub value: u64,
    pub payload: Bytes,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateCustomRelayerEvent {
    pub relay_account_owner: Address,
    pub fee: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResendFailedTransferEvent {
    pub src_address: Address,
    pub transfer_hash: BytesN<32>,
    pub value: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferSendEvent {
    pub src_chain_id: u64,
    pub src_address: BytesN<32>,
    pub dst_address: Address,
    pub transfer_hash: BytesN<32>,
}

#[contract]
pub struct AsterizmRelayer;

#[contractimpl]
impl AsterizmRelayer {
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

    // Set trusted Initializer contract address
    pub fn set_initializer(env: Env, address: Address) {
        Self::admin(env.clone()).require_auth();
        env.storage()
            .persistent()
            .set(&StorageKey::Initializer, &address);
        env.storage().persistent().extend_ttl(
            &StorageKey::Initializer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }

    pub fn initialize(
        env: Env,
        system_relayer_owner: Address,
        local_chain_id: u64,
        manager: Address,
        system_fee: u64,
    ) -> Result<(), Error> {
        Self::admin(env.clone()).require_auth();

        if env.storage().persistent().has(&StorageKey::Settings) {
            return Err(Error::AlreadyInitialized);
        }

        Settings {
            manager,
            system_relayer_owner: system_relayer_owner.clone(),
            local_chain_id,
            system_fee,
        }
        .save(&env);

        CustomRelayer {
            owner: system_relayer_owner.clone(),
            fee: 0,
        }
        .save(&env, &system_relayer_owner);

        Chain {
            id: local_chain_id,
            name: Symbol::new(&env, "Stellar"),
            chain_type: 4,
        }
        .save(&env, local_chain_id);

        Ok(())
    }

    pub fn update_settings(env: Env, manager: Address, system_fee: u64) -> Result<(), Error> {
        let mut settings = Settings::load(&env).ok_or(Error::NoSettings)?;
        settings.manager.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        settings.manager = manager;
        settings.system_fee = system_fee;
        settings.save(&env);
        Ok(())
    }

    pub fn create_custom_relayer(env: Env, owner: Address, fee: u64) -> Result<(), Error> {
        let settings = Settings::load(&env).ok_or(Error::NoSettings)?;
        settings.manager.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        if CustomRelayer::load(&env, &owner).is_some() {
            return Err(Error::RelayerAlreadyExists);
        }
        CustomRelayer {
            owner: owner.clone(),
            fee,
        }
        .save(&env, &owner);
        Ok(())
    }

    pub fn update_custom_relayer(
        env: Env,
        updater: Address,
        owner: Address,
        new_fee: u64,
    ) -> Result<(), Error> {
        updater.require_auth();
        let settings = Settings::load(&env).ok_or(Error::NoSettings)?;
        let mut custom_relayer =
            CustomRelayer::load(&env, &owner).ok_or(Error::NoCustomRelayerFound)?;
        if updater != custom_relayer.owner && updater != settings.manager {
            return Err(Error::Unauthorized);
        }

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        custom_relayer.fee = new_fee;
        custom_relayer.save(&env, &owner);

        env.events().publish(
            (Symbol::new(&env, "update_custom_relayer"),),
            UpdateCustomRelayerEvent {
                relay_account_owner: owner,
                fee: new_fee,
            },
        );

        Ok(())
    }

    pub fn create_chain(env: Env, id: u64, name: Symbol, chain_type: u32) -> Result<(), Error> {
        let settings = Settings::load(&env).ok_or(Error::NoSettings)?;
        settings.manager.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        if Chain::load(&env, id).is_some() {
            return Err(Error::ChainAlreadyExists);
        }
        Chain {
            id,
            name,
            chain_type,
        }
        .save(&env, id);
        Ok(())
    }

    pub fn update_chain(env: Env, id: u64, chain_type: u32) -> Result<(), Error> {
        let settings = Settings::load(&env).ok_or(Error::NoSettings)?;
        settings.manager.require_auth();
        let mut chain = Chain::load(&env, id).ok_or(Error::NoChainFound)?;
        chain.chain_type = chain_type;
        chain.save(&env, id);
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
        transfer_result_notify_flag: bool,
        transfer_hash: BytesN<32>,
        value: u64,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let initializer_addr: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Initializer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Initializer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if authorizer != initializer_addr {
            return Err(Error::Unauthorized);
        }

        let relayer = CustomRelayer::load(&env, &relay_owner).ok_or(Error::NoCustomRelayerFound)?;
        if value < relayer.fee {
            return Err(Error::InsufficientFunds);
        }

        let settings = Settings::load(&env).ok_or(Error::NoSettings)?;
        let local_chain_id = settings.local_chain_id;

        let dto = TrSendMessageRequestDto {
            src_chain_id: local_chain_id,
            src_address,
            dst_chain_id,
            dst_address,
            tx_id,
            transfer_hash,
            relay_owner: relay_owner.clone(),
            transfer_result_notify_flag,
        };

        let payload = dto.to_xdr(&env);

        env.events().publish(
            (Symbol::new(&env, "send_fee"),),
            SendRelayerFee {
                relay_account_owner: relay_owner,
                fee: relayer.fee,
            },
        );

        env.events().publish(
            (Symbol::new(&env, "send_message"),),
            SendMessageEvent { value, payload },
        );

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

        let initializer_addr: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Initializer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Initializer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if authorizer != initializer_addr {
            return Err(Error::Unauthorized);
        }

        let relayer = CustomRelayer::load(&env, &relay_owner).ok_or(Error::NoCustomRelayerFound)?;
        if value < relayer.fee {
            return Err(Error::InsufficientFunds);
        }

        env.events().publish(
            (Symbol::new(&env, "send_fee"),),
            SendRelayerFee {
                relay_account_owner: relay_owner,
                fee: relayer.fee,
            },
        );

        env.events().publish(
            (Symbol::new(&env, "resend_failed"),),
            ResendFailedTransferEvent {
                value,
                transfer_hash,
                src_address,
            },
        );

        Ok(())
    }

    pub fn transfer_message(
        env: Env,
        relay_owner: Address,
        src_chain_id: u64,
        src_address: BytesN<32>,
        dst_address: Address,
        tx_id: u128,
        transfer_hash: BytesN<32>,
    ) -> Result<(), Error> {
        relay_owner.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let relayer = CustomRelayer::load(&env, &relay_owner).ok_or(Error::NoCustomRelayerFound)?;
        if relayer.owner != relay_owner {
            return Err(Error::Unauthorized);
        }

        let initializer: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Initializer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Initializer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: initializer.clone(),
                    fn_name: Symbol::new(&env, "init_transfer"),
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
            &initializer,
            &Symbol::new(&env, "init_transfer"),
            (
                env.current_contract_address(),
                dst_address.clone(),
                src_address.clone(),
                src_chain_id,
                tx_id,
                transfer_hash.clone(),
            )
                .into_val(&env),
        );

        env.events().publish(
            (Symbol::new(&env, "transfer_send"),),
            TransferSendEvent {
                src_chain_id,
                src_address,
                dst_address,
                transfer_hash,
            },
        );

        Ok(())
    }

    pub fn transfer_sending_result(
        env: Env,
        relay_owner: Address,
        dst_address: Address,
        transfer_hash: BytesN<32>,
        status_code: u32,
    ) -> Result<(), Error> {
        relay_owner.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let relayer = CustomRelayer::load(&env, &relay_owner).ok_or(Error::NoCustomRelayerFound)?;
        if relayer.owner != relay_owner {
            return Err(Error::Unauthorized);
        }

        let initializer: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Initializer)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &StorageKey::Initializer,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.authorize_as_current_contract(vec![
            &env,
            InvokerContractAuthEntry::Contract(SubContractInvocation {
                context: ContractContext {
                    contract: initializer.clone(),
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

        let _ = env.invoke_contract::<()>(
            &initializer,
            &Symbol::new(&env, "transfer_sending_result"),
            vec![
                &env,
                env.current_contract_address().to_val(),
                dst_address.to_val(),
                transfer_hash.to_val(),
                status_code.into_val(&env),
            ],
        );

        Ok(())
    }

    pub fn get_chain_type(env: Env, id: u64) -> Result<u32, Error> {
        let chain = Chain::load(&env, id).ok_or(Error::NoChainFound)?;
        Ok(chain.chain_type)
    }
}

mod test;
