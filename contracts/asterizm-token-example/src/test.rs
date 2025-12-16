#![cfg(test)]
extern crate std;

use crate::{serialize_message_payload, MessagePayload, Token, TokenClient};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation},
    xdr::{AccountId, PublicKey, ScAddress, ToXdr, Uint256},
    Address, BytesN, Env, FromVal, IntoVal, String, Symbol, TryFromVal,
};

fn create_token<'a>(e: &Env, admin: &Address) -> TokenClient<'a> {
    let token_contract = e.register(
        Token,
        (
            admin,
            7_u32,
            String::from_val(e, &"name"),
            String::from_val(e, &"symbol"),
        ),
    );
    TokenClient::new(e, &token_contract)
}

#[test]
fn test_token() {
    let e = Env::default();
    e.mock_all_auths();

    let admin1 = Address::generate(&e);
    let admin2 = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let user3 = Address::generate(&e);
    let token = create_token(&e, &admin1);

    token.mint(&user1, &1000);
    assert_eq!(
        e.auths(),
        std::vec![(
            admin1.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("mint"),
                    (&user1, 1000_i128).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.balance(&user1), 1000);

    token.approve(&user2, &user3, &500, &200);
    assert_eq!(
        e.auths(),
        std::vec![(
            user2.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("approve"),
                    (&user2, &user3, 500_i128, 200_u32).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.allowance(&user2, &user3), 500);

    token.transfer(&user1, &user2, &600);
    assert_eq!(
        e.auths(),
        std::vec![(
            user1.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("transfer"),
                    (&user1, &user2, 600_i128).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.balance(&user1), 400);
    assert_eq!(token.balance(&user2), 600);

    token.transfer_from(&user3, &user2, &user1, &400);
    assert_eq!(
        e.auths(),
        std::vec![(
            user3.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&e, "transfer_from"),
                    (&user3, &user2, &user1, 400_i128).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.balance(&user1), 800);
    assert_eq!(token.balance(&user2), 200);

    token.transfer(&user1, &user3, &300);
    assert_eq!(token.balance(&user1), 500);
    assert_eq!(token.balance(&user3), 300);

    token.set_admin(&admin2);
    assert_eq!(
        e.auths(),
        std::vec![(
            admin1.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("set_admin"),
                    (&admin2,).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );

    // Increase to 500
    token.approve(&user2, &user3, &500, &200);
    assert_eq!(token.allowance(&user2, &user3), 500);
    token.approve(&user2, &user3, &0, &200);
    assert_eq!(
        e.auths(),
        std::vec![(
            user2.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("approve"),
                    (&user2, &user3, 0_i128, 200_u32).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.allowance(&user2, &user3), 0);
}

#[test]
fn test_token_burn() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &admin);

    token.mint(&user1, &1000);
    assert_eq!(token.balance(&user1), 1000);

    token.approve(&user1, &user2, &500, &200);
    assert_eq!(token.allowance(&user1, &user2), 500);

    token.burn_from(&user2, &user1, &500);
    assert_eq!(
        e.auths(),
        std::vec![(
            user2.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("burn_from"),
                    (&user2, &user1, 500_i128).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );

    assert_eq!(token.allowance(&user1, &user2), 0);
    assert_eq!(token.balance(&user1), 500);
    assert_eq!(token.balance(&user2), 0);

    token.burn(&user1, &500);
    assert_eq!(
        e.auths(),
        std::vec![(
            user1.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    symbol_short!("burn"),
                    (&user1, 500_i128).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );

    assert_eq!(token.balance(&user1), 0);
    assert_eq!(token.balance(&user2), 0);
}

#[test]
#[should_panic(expected = "insufficient balance")]
fn transfer_insufficient_balance() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &admin);

    token.mint(&user1, &1000);
    assert_eq!(token.balance(&user1), 1000);

    token.transfer(&user1, &user2, &1001);
}

#[test]
#[should_panic(expected = "insufficient allowance")]
fn transfer_from_insufficient_allowance() {
    let e = Env::default();
    e.mock_all_auths();

    let admin = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let user3 = Address::generate(&e);
    let token = create_token(&e, &admin);

    token.mint(&user1, &1000);
    assert_eq!(token.balance(&user1), 1000);

    token.approve(&user1, &user3, &100, &200);
    assert_eq!(token.allowance(&user1, &user3), 100);

    token.transfer_from(&user3, &user1, &user2, &101);
}

#[test]
#[should_panic(expected = "Decimal must not be greater than 18")]
fn decimal_is_over_eighteen() {
    let e = Env::default();
    let admin = Address::generate(&e);
    let _ = TokenClient::new(
        &e,
        &e.register(
            Token,
            (
                admin,
                19_u32,
                String::from_val(&e, &"name"),
                String::from_val(&e, &"symbol"),
            ),
        ),
    );
}

// Mock for the AsterizmClient contract
mod mock_client {
    use crate::Error;
    use soroban_sdk::{contract, contractimpl, Address, Bytes, BytesN, Env};

    #[contract]
    pub struct AsterizmClientMock;

    #[contractimpl]
    impl AsterizmClientMock {
        pub fn create_client(
            _env: Env,
            _user_address: Address,
            _relay_owner: Address,
            _notify_result: bool,
            _disable_hash_validation: bool,
            _refund_enabled: bool,
        ) {
        }

        pub fn init_send_msg(
            env: Env,
            _user_address: Address,
            _dst_chain_id: u64,
            _payload: Bytes,
            _tx_id: u128,
        ) -> BytesN<32> {
            BytesN::from_array(&env, &[1; 32])
        }

        pub fn receive_message(
            _env: Env,
            _authorizer: Address,
            _dst_address: Address,
            _tx_id: u128,
            _src_chain_id: u64,
            _src_address: BytesN<32>,
            _transfer_hash: BytesN<32>,
            _payload: Bytes,
        ) -> Result<(), Error> {
            Ok(())
        }

        pub fn add_refund_req(
            _env: Env,
            _from: Address,
            _transfer_hash: BytesN<32>,
        ) -> Result<(), Error> {
            Ok(())
        }

        pub fn process_refund_req(
            _env: Env,
            _authorizer: Address,
            _user_address: Address,
            _transfer_hash: BytesN<32>,
            _status: bool,
        ) -> Result<(), Error> {
            Ok(())
        }

        pub fn create_trusted_addr(
            _env: Env,
            _user_address: Address,
            _chain_id: u64,
            _address: BytesN<32>,
        ) -> Result<(), Error> {
            Ok(())
        }

        pub fn remove_trusted_addr(
            _env: Env,
            _user_address: Address,
            _chain_id: u64,
        ) -> Result<(), Error> {
            Ok(())
        }

        pub fn create_sender(
            _env: Env,
            _user_address: Address,
            _address: Address,
        ) -> Result<(), Error> {
            Ok(())
        }

        pub fn remove_sender(
            _env: Env,
            _user_address: Address,
            _address: Address,
        ) -> Result<(), Error> {
            Ok(())
        }
    }
}

// Helper to set up the token and mock client
fn setup_cross_chain_test<'a>() -> (Env, Address, TokenClient<'a>, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_client = create_token(&env, &admin);

    let client_contract_id = env.register(mock_client::AsterizmClientMock, ());
    token_client.set_client(&client_contract_id);

    (env, admin, token_client, client_contract_id)
}

#[test]
fn test_initialize() {
    let (env, _, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000);

    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    let dst_chain_id = 2;
    let dst_address = BytesN::from_array(&env, &[1; 32]);

    let amount = 200_i128;
    let tx_id = 1_u128;

    assert_eq!(token.balance(&user), 1000);
    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);

    // Initial balance is 1000. Amount sent is 200. Fee is 50.
    // The user's balance is reduced by the `amount` (burned).
    // The fee is transferred from the user to the `client_address` set in `CoinClient`,
    // which in this implementation is the user's own address.
    // So, spend_balance(user, 50) and receive_balance(user, 50) cancel out.
    // Final balance should be 1000 - 200 = 800.
    assert_eq!(token.balance(&user), 750);
}

#[test]
fn test_send_and_receive_message() {
    let (env, admin, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user_from = Address::generate(&env);

    let bytes_dest = [1; 32];
    let dst_address = BytesN::from_array(&env, &bytes_dest);
    let user_to = Address::try_from_val(
        &env,
        &ScAddress::Account(AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(
            bytes_dest,
        )))),
    )
    .unwrap();

    let relay_owner = Address::generate(&env);

    token.mint(&user_from, &1000);

    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    let dst_chain_id = 2;
    let amount = 200_i128;
    let tx_id = 1_u128;

    assert_eq!(token.balance(&user_from), 1000);
    assert_eq!(token.balance(&user_to), 0);

    token.send_message(&user_from, &dst_chain_id, &dst_address, &amount, &tx_id);

    assert_eq!(
        env.auths(),
        std::vec![(
            user_from.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "send_message"),
                    (&user_from, &dst_chain_id, &dst_address, amount, tx_id).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.balance(&user_from), 750);

    let message_payload = MessagePayload {
        dst_address: dst_address.clone(),
        amount: amount as u64,
        tx_id,
    };
    let message_payload = serialize_message_payload(&env, message_payload);

    let src_chain_id = 1;
    let xdr = Address::generate(&env).clone().to_xdr(&env);
    let src_address = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();

    let transfer_hash = BytesN::from_array(&env, &[1; 32]);

    token.receive_message(
        &user_to,
        &tx_id,
        &src_chain_id,
        &src_address,
        &transfer_hash,
        &message_payload,
    );

    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "receive_message"),
                    (
                        &user_to,
                        tx_id,
                        src_chain_id,
                        src_address,
                        transfer_hash,
                        message_payload
                    )
                        .into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );

    assert_eq!(token.balance(&user_to), 200);
}

#[test]
fn test_refund_flow() {
    let (env, admin, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000);

    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    let dst_chain_id = 2;

    let bytes_dest = [1; 32];
    let dst_address = BytesN::from_array(&env, &bytes_dest);

    let amount = 200_i128;
    let tx_id = 1_u128;

    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);
    assert_eq!(token.balance(&user), 750);

    let transfer_hash = BytesN::from_array(&env, &[1; 32]);

    token.add_refund_request(&user, &transfer_hash);
    assert_eq!(
        env.auths(),
        std::vec![(
            user.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "add_refund_request"),
                    (&user, &transfer_hash).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );

    token.process_refund_request(&transfer_hash, &true);
    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "process_refund_request"),
                    (&transfer_hash, &true).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );

    // Balance after send: 800.
    // Refund amount: 200. Refund fee: 10.
    // After refund, user's balance is credited with 200 (mint) and debited 10 (fee).
    // Final balance: 750 + 200 - 10 = 940.
    assert_eq!(token.balance(&user), 940);
    assert_eq!(token.balance(&fee_receiver_address), 60);
}

#[test]
fn test_refund_flow_failed() {
    let (env, _, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000);

    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    let dst_chain_id = 2;

    let bytes_dest = [1; 32];
    let dst_address = BytesN::from_array(&env, &bytes_dest);

    let amount = 200_i128;
    let tx_id = 1_u128;

    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);
    assert_eq!(token.balance(&user), 750);
    assert_eq!(token.balance(&fee_receiver_address), 50);

    let transfer_hash = BytesN::from_array(&token.env, &[1; 32]);
    token.add_refund_request(&user, &transfer_hash);

    token.process_refund_request(&transfer_hash, &false);

    // If status is false, no minting or fee transfer occurs.
    assert_eq!(token.balance(&user), 750);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")] // Unauthorized
fn test_add_refund_unauthorized() {
    let (env, _, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let another_user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000);
    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    let dst_chain_id = 2;

    let bytes_dest = [1; 32];
    let dst_address = BytesN::from_array(&env, &bytes_dest);

    let amount = 200_i128;
    let tx_id = 1_u128;

    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);

    let transfer_hash = BytesN::from_array(&token.env, &[1; 32]);

    // Another user (who did not initiate the transfer) tries to request a refund.
    token.add_refund_request(&another_user, &transfer_hash);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")] // RefundRequestNotFound
fn test_add_refund_not_found() {
    let (env, _, token, _) = setup_cross_chain_test();
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000);
    token.initialize(&user, &relay_owner, &true, &false, &true, &50, &10);

    let non_existent_hash = BytesN::from_array(&token.env, &[9; 32]);

    token.add_refund_request(&user, &non_existent_hash);
}

#[test]
fn test_create_trusted_addr() {
    let (env, admin, token, _) = setup_cross_chain_test();
    let chain_id = 1_u64;
    let trusted_address = Address::generate(&env);
    let trusted_address_bytes32 = trusted_address
        .to_xdr(&env)
        .slice(0..32)
        .try_into()
        .unwrap();

    token.create_trusted_addr(&chain_id, &trusted_address_bytes32);

    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "create_trusted_addr"),
                    (chain_id, trusted_address_bytes32).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
}

#[test]
fn test_remove_trusted_addr() {
    let (env, admin, token, _) = setup_cross_chain_test();
    let chain_id = 1_u64;

    token.remove_trusted_addr(&chain_id);

    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "remove_trusted_addr"),
                    (chain_id,).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
}

#[test]
fn test_create_sender() {
    let (env, admin, token, _) = setup_cross_chain_test();
    let sender_address = Address::generate(&env);

    token.create_sender(&sender_address);

    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "create_sender"),
                    (sender_address,).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
}

#[test]
fn test_remove_sender() {
    let (env, admin, token, _) = setup_cross_chain_test();
    let sender_address = Address::generate(&env);

    token.remove_sender(&sender_address);

    assert_eq!(
        env.auths(),
        std::vec![(
            admin.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&env, "remove_sender"),
                    (sender_address,).into_val(&env)
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
}
