use soroban_sdk::{contracttype, Env, Symbol};

use crate::{StorageKey, BALANCE_BUMP_AMOUNT, BALANCE_LIFETIME_THRESHOLD};

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Chain {
    pub id: u64,
    pub name: Symbol,
    pub chain_type: u32,
}

impl Chain {
    pub fn load(env: &Env, id: u64) -> Option<Self> {
        let chain = env.storage().persistent().get(&StorageKey::Chain(id));

        if chain.is_some() {
            env.storage().persistent().extend_ttl(
                &StorageKey::Chain(id),
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
        }

        chain
    }

    pub fn save(&self, env: &Env, id: u64) {
        env.storage().persistent().set(&StorageKey::Chain(id), self);

        env.storage().persistent().extend_ttl(
            &StorageKey::Chain(id),
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }
}
