use soroban_sdk::{contracttype, Address, Env};

use crate::{StorageKey, BALANCE_BUMP_AMOUNT, BALANCE_LIFETIME_THRESHOLD};

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Settings {
    pub manager: Address,
    pub system_relayer_owner: Address,
    pub local_chain_id: u64,
    pub system_fee: u64,
}

impl Settings {
    pub fn load(env: &Env) -> Option<Self> {
        let settings = env.storage().persistent().get(&StorageKey::Settings);

        if settings.is_some() {
            env.storage().persistent().extend_ttl(
                &StorageKey::Settings,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
        }
        settings
    }

    pub fn save(&self, env: &Env) {
        env.storage().persistent().set(&StorageKey::Settings, self);

        env.storage().persistent().extend_ttl(
            &StorageKey::Settings,
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }
}
