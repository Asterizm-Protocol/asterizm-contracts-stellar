#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events as _},
    xdr::ToXdr,
    Address, BytesN, Env, Symbol,
};

mod mock {
    use super::*;
    #[contract]
    pub struct InitializerMock;
    #[contractimpl]
    impl InitializerMock {
        pub fn init_transfer(
            _env: Env,
            _authorizer: Address,
            _dst_address: Address,
            _src_address: BytesN<32>,
            _src_chain_id: u64,
            _tx_id: u128,
            _transfer_hash: BytesN<32>,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
}

fn setup_test<'a>() -> (
    Env,
    Address,
    AsterizmRelayerClient<'a>,
    Address,
    Address,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let manager = Address::generate(&env);
    let system_relayer_owner = Address::generate(&env);

    let contract_id = env.register(AsterizmRelayer, (&admin,));
    let client = AsterizmRelayerClient::new(&env, &contract_id);

    client.initialize(&system_relayer_owner, &1, &manager, &1000);

    let initializer = env.register(mock::InitializerMock, ());

    client.set_initializer(&initializer);

    (
        env,
        contract_id,
        client,
        manager,
        system_relayer_owner,
        initializer,
    )
}

#[test]
fn test_relayer_initialize() {
    let (_, _, client, manager, system_relayer_owner, _) = setup_test();

    // Should fail if initialized again
    let result = client.try_initialize(&system_relayer_owner, &1, &manager, &1000);
    assert!(result.is_err());
}

#[test]
fn test_relayer_settings_update() {
    let (_, _, client, _, _, _) = setup_test();
    let new_manager = Address::generate(&client.env);
    client.update_settings(&new_manager, &2000);
}

#[test]
fn test_relayer_custom_relayer_management() {
    let (_, _, client, _, _, _) = setup_test();
    let new_relayer_owner = Address::generate(&client.env);

    client.create_custom_relayer(&new_relayer_owner, &500);

    let result = client.try_create_custom_relayer(&new_relayer_owner, &500);
    assert_eq!(result, Err(Ok(Error::RelayerAlreadyExists)));

    client.update_custom_relayer(&new_relayer_owner, &new_relayer_owner, &700);
}

#[test]
fn test_relayer_chain_management() {
    let (_, _, client, _, _, _) = setup_test();

    client.create_chain(&2, &Symbol::new(&client.env, "ETH"), &1);
    client.create_chain(&97, &Symbol::new(&client.env, "BSCTestnet"), &1);

    let result = client.try_create_chain(&2, &Symbol::new(&client.env, "ETH"), &1);
    assert_eq!(result, Err(Ok(Error::ChainAlreadyExists)));

    client.update_chain(&2, &4);
}

#[test]
fn test_relayer_send_message() {
    let (env, _, client, _, system_relayer_owner, initializer_addr) = setup_test();

    let src_address = Address::generate(&env);
    let dst_address = Address::generate(&env);
    let dst_address_bytes32 = dst_address.to_xdr(&env).slice(0..32).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[1; 32]);

    client.send_message(
        &initializer_addr, // authorizer
        &system_relayer_owner,
        &2, // dst_chain_id
        &src_address,
        &dst_address_bytes32,
        &123, // tx_id
        &true,
        &transfer_hash,
        &5000, // value
    );

    let events = env.events().all();
    assert!(events.len() == 2);
}

#[test]
fn test_relayer_transfer_message() {
    let (env, _, client, _, system_relayer_owner, _) = setup_test();

    let src_address = Address::generate(&env);
    let dst_address = Address::generate(&env);
    let src_address_bytes32 = src_address.to_xdr(&env).slice(0..32).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[2; 32]);

    let result = client.try_transfer_message(
        &system_relayer_owner,
        &2, // src_chain_id
        &src_address_bytes32,
        &dst_address,
        &456, // tx_id
        &transfer_hash,
    );
    assert!(result.is_ok());
}
