use soroban_sdk::{contracttype, Address, Env};

use crate::{StorageKey, BALANCE_BUMP_AMOUNT, BALANCE_LIFETIME_THRESHOLD};

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CustomRelayer {
    pub owner: Address,
    pub fee: u64,
}

impl CustomRelayer {
    pub fn load(env: &Env, owner: &Address) -> Option<Self> {
        let key = StorageKey::CustomRelayer(owner.clone());
        let relayer = env.storage().persistent().get(&key);

        if relayer.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                BALANCE_LIFETIME_THRESHOLD,
                BALANCE_BUMP_AMOUNT,
            );
        }

        relayer
    }

    pub fn save(&self, env: &Env, owner: &Address) {
        env.storage()
            .persistent()
            .set(&StorageKey::CustomRelayer(owner.clone()), self);

        env.storage().persistent().extend_ttl(
            &StorageKey::CustomRelayer(owner.clone()),
            BALANCE_LIFETIME_THRESHOLD,
            BALANCE_BUMP_AMOUNT,
        );
    }
}
