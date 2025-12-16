use soroban_sdk::{contracttype, Env, Symbol};

use crate::StorageKey;

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Chain {
    pub id: u64,
    pub name: Symbol,
    pub chain_type: u32,
}

impl Chain {
    pub fn load(env: &Env, id: u64) -> Option<Self> {
        env.storage().persistent().get(&StorageKey::Chain(id))
    }

    pub fn save(&self, env: &Env, id: u64) {
        env.storage().persistent().set(&StorageKey::Chain(id), self);
    }
}
