#![no_std]
use alloy_sol_types::{sol, SolValue};
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contracterror, contractimpl, contracttype,
    crypto::Hash,
    vec,
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Symbol, Val,
};

#[derive(Clone)]
#[contracttype]
pub enum StorageKey {
    Admin,
    Settings,
    Initializer,
    Relayer,
    Client(Address),
    TrustedAddress(Address, u64),
    Sender(Address, Address),
    OutgoingTransfer(Address, BytesN<32>),
    IncomingTransfer(Address, BytesN<32>),
    Refund(Address, BytesN<32>),
}

pub(crate) const DAY_IN_LEDGERS: u32 = 17280;
pub(crate) const INSTANCE_BUMP_AMOUNT: u32 = 7 * DAY_IN_LEDGERS;
pub(crate) const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

pub(crate) const BALANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
pub(crate) const BALANCE_LIFETIME_THRESHOLD: u32 = BALANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[derive(Clone)]
#[contracttype]
pub struct ClientProgramSettings {
    pub manager: Address,
    pub local_chain_id: u64,
}

#[derive(Clone)]
#[contracttype]
pub struct ClientAccount {
    pub user_address: Address,
    pub relay_owner: Address,
    pub notify_transfer_sending_result: bool,
    pub disable_hash_validation: bool,
    pub refund_enabled: bool,
    pub tx_id: u128,
}

#[derive(Clone)]
#[contracttype]
pub struct ClientTrustedAddress {
    pub user_address: Address,
    pub address: BytesN<32>,
    pub chain_id: u64,
}

#[derive(Clone)]
#[contracttype]
pub struct ClientSender {
    pub user_address: Address,
    pub address: Address,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[contracttype]
pub enum RefundStatus {
    Pending,
    Canceled,
    Success,
}

impl Default for RefundStatus {
    fn default() -> Self {
        RefundStatus::Pending
    }
}

#[derive(Clone)]
#[contracttype]
pub struct RefundAccount {
    pub status: RefundStatus,
}

#[derive(Clone, Default)]
#[contracttype]
pub struct TransferAccount {
    pub success_receive: bool,
    pub success_execute: bool,
    pub refunded: bool,
}

#[contracterror]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u32)]
pub enum Error {
    NoSettings = 1,
    SettingsAlreadyExists = 2,
    TrustedAddressAlreadyExists = 3,
    ClientAlreadyExists = 4,
    SenderAlreadyExists = 5,
    TransferAlreadyExists = 6,
    Unauthorized = 7,
    MessgeAlreadyExists = 8,
    MessgeCanNotBeResent = 9,
    MessageAlreadyExists = 10,
    RefundsNotEnabled = 11,
    RefundRequestAlreadyProcessed = 12,
    TransferNotEligibleForRefund = 13,
    RefundRequestAlreadyExists = 14,
    InvalidTransferHash = 15,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitiateTransferEvent {
    pub dst_chain_id: u64,
    pub trusted_address: BytesN<32>,
    pub id: u128,
    pub transfer_hash: BytesN<32>,
    pub payload: Bytes,
    pub user_address: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferSendingResultEvent {
    pub dst_address: Address,
    pub transfer_hash: BytesN<32>,
    pub status_code: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InitializeEvent {
    pub manager: Address,
    pub local_chain_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateSettingsEvent {
    pub manager: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewClientEvent {
    pub user_address: Address,
    pub relay_owner: Address,
    pub notify_transfer_sending_result: bool,
    pub disable_hash_validation: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateClientEvent {
    pub user_address: Address,
    pub relay_owner: Address,
    pub notify_transfer_sending_result: bool,
    pub disable_hash_validation: bool,
    pub refund_enabled: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewTrustedAddressEvent {
    pub address: BytesN<32>,
    pub user_address: Address,
    pub chain_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoveTrustedAddressEvent {
    pub user_address: Address,
    pub chain_id: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewSenderEvent {
    pub address: Address,
    pub user_address: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoveSenderEvent {
    pub address: Address,
    pub user_address: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddRefundEvent {
    pub transfer_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PayloadReceiveEvent {
    pub src_chain_id: u64,
    pub src_address: BytesN<32>,
    pub tx_id: u128,
    pub transfer_hash: BytesN<32>,
}

sol! {
    struct InitMessageEth {
        uint64 src_chain_id;
        uint256 src_address;
        uint64 dst_chain_id;
        uint256 dst_address;
        uint256 tx_id;
        bytes payload;
    }
}

#[contract]
pub struct AsterizmClient;

#[contractimpl]
impl AsterizmClient {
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

    pub fn initialize(env: Env, local_chain_id: u64, manager: Address) -> Result<(), Error> {
        Self::admin(env.clone()).require_auth();

        if env.storage().persistent().has(&StorageKey::Settings) {
            return Err(Error::SettingsAlreadyExists);
        }

        let settings = ClientProgramSettings {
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
        env.events().publish(
            (Symbol::new(&env, "initialize"),),
            InitializeEvent {
                manager: settings.manager,
                local_chain_id: settings.local_chain_id,
            },
        );

        Ok(())
    }

    pub fn update_settings(env: Env, manager: Address) {
        let mut settings: ClientProgramSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .unwrap();
        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        settings.manager.require_auth();
        settings.manager = manager;
        env.storage()
            .persistent()
            .set(&StorageKey::Settings, &settings);
        env.events().publish(
            (Symbol::new(&env, "update_settings"),),
            UpdateSettingsEvent {
                manager: settings.manager,
            },
        );
    }

    pub fn create_client(
        env: Env,
        user_address: Address,
        relay_owner: Address,
        notify_transfer_sending_result: bool,
        disable_hash_validation: bool,
        refund_enabled: bool,
    ) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = StorageKey::Client(user_address.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::ClientAlreadyExists);
        }

        let client_account = ClientAccount {
            user_address: user_address.clone(),
            relay_owner,
            notify_transfer_sending_result,
            disable_hash_validation,
            refund_enabled,
            tx_id: 0,
        };
        env.storage().persistent().set(&key, &client_account);
        env.storage().persistent().extend_ttl(
            &key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        env.events().publish(
            (Symbol::new(&env, "new_client"),),
            NewClientEvent {
                user_address,
                relay_owner: client_account.relay_owner,
                notify_transfer_sending_result: client_account.notify_transfer_sending_result,
                disable_hash_validation: client_account.disable_hash_validation,
            },
        );
        Ok(())
    }

    /// Updates an existing client account.
    pub fn update_client(
        env: Env,
        user_address: Address,
        relay_owner: Address,
        notify_transfer_sending_result: bool,
        disable_hash_validation: bool,
        refund_enabled: bool,
    ) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = StorageKey::Client(user_address.clone());
        let mut client_account: ClientAccount = env.storage().persistent().get(&key).unwrap();
        client_account.relay_owner = relay_owner;
        client_account.notify_transfer_sending_result = notify_transfer_sending_result;
        client_account.disable_hash_validation = disable_hash_validation;
        client_account.refund_enabled = refund_enabled;
        env.storage().persistent().set(&key, &client_account);
        env.storage().persistent().extend_ttl(
            &key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        env.events().publish(
            (Symbol::new(&env, "upd_client"),),
            UpdateClientEvent {
                user_address,
                relay_owner: client_account.relay_owner,
                notify_transfer_sending_result: client_account.notify_transfer_sending_result,
                disable_hash_validation: client_account.disable_hash_validation,
                refund_enabled: client_account.refund_enabled,
            },
        );
        Ok(())
    }

    /// Creates a trusted address for a client.
    pub fn create_trusted_addr(
        env: Env,
        user_address: Address,
        chain_id: u64,
        address: BytesN<32>,
    ) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = StorageKey::TrustedAddress(user_address.clone(), chain_id);
        if env.storage().persistent().has(&key) {
            return Err(Error::TrustedAddressAlreadyExists);
        }

        let trusted_address = ClientTrustedAddress {
            user_address: user_address.clone(),
            address: address.clone(),
            chain_id,
        };
        env.storage().persistent().set(&key, &trusted_address);
        env.storage().persistent().extend_ttl(
            &key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        env.events().publish(
            (Symbol::new(&env, "new_t_addr"),),
            NewTrustedAddressEvent {
                address,
                user_address,
                chain_id,
            },
        );
        Ok(())
    }

    /// Removes a trusted address for a client.
    pub fn remove_trusted_addr(
        env: Env,
        user_address: Address,
        chain_id: u64,
    ) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = StorageKey::TrustedAddress(user_address.clone(), chain_id);
        env.storage().persistent().remove(&key);
        env.events().publish(
            (Symbol::new(&env, "rm_t_addr"),),
            RemoveTrustedAddressEvent {
                user_address,
                chain_id,
            },
        );
        Ok(())
    }

    /// Creates a sender for a client.
    pub fn create_sender(env: Env, user_address: Address, address: Address) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = StorageKey::Sender(user_address.clone(), address.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::SenderAlreadyExists);
        }

        let sender = ClientSender {
            user_address: user_address.clone(),
            address: address.clone(),
        };
        env.storage().persistent().set(&key, &sender);
        env.storage().persistent().extend_ttl(
            &key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        env.events().publish(
            (Symbol::new(&env, "new_sender"),),
            NewSenderEvent {
                address,
                user_address,
            },
        );
        Ok(())
    }

    /// Removes a sender for a client.
    pub fn remove_sender(env: Env, user_address: Address, address: Address) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let key = StorageKey::Sender(user_address.clone(), address.clone());
        env.storage().persistent().remove(&key);
        env.events().publish(
            (Symbol::new(&env, "rm_sender"),),
            RemoveSenderEvent {
                address,
                user_address,
            },
        );
        Ok(())
    }

    /// Initiates a message sending transfer.
    pub fn init_send_msg(
        env: Env,
        user_address: Address,
        dst_chain_id: u64,
        payload: Bytes,
        tx_id: u128,
    ) -> Result<BytesN<32>, Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let client_key = StorageKey::Client(user_address.clone());
        let mut client_account: ClientAccount =
            env.storage().persistent().get(&client_key).unwrap();
        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        client_account.tx_id += 1;

        let settings: ClientProgramSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .unwrap();
        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        let trusted_addr_key = StorageKey::TrustedAddress(user_address.clone(), dst_chain_id);
        let trusted_address: ClientTrustedAddress =
            env.storage().persistent().get(&trusted_addr_key).unwrap();
        env.storage().persistent().extend_ttl(
            &trusted_addr_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let xdr = user_address.clone().to_xdr(&env);
        let address = xdr.slice(xdr.len() - 32..xdr.len());

        let message = (
            settings.local_chain_id,
            address.try_into().unwrap(),
            dst_chain_id,
            trusted_address.address.clone(),
            tx_id,
            payload.clone(),
        );

        let buffer = serialize_init_message_eth(&env, message);

        let relay_address: Address = env
            .storage()
            .persistent()
            .get(&StorageKey::Relayer)
            .unwrap();

        let chain_type: u32 = env.invoke_contract(
            &relay_address,
            &Symbol::new(&env, "get_chain_type"),
            (dst_chain_id,).into_val(&env),
        );

        let transfer_hash = if chain_type == 1 || chain_type == 4 {
            env.crypto().sha256(&buffer)
        } else {
            build_crosschain_hash(&env, &buffer)
        };

        let outgoing_transfer_key =
            StorageKey::OutgoingTransfer(user_address.clone(), transfer_hash.clone().into());
        if env.storage().persistent().has(&outgoing_transfer_key) {
            env.storage().persistent().extend_ttl(
                &outgoing_transfer_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
            return Err(Error::TransferAlreadyExists);
        }

        let transfer_account_data = TransferAccount {
            success_receive: true,
            success_execute: false,
            refunded: false,
        };
        env.storage()
            .persistent()
            .set(&outgoing_transfer_key, &transfer_account_data);
        env.storage().persistent().extend_ttl(
            &outgoing_transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        env.storage().persistent().set(&client_key, &client_account);
        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let transfer_hash: BytesN<32> = transfer_hash.into();
        env.events().publish(
            (Symbol::new(&env, "init_send_msg"),),
            InitiateTransferEvent {
                dst_chain_id,
                trusted_address: trusted_address.address,
                id: tx_id,
                transfer_hash: transfer_hash.clone(),
                payload,
                user_address,
            },
        );
        Ok(transfer_hash)
    }

    /// Sends a message via the initializer contract.
    pub fn send_message(
        env: Env,
        authorizer: Address,
        user_address: Address,
        dst_chain_id: u64,
        tx_id: u128,
        transfer_hash: BytesN<32>,
        value: u64,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let sender_key = StorageKey::Sender(user_address.clone(), authorizer.clone());
        let _sender: ClientSender = env.storage().persistent().get(&sender_key).unwrap();
        env.storage().persistent().extend_ttl(
            &sender_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let transfer_key =
            StorageKey::OutgoingTransfer(user_address.clone(), transfer_hash.clone());
        let mut transfer_account: TransferAccount =
            env.storage().persistent().get(&transfer_key).unwrap();
        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if transfer_account.success_execute || transfer_account.refunded {
            return Err(Error::MessgeAlreadyExists);
        }

        let client_key = StorageKey::Client(user_address.clone());
        let client_account: ClientAccount = env.storage().persistent().get(&client_key).unwrap();

        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let trusted_addr_key = StorageKey::TrustedAddress(user_address.clone(), dst_chain_id);
        let trusted_address: ClientTrustedAddress =
            env.storage().persistent().get(&trusted_addr_key).unwrap();
        env.storage().persistent().extend_ttl(
            &trusted_addr_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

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
                    fn_name: Symbol::new(&env, "send_message"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        client_account.relay_owner.to_val(),
                        dst_chain_id.into_val(&env),
                        user_address.to_val(),
                        trusted_address.address.to_val(),
                        tx_id.into_val(&env),
                        transfer_hash.to_val(),
                        client_account.notify_transfer_sending_result.into_val(&env),
                        value.into_val(&env),
                    ],
                },
                sub_invocations: vec![&env],
            }),
        ]);

        let _: () = env.invoke_contract(
            &initializer,
            &Symbol::new(&env, "send_message"),
            (
                env.current_contract_address(),
                client_account.relay_owner.clone(),
                dst_chain_id,
                user_address,
                trusted_address.address,
                tx_id,
                transfer_hash,
                client_account.notify_transfer_sending_result,
                value,
            )
                .into_val(&env),
        );

        transfer_account.success_execute = true;
        env.storage()
            .persistent()
            .set(&transfer_key, &transfer_account);

        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        Ok(())
    }

    /// Resends a message via the initializer contract.
    pub fn resend_message(
        env: Env,
        authorizer: Address,
        user_address: Address,
        transfer_hash: BytesN<32>,
        value: u64,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let sender_key = StorageKey::Sender(user_address.clone(), authorizer.clone());
        let _sender: ClientSender = env.storage().persistent().get(&sender_key).unwrap();
        env.storage().persistent().extend_ttl(
            &sender_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let transfer_key =
            StorageKey::OutgoingTransfer(user_address.clone(), transfer_hash.clone());
        let transfer_account: TransferAccount =
            env.storage().persistent().get(&transfer_key).unwrap();
        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if !transfer_account.success_execute || transfer_account.refunded {
            return Err(Error::MessgeCanNotBeResent);
        }

        let client_key = StorageKey::Client(user_address.clone());
        let client_account: ClientAccount = env.storage().persistent().get(&client_key).unwrap();
        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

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
                    fn_name: Symbol::new(&env, "resend_message"),
                    args: vec![
                        &env,
                        env.current_contract_address().to_val(),
                        client_account.relay_owner.to_val(),
                        user_address.to_val(),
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
            &initializer,
            &Symbol::new(&env, "resend_message"),
            (
                env.current_contract_address(),
                client_account.relay_owner.clone(),
                user_address,
                transfer_hash,
                value,
            )
                .into_val(&env),
        );

        Ok(())
    }

    /// Adds a refund request for a failed transfer.
    pub fn add_refund_req(
        env: Env,
        user_address: Address,
        transfer_hash: BytesN<32>,
    ) -> Result<(), Error> {
        user_address.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let client_key = StorageKey::Client(user_address.clone());
        let client_account: ClientAccount = env.storage().persistent().get(&client_key).unwrap();

        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if !client_account.refund_enabled {
            return Err(Error::RefundsNotEnabled);
        }

        let transfer_key =
            StorageKey::OutgoingTransfer(user_address.clone(), transfer_hash.clone());
        let transfer_account: TransferAccount =
            env.storage().persistent().get(&transfer_key).unwrap();

        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if transfer_account.success_execute || transfer_account.refunded {
            return Err(Error::TransferNotEligibleForRefund);
        }

        let refund_key = StorageKey::Refund(user_address.clone(), transfer_hash.clone());
        if env.storage().persistent().has(&refund_key) {
            env.storage().persistent().extend_ttl(
                &refund_key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
            return Err(Error::RefundRequestAlreadyExists);
        }

        let refund_account = RefundAccount {
            status: RefundStatus::Pending,
        };
        env.storage().persistent().set(&refund_key, &refund_account);

        env.storage().persistent().extend_ttl(
            &refund_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        env.events().publish(
            (Symbol::new(&env, "add_refund"),),
            AddRefundEvent { transfer_hash },
        );
        Ok(())
    }

    /// Processes a refund request.
    pub fn process_refund_req(
        env: Env,
        authorizer: Address,
        user_address: Address,
        transfer_hash: BytesN<32>,
        status: bool,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let sender_key = StorageKey::Sender(user_address.clone(), authorizer.clone());
        let _sender: ClientSender = env.storage().persistent().get(&sender_key).unwrap();

        env.storage().persistent().extend_ttl(
            &sender_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let transfer_key =
            StorageKey::OutgoingTransfer(user_address.clone(), transfer_hash.clone());
        let mut transfer_account: TransferAccount =
            env.storage().persistent().get(&transfer_key).unwrap();

        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if transfer_account.success_execute || transfer_account.refunded {
            return Err(Error::TransferNotEligibleForRefund);
        }

        let refund_key = StorageKey::Refund(user_address.clone(), transfer_hash.clone());
        let mut refund_account: RefundAccount =
            env.storage().persistent().get(&refund_key).unwrap();

        env.storage().persistent().extend_ttl(
            &refund_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        if refund_account.status != RefundStatus::Pending {
            return Err(Error::RefundRequestAlreadyProcessed);
        }

        transfer_account.refunded = true;
        refund_account.status = if status {
            RefundStatus::Success
        } else {
            RefundStatus::Canceled
        };

        env.storage()
            .persistent()
            .set(&transfer_key, &transfer_account);

        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.storage().persistent().set(&refund_key, &refund_account);
        Ok(())
    }

    /// Confirms an incoming refund.
    pub fn confirm_incoming_refund(
        env: Env,
        authorizer: Address,
        user_address: Address,
        transfer_hash: BytesN<32>,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let sender_key = StorageKey::Sender(user_address.clone(), authorizer.clone());
        let _sender: ClientSender = env.storage().persistent().get(&sender_key).unwrap();

        env.storage().persistent().extend_ttl(
            &sender_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let client_key = StorageKey::Client(user_address.clone());
        let client_account: ClientAccount = env.storage().persistent().get(&client_key).unwrap();

        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if !client_account.refund_enabled {
            return Err(Error::RefundsNotEnabled);
        }

        let transfer_key =
            StorageKey::IncomingTransfer(user_address.clone(), transfer_hash.clone());
        let mut transfer_account: TransferAccount = if env.storage().persistent().has(&transfer_key)
        {
            env.storage().persistent().get(&transfer_key).unwrap()
        } else {
            TransferAccount::default()
        };

        transfer_account.refunded = true;
        env.storage()
            .persistent()
            .set(&transfer_key, &transfer_account);

        env.storage().persistent().extend_ttl(
            &transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        Ok(())
    }

    /// Initializes the reception of a message from the relayer.
    pub fn init_receive_message(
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

        let client_key = StorageKey::Client(dst_address.clone());
        if !env.storage().persistent().has(&client_key) {
            return Err(Error::Unauthorized);
        }

        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let incoming_transfer_key =
            StorageKey::IncomingTransfer(dst_address.clone(), transfer_hash.clone());
        let mut transfer_account: TransferAccount =
            if env.storage().persistent().has(&incoming_transfer_key) {
                env.storage()
                    .persistent()
                    .get(&incoming_transfer_key)
                    .unwrap()
            } else {
                TransferAccount::default()
            };

        transfer_account.success_receive = true;
        env.storage()
            .persistent()
            .set(&incoming_transfer_key, &transfer_account);

        env.storage().persistent().extend_ttl(
            &incoming_transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.events().publish(
            (Symbol::new(&env, "payload_recv"),),
            PayloadReceiveEvent {
                src_chain_id,
                src_address,
                tx_id,
                transfer_hash,
            },
        );
        Ok(())
    }

    /// Receives and processes an incoming message.
    pub fn receive_message(
        env: Env,
        authorizer: Address,
        dst_address: Address,
        tx_id: u128,
        src_chain_id: u64,
        src_address: BytesN<32>,
        transfer_hash: BytesN<32>,
        payload: Bytes,
    ) -> Result<(), Error> {
        authorizer.require_auth();

        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let sender_key = StorageKey::Sender(dst_address.clone(), authorizer.clone());
        let _sender: ClientSender = env.storage().persistent().get(&sender_key).unwrap();

        env.storage().persistent().extend_ttl(
            &sender_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let settings: ClientProgramSettings = env
            .storage()
            .persistent()
            .get(&StorageKey::Settings)
            .unwrap();
        let client_key = StorageKey::Client(dst_address.clone());
        let client_account: ClientAccount = env.storage().persistent().get(&client_key).unwrap();

        env.storage().persistent().extend_ttl(
            &client_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        let trusted_addr_key = StorageKey::TrustedAddress(dst_address.clone(), src_chain_id);
        let trusted_address: ClientTrustedAddress =
            env.storage().persistent().get(&trusted_addr_key).unwrap();

        env.storage().persistent().extend_ttl(
            &trusted_addr_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if trusted_address.address != src_address {
            return Err(Error::Unauthorized);
        }

        let incoming_transfer_key =
            StorageKey::IncomingTransfer(dst_address.clone(), transfer_hash.clone());
        let mut transfer_account: TransferAccount = env
            .storage()
            .persistent()
            .get(&incoming_transfer_key)
            .unwrap();

        env.storage().persistent().extend_ttl(
            &incoming_transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        if transfer_account.success_execute || transfer_account.refunded {
            return Err(Error::MessageAlreadyExists);
        }

        if !client_account.disable_hash_validation {
            let xdr = dst_address.clone().to_xdr(&env);
            let address = xdr.slice(xdr.len() - 32..xdr.len());

            let message = (
                src_chain_id,
                src_address,
                settings.local_chain_id,
                address.try_into().unwrap(),
                tx_id,
                payload,
            );
            let buffer = serialize_init_message_eth(&env, message);

            let relay_address: Address = env
                .storage()
                .persistent()
                .get(&StorageKey::Relayer)
                .unwrap();

            env.storage().persistent().extend_ttl(
                &StorageKey::Relayer,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );

            let chain_type: u32 = env.invoke_contract(
                &relay_address,
                &Symbol::new(&env, "get_chain_type"),
                (src_chain_id,).into_val(&env),
            );

            let calculated_transfer_hash = if chain_type == 1 || chain_type == 4 {
                env.crypto().sha256(&buffer)
            } else {
                build_crosschain_hash(&env, &buffer)
            };

            if calculated_transfer_hash.to_bytes() != transfer_hash {
                return Err(Error::InvalidTransferHash);
            }
        }

        transfer_account.success_execute = true;
        env.storage()
            .persistent()
            .set(&incoming_transfer_key, &transfer_account);

        env.storage().persistent().extend_ttl(
            &incoming_transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
        Ok(())
    }

    /// Handles the result of a transfer sending.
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

        let outgoing_transfer_key =
            StorageKey::OutgoingTransfer(dst_address.clone(), transfer_hash.clone().into());
        if !env.storage().persistent().has(&outgoing_transfer_key) {
            return Err(Error::InvalidTransferHash);
        }
        env.storage().persistent().extend_ttl(
            &outgoing_transfer_key,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );

        env.events().publish(
            (Symbol::new(&env, "transfer_sending_result"),),
            TransferSendingResultEvent {
                dst_address,
                transfer_hash,
                status_code,
            },
        );
        Ok(())
    }

    pub fn get_serialized_init_message_hash(
        env: Env,
        src_chain_id: u64,
        src_address: BytesN<32>,
        dst_chain_id: u64,
        dst_address: BytesN<32>,
        tx_id: u128,
        payload: Bytes,
        token_type: u32,
    ) -> Val {
        let message = (
            src_chain_id,
            src_address,
            dst_chain_id,
            dst_address,
            tx_id,
            payload,
        );
        let buffer = serialize_init_message_eth(&env, message);
        if token_type == 1 || token_type == 4 {
            env.crypto().sha256(&buffer).to_val()
        } else {
            build_crosschain_hash(&env, &buffer).to_val()
        }
    }
}

fn serialize_init_message_eth(
    env: &Env,
    message: (u64, BytesN<32>, u64, BytesN<32>, u128, Bytes),
) -> Bytes {
    let (src_chain_id, src_address, dst_chain_id, dst_address, tx_id, payload) = message;

    let dst_address = alloy_primitives::U256::from_be_bytes(dst_address.to_array());
    let tx_id = alloy_primitives::U256::from(tx_id);
    let src_address = alloy_primitives::U256::from_be_bytes(src_address.to_array());
    let payload = alloy_primitives::Bytes::from(payload.to_alloc_vec());

    let output = InitMessageEth {
        src_chain_id,
        src_address,
        dst_chain_id,
        dst_address,
        tx_id,
        payload,
    };
    let output_encoded = output.abi_encode_packed();
    Bytes::from_slice(env, &output_encoded)
}

fn build_crosschain_hash(env: &Env, packed: &Bytes) -> Hash<32> {
    let static_chunk = &packed.slice(..112);
    let mut hash = env.crypto().sha256(static_chunk);

    let payload_chunk = &packed.slice(112..);
    let payload_length = payload_chunk.len();
    let chunk_length = 127;

    let mut limit_fix = payload_length / chunk_length;
    if payload_length % chunk_length == 0 {
        limit_fix -= 1;
    }
    for i in 0..=limit_fix {
        let from = chunk_length * i;
        let to = if from + chunk_length <= payload_length {
            from + chunk_length
        } else {
            payload_length
        };

        let chunk = &payload_chunk.slice(from..to);
        let chunk_hash = env.crypto().sha256(chunk);
        let mut encoded = Bytes::new(env);
        encoded.append(&Bytes::from_array(env, &hash.to_bytes().to_array()));
        encoded.append(&Bytes::from_array(env, &chunk_hash.to_bytes().to_array()));
        hash = env.crypto().sha256(&encoded);
    }

    hash
}

mod test;
