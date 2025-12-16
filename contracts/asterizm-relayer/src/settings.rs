use soroban_sdk::{contracttype, Address, Env};

use crate::StorageKey;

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
        env.storage().persistent().get(&StorageKey::Settings)
    }

    pub fn save(&self, env: &Env) {
        env.storage().persistent().set(&StorageKey::Settings, self);
    }
}
