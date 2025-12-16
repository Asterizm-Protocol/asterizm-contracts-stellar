use soroban_sdk::{contracttype, Address, Env};

use crate::StorageKey;

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CustomRelayer {
    pub owner: Address,
    pub fee: u64,
}

impl CustomRelayer {
    pub fn load(env: &Env, owner: &Address) -> Option<Self> {
        env.storage()
            .persistent()
            .get(&StorageKey::CustomRelayer(owner.clone()))
    }

    pub fn save(&self, env: &Env, owner: &Address) {
        env.storage()
            .persistent()
            .set(&StorageKey::CustomRelayer(owner.clone()), self);
    }
}
