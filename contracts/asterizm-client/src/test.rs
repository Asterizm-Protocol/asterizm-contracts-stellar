#![cfg(test)]

use soroban_sdk::{
    log,
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    Address, BytesN, Env, TryFromVal,
};

use super::*;

mod mock {
    use super::*;
    #[contract]
    pub struct InitializerMock;
    #[contractimpl]
    impl InitializerMock {
        pub fn send_message(
            _env: Env,
            _authorizer: Address,
            _relay_owner: Address,
            _dst_chain_id: u64,
            _src_address: Address,
            _dst_address: BytesN<32>,
            _tx_id: u128,
            _transfer_hash: BytesN<32>,
            _transfer_result_notify_flag: bool,
            _value: u64,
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
    }
}

#[test]
fn test_client_constructor_and_admin() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    assert_eq!(client.admin(), admin);

    let new_admin = Address::generate(&env);
    client.set_admin(&new_admin);
    assert_eq!(client.admin(), new_admin);
}

#[test]
#[should_panic(expected = "Unauthorized")]
fn test_client_set_admin_unauthorized() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let unauthorized_user = Address::generate(&env);
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    client
        .mock_auths(&[MockAuth {
            address: &unauthorized_user,
            invoke: &MockAuthInvoke {
                contract: &contract_id,
                fn_name: "set_admin",
                args: (&unauthorized_user,).into_val(&env),
                sub_invokes: &[],
            },
        }])
        .set_admin(&unauthorized_user);
}

#[test]
fn test_client_initialize_and_update_settings() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let manager = Address::generate(&env);
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    client.initialize(&1, &manager);

    // Test that it can't be initialized again
    let result = client.try_initialize(&2, &manager);
    assert_eq!(result, Err(Ok(Error::SettingsAlreadyExists)));

    let new_manager = Address::generate(&env);
    client.update_settings(&new_manager);
}

#[test]
fn test_client_client_management() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    client.create_client(&user, &relay_owner, &true, &false, &true);

    // Test that it can't be created again
    let result = client.try_create_client(&user, &relay_owner, &true, &false, &true);
    assert_eq!(result, Err(Ok(Error::ClientAlreadyExists)));

    let new_relay_owner = Address::generate(&env);
    client.update_client(&user, &new_relay_owner, &false, &true, &false);
}

#[test]
fn test_client_trusted_address_management() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let trusted_addr = Address::generate(&env)
        .to_xdr(&env)
        .slice(0..32)
        .try_into()
        .unwrap();
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    client.create_trusted_addr(&user, &1, &trusted_addr);

    // Test that it can't be created again
    let result = client.try_create_trusted_addr(&user, &1, &trusted_addr);
    assert_eq!(result, Err(Ok(Error::TrustedAddressAlreadyExists)));

    client.remove_trusted_addr(&user, &1);
}

#[test]
fn test_client_sender_management() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let sender_addr = Address::generate(&env);
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    client.create_sender(&user, &sender_addr);

    // Test that it can't be created again
    let result = client.try_create_sender(&user, &sender_addr);
    assert_eq!(result, Err(Ok(Error::SenderAlreadyExists)));

    client.remove_sender(&user, &sender_addr);
}

#[test]
fn test_client_send_msg() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let relayer = env.register(mock::RelayerMock, ());
    let trusted_addr = Address::generate(&env)
        .to_xdr(&env)
        .slice(0..32)
        .try_into()
        .unwrap();
    let mock_initializer_id = env.register(mock::InitializerMock, ());

    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    let local_chain_id = 1;
    client.initialize(&local_chain_id, &Address::generate(&env));
    client.set_relayer(&relayer);
    client.set_initializer(&mock_initializer_id);
    client.create_client(&user, &Address::generate(&env), &false, &false, &true); // Refunds enabled
    client.create_sender(&user, &user);
    let dst_chain_id = 2;
    client.create_trusted_addr(&user, &dst_chain_id, &trusted_addr);

    let tx_id = 123;

    let payload = soroban_sdk::Bytes::new(&env);

    let xdr = user.clone().to_xdr(&env);
    let user_bytes32 = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();

    let message = (
        local_chain_id,
        user_bytes32,
        dst_chain_id,
        trusted_addr.clone(),
        tx_id,
        payload.clone(),
    );

    let buffer = serialize_init_message_eth(&env, message);
    let transfer_hash = env.crypto().sha256(&buffer);

    client.init_send_msg(&user, &2, &payload, &tx_id);

    client.send_message(
        &user,
        &user,
        &dst_chain_id,
        &tx_id,
        &transfer_hash.to_bytes(),
        &100,
    );
}

#[test]
fn test_client_refund_logic() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    let relayer = env.register(mock::RelayerMock, ());
    let xdr = Address::generate(&env).to_xdr(&env);
    let trusted_addr = xdr.slice(8..32 + 8).try_into().unwrap();
    let mock_initializer_id = env.register(mock::InitializerMock, ());

    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    let local_chain_id = 1;
    client.initialize(&local_chain_id, &Address::generate(&env));
    client.set_relayer(&relayer);
    client.set_initializer(&mock_initializer_id);
    client.create_client(&user, &Address::generate(&env), &false, &false, &true); // Refunds enabled
    client.create_sender(&user, &user);
    let dst_chain_id = 2;
    client.create_trusted_addr(&user, &dst_chain_id, &trusted_addr);

    let tx_id = 123;

    let payload = soroban_sdk::Bytes::new(&env);
    let xdr = user.clone().to_xdr(&env);
    let user_bytes32 = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();

    let message = (
        local_chain_id,
        user_bytes32,
        dst_chain_id,
        trusted_addr.clone(),
        tx_id,
        payload.clone(),
    );

    let buffer = serialize_init_message_eth(&env, message);
    let transfer_hash = env.crypto().sha256(&buffer);

    client.init_send_msg(&user, &2, &payload, &tx_id);
    client.add_refund_req(&user, &transfer_hash.to_bytes());
    client.process_refund_req(&user, &user, &transfer_hash.to_bytes(), &true); // true for success
}

#[test]
fn test_client_receive_logic() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let dst_address = Address::generate(&env);
    let src_address = Address::generate(&env);
    let relayer = env.register(mock::RelayerMock, ());
    let mock_initializer_id = env.register(mock::InitializerMock, ());

    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    let local_chain_id = 2;
    client.initialize(&local_chain_id, &Address::generate(&env)); // local chain_id = 2
    client.set_relayer(&relayer);
    client.set_initializer(&mock_initializer_id);
    client.create_client(&dst_address, &dst_address, &false, &false, &false);
    let src_chain_id = 1;
    let trusted_addr = src_address
        .clone()
        .to_xdr(&env)
        .slice(0..32)
        .try_into()
        .unwrap();
    client.create_trusted_addr(&dst_address, &src_chain_id, &trusted_addr); // src_chain_id = 1
    client.create_sender(&dst_address, &dst_address);

    let tx_id = 123;
    let payload = soroban_sdk::Bytes::new(&env);

    let src_address_bytes32 = src_address
        .clone()
        .to_xdr(&env)
        .slice(0..32)
        .try_into()
        .unwrap();
    let xdr = dst_address.clone().to_xdr(&env);
    let dst_address_bytes32 = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();

    let message = (
        src_chain_id,
        src_address_bytes32,
        local_chain_id,
        dst_address_bytes32,
        tx_id,
        payload.clone(),
    );
    let buffer = serialize_init_message_eth(&env, message);
    let transfer_hash = env.crypto().sha256(&buffer);
    client.init_receive_message(
        &mock_initializer_id,
        &dst_address,
        &trusted_addr,
        &src_chain_id,
        &tx_id,
        &transfer_hash.to_bytes(),
    );

    client.receive_message(
        &dst_address,
        &dst_address,
        &tx_id,
        &src_chain_id,
        &trusted_addr,
        &transfer_hash.to_bytes(),
        &payload,
    );
}

#[test]
fn test_get_serialized_init_message_hash() {
    let env = Env::default();

    let admin = Address::generate(&env);
    let contract_id = env.register(AsterizmClient, (&admin,));
    let client = AsterizmClientClient::new(&env, &contract_id);

    // Test data

    // {
    // "0": "uint64: 70001",
    // "1": "uint256: 67613495683361951091928131505209900820710127543395202509195468680863486084028",
    // "2": "uint64: 97",
    // "3": "uint256: 897958153758843648675310391740245532569400699941",
    // "4": "uint256: 6",
    // "5": "bytes: 0x0000000000000000000000009f3e4bcac4fe2f444648c024e6e75360cd41c544000000000000000000000000000000000000000000000000000000003b9aca000000000000000000000000000000000000000000000000000000000000000006",
    // "6": "bytes32: 0x8db99c9ad1fbcb688e4cc8c65e22bf566ebca7d58f17c9f9bc63dd392dac3440"
    // }

    // 0000000000011171
    // 957be1e4950049bf1652ac175950879df88a9f63329eb943450e8bb6046883bc
    // 0000000000000061
    // 0000000000000000000000009d49d6128bbb79131a58707ba70fa631bd5aec25
    // 0000000000000000000000000000000000000000000000000000000000000006
    // 0000000000000000000000009f3e4bcac4fe2f444648c024e6e75360cd41c544
    // 000000000000000000000000000000000000000000000000000000003b9aca00
    // 0000000000000000000000000000000000000000000000000000000000000006

    let src_chain_id = 70001u64;

    let src_address_bytes = [
        0x95, 0x7B, 0xE1, 0xE4, 0x95, 0x00, 0x49, 0xBF, 0x16, 0x52, 0xAC, 0x17, 0x59, 0x50, 0x87,
        0x9D, 0xF8, 0x8A, 0x9F, 0x63, 0x32, 0x9E, 0xB9, 0x43, 0x45, 0x0E, 0x8B, 0xB6, 0x04, 0x68,
        0x83, 0xBC,
    ];
    let src_address = BytesN::from_array(&env, &src_address_bytes);

    let dst_chain_id = 97u64;
    let dst_address_bytes = [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x9d, 0x49, 0xd6,
        0x12, 0x8b, 0xbb, 0x79, 0x13, 0x1a, 0x58, 0x70, 0x7b, 0xa7, 0x0f, 0xa6, 0x31, 0xbd, 0x5a,
        0xec, 0x25,
    ];
    let dst_address = BytesN::from_array(&env, &dst_address_bytes);

    let tx_id = 6u128;

    let payload_hex = [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x9f, 0x3e, 0x4b,
        0xca, 0xc4, 0xfe, 0x2f, 0x44, 0x46, 0x48, 0xc0, 0x24, 0xe6, 0xe7, 0x53, 0x60, 0xcd, 0x41,
        0xc5, 0x44, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x3b, 0x9a, 0xca, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x06,
    ];
    let payload = soroban_sdk::Bytes::from_array(&env, &payload_hex);

    // Test with token_type 4 (should also use SHA256)
    let result_sha256_4 = client.get_serialized_init_message_hash(
        &src_chain_id,
        &src_address,
        &dst_chain_id,
        &dst_address,
        &tx_id,
        &payload,
        &4u32,
    );
    log!(&env, "transfer_hash: {}", result_sha256_4);
    let result_sha256_4 = BytesN::try_from_val(&env, &result_sha256_4).unwrap();

    let expected_hash_bytes = [
        0x8d, 0xb9, 0x9c, 0x9a, 0xd1, 0xfb, 0xcb, 0x68, 0x8e, 0x4c, 0xc8, 0xc6, 0x5e, 0x22, 0xbf,
        0x56, 0x6e, 0xbc, 0xa7, 0xd5, 0x8f, 0x17, 0xc9, 0xf9, 0xbc, 0x63, 0xdd, 0x39, 0x2d, 0xac,
        0x34, 0x40,
    ];

    let expected = BytesN::from_array(&env, &expected_hash_bytes);
    assert_eq!(result_sha256_4, expected);
}
