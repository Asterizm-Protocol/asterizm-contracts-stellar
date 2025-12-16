#![cfg(test)]

use soroban_sdk::{testutils::Address as _, xdr::ToXdr, Address, BytesN, Env};

use super::*;

mod mock {
    use super::*;
    #[contract]
    pub struct ClientMock;
    #[contractimpl]
    impl ClientMock {
        pub fn init_receive_message(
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

    #[contract]
    pub struct RelayerMock;
    #[contractimpl]
    impl RelayerMock {
        pub fn get_chain_type(_env: Env, _id: u64) -> Result<u32, Error> {
            Ok(1)
        }
        pub fn send_message(
            _env: Env,
            _authorizer: Address,
            _relay_owner: Address,
            _dst_chain_id: u64,
            _src_address: Address,
            _dst_address: BytesN<32>,
            _tx_id: u128,
            _transfer_result_notify_flag: bool,
            _transfer_hash: BytesN<32>,
            _value: u64,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
}

// Helper to set up the three contracts and link them
fn setup_environment<'a>() -> (
    Env,
    Address,
    AsterizmInitializerClient<'a>,
    Address,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let manager = Address::generate(&env);

    // Register contracts
    let initializer_id = env.register(AsterizmInitializer, (&admin,));

    let relayer_id = env.register(mock::RelayerMock, ());
    let client_id = env.register(mock::ClientMock, ());

    let initializer_client = AsterizmInitializerClient::new(&env, &initializer_id);

    // Initialize Initializer
    initializer_client.set_client(&client_id);
    initializer_client.set_relayer(&relayer_id);
    initializer_client.initialize(&manager, &1);

    (
        env,
        initializer_id,
        initializer_client,
        client_id,
        relayer_id,
    )
}

#[test]
fn test_initializer_initialize_and_settings() {
    let (env, _, initializer_client, _, _) = setup_environment();
    let new_manager = Address::generate(&env);
    initializer_client.update_settings(&new_manager);
}

#[test]
fn test_initializer_account_blocking() {
    let (env, _, initializer_client, _, _) = setup_environment();
    let user_to_block = Address::generate(&env);
    let user_to_block_bytes32 = user_to_block
        .clone()
        .to_xdr(&env)
        .slice(0..32)
        .try_into()
        .unwrap();
    let chain_id = 2u64;
    initializer_client.block_account_local(&chain_id, &user_to_block);
    initializer_client.unblock_account_local(&chain_id, &user_to_block);
    initializer_client.block_account_other(&chain_id, &user_to_block_bytes32);
    initializer_client.unblock_account_other(&chain_id, &user_to_block_bytes32);
}

#[test]
fn test_initializer_send_message_flow() {
    let (env, _, initializer_client, client_id, relayer_id) = setup_environment();

    let src_address = Address::generate(&env);
    let dst_address = Address::generate(&env);
    let dst_address_bytes32 = dst_address.to_xdr(&env).slice(0..32).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[1; 32]);

    // This call will fail deep inside the relayer contract because it's not fully initialized
    // but it proves the initializer correctly authorizes the client and calls the relayer.
    let result = initializer_client.try_send_message(
        &client_id,  // authorizer (the client contract)
        &relayer_id, // relay_owner
        &2,          // dst_chain_id
        &src_address,
        &dst_address_bytes32,
        &123, // tx_id
        &transfer_hash,
        &true,
        &5000, // value
    );
    assert!(result.is_ok());
}

#[test]
fn test_initializer_init_transfer_flow() {
    let (env, _, initializer_client, _, relayer_id) = setup_environment();

    let src_address = Address::generate(&env);
    let dst_address = Address::generate(&env);
    let src_address_bytes32 = src_address.to_xdr(&env).slice(0..32).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[2; 32]);

    // This call will fail deep inside the client contract, but it tests the initializer's logic
    let result = initializer_client.try_init_transfer(
        &relayer_id, // authorizer (the relayer contract)
        &dst_address,
        &src_address_bytes32,
        &2,   // src_chain_id
        &456, // tx_id
        &transfer_hash,
    );
    assert!(result.is_ok());
}

#[test]
fn test_initializer_blocking_logic_in_transfers() {
    let (env, _, initializer_client, client_id, relayer_id) = setup_environment();
    let src_address = Address::generate(&env);
    let dst_address = Address::generate(&env);
    let dst_address_bytes32 = dst_address.to_xdr(&env).slice(0..32).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[3; 32]);

    initializer_client.block_account_local(&1, &src_address);

    let result = initializer_client.try_send_message(
        &client_id,
        &relayer_id,
        &2,
        &src_address,
        &dst_address_bytes32,
        &123,
        &transfer_hash,
        &true,
        &5000,
    );
    assert_eq!(result, Err(Ok(Error::SourceAddressIsBlocked)));

    initializer_client.unblock_account_local(&1, &src_address);

    initializer_client.block_account_other(&2, &dst_address_bytes32);

    let result2 = initializer_client.try_send_message(
        &client_id,
        &relayer_id,
        &2,
        &src_address,
        &dst_address_bytes32,
        &123,
        &transfer_hash,
        &true,
        &5000,
    );
    assert_eq!(result2, Err(Ok(Error::DestinationAddressIsBlocked)));
}
