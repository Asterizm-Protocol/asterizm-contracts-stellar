#![cfg(test)]
extern crate std;

use crate::{serialize_message_payload, Error, MessagePayload, StorageKey, Token, TokenClient};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation, MockAuth, MockAuthInvoke},
    vec,
    xdr::{AccountId, PublicKey, ScAddress, ToXdr, Uint256},
    Address, BytesN, Env, FromVal, IntoVal, String, Symbol, TryFromVal,
};

fn create_token<'a>(e: &Env, governance: &Address, operator: &Address) -> TokenClient<'a> {
    let token_contract = e.register(
        Token,
        (
            governance,
            operator,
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

    let gov1 = Address::generate(&e);
    let gov2 = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let user3 = Address::generate(&e);
    let token = create_token(&e, &gov1, &operator);

    token.mint(&user1, &1000);
    assert_eq!(
        e.auths(),
        std::vec![(
            gov1.clone(),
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
    assert_eq!(token.allowance(&user2, &user3), 500);

    token.transfer(&user1, &user2, &600);
    assert_eq!(token.balance(&user1), 400);
    assert_eq!(token.balance(&user2), 600);

    token.transfer_from(&user3, &user2, &user1, &400);
    assert_eq!(token.balance(&user1), 800);
    assert_eq!(token.balance(&user2), 200);

    token.transfer(&user1, &user3, &300);
    assert_eq!(token.balance(&user1), 500);
    assert_eq!(token.balance(&user3), 300);

    token.set_governance(&gov2);
    assert_eq!(
        e.auths(),
        std::vec![(
            gov1.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    token.address.clone(),
                    Symbol::new(&e, "set_governance"),
                    (&gov2,).into_val(&e),
                )),
                sub_invocations: std::vec![]
            }
        )]
    );
    assert_eq!(token.governance(), gov2);

    token.approve(&user2, &user3, &500, &200);
    assert_eq!(token.allowance(&user2, &user3), 500);
    token.approve(&user2, &user3, &0, &200);
    assert_eq!(token.allowance(&user2, &user3), 0);
}

#[test]
fn test_token_burn() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000);
    assert_eq!(token.balance(&user1), 1000);

    token.approve(&user1, &user2, &500, &200);
    assert_eq!(token.allowance(&user1, &user2), 500);

    token.burn_from(&user2, &user1, &500);
    assert_eq!(token.allowance(&user1, &user2), 0);
    assert_eq!(token.balance(&user1), 500);
    assert_eq!(token.balance(&user2), 0);

    token.burn(&user1, &500);
    assert_eq!(token.balance(&user1), 0);
    assert_eq!(token.balance(&user2), 0);
}

#[test]
#[should_panic(expected = "insufficient balance")]
fn transfer_insufficient_balance() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000);
    assert_eq!(token.balance(&user1), 1000);

    token.transfer(&user1, &user2, &1001);
}

#[test]
#[should_panic(expected = "insufficient allowance")]
fn transfer_from_insufficient_allowance() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let user3 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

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
    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let _ = TokenClient::new(
        &e,
        &e.register(
            Token,
            (
                gov,
                operator,
                19_u32,
                String::from_val(&e, &"name"),
                String::from_val(&e, &"symbol"),
            ),
        ),
    );
}

// Mock for the AsterizmClient contract.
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

        // Stateful: records each executed `transfer_hash` and rejects a repeat,
        // mirroring the real Client's `MessageAlreadyExists` idempotency guard.
        pub fn receive_message(
            env: Env,
            _authorizer: Address,
            _dst_address: Address,
            _tx_id: u128,
            _src_chain_id: u64,
            _src_address: BytesN<32>,
            transfer_hash: BytesN<32>,
            _payload: Bytes,
        ) -> Result<(), Error> {
            if env.storage().persistent().has(&transfer_hash) {
                return Err(Error::Unauthorized);
            }
            env.storage().persistent().set(&transfer_hash, &true);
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

// Helper to set up the token and mock client.
fn setup_cross_chain_test<'a>() -> (Env, Address, Address, TokenClient<'a>, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let governance = Address::generate(&env);
    let operator = Address::generate(&env);
    let token_client = create_token(&env, &governance, &operator);

    let client_contract_id = env.register(mock_client::AsterizmClientMock, ());
    token_client.set_client(&client_contract_id);

    (env, governance, operator, token_client, client_contract_id)
}

#[test]
fn test_initialize() {
    let (env, _, _, token, _) = setup_cross_chain_test();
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
    assert_eq!(token.balance(&user), 750);
}

#[test]
fn test_send_and_receive_message() {
    let (env, _, operator, token, _) = setup_cross_chain_test();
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
            operator.clone(),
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
    let (env, _, operator, token, _) = setup_cross_chain_test();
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

    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);
    assert_eq!(token.balance(&user), 750);

    let transfer_hash = BytesN::from_array(&env, &[1; 32]);

    token.add_refund_request(&user, &transfer_hash);

    token.process_refund_request(&transfer_hash, &true);
    assert_eq!(
        env.auths(),
        std::vec![(
            operator.clone(),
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

    assert_eq!(token.balance(&user), 940);
    assert_eq!(token.balance(&fee_receiver_address), 60);
}

#[test]
fn test_refund_flow_failed() {
    let (env, _, _, token, _) = setup_cross_chain_test();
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

    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);
    assert_eq!(token.balance(&user), 750);
    assert_eq!(token.balance(&fee_receiver_address), 50);

    let transfer_hash = BytesN::from_array(&token.env, &[1; 32]);
    token.add_refund_request(&user, &transfer_hash);

    token.process_refund_request(&transfer_hash, &false);

    assert_eq!(token.balance(&user), 750);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")] // Unauthorized
fn test_add_refund_unauthorized() {
    let (env, _, _, token, _) = setup_cross_chain_test();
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
    let dst_address = BytesN::from_array(&env, &[1; 32]);
    let amount = 200_i128;
    let tx_id = 1_u128;

    token.send_message(&user, &dst_chain_id, &dst_address, &amount, &tx_id);

    let transfer_hash = BytesN::from_array(&token.env, &[1; 32]);
    token.add_refund_request(&another_user, &transfer_hash);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")] // RefundRequestNotFound
fn test_add_refund_not_found() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000);
    token.initialize(&user, &relay_owner, &true, &false, &true, &50, &10);

    let non_existent_hash = BytesN::from_array(&token.env, &[9; 32]);
    token.add_refund_request(&user, &non_existent_hash);
}

#[test]
fn test_create_trusted_addr() {
    let (env, governance, _, token, _) = setup_cross_chain_test();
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
            governance.clone(),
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
fn test_create_sender() {
    let (env, governance, _, token, _) = setup_cross_chain_test();
    let sender_address = Address::generate(&env);

    token.create_sender(&sender_address);

    assert_eq!(
        env.auths(),
        std::vec![(
            governance.clone(),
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

// ========================================================================
// RWA gate tests (ТЗ §8)
// ========================================================================

// --- §8.1 gate disabled — backward compatibility ------------------------

#[test]
fn test_gate_disabled_backward_compat() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    // Gate never enabled — no allowlisting needed, all operations work.
    assert_eq!(token.is_gate_active(), false);

    token.mint(&user1, &1000);
    token.transfer(&user1, &user2, &400);
    token.burn(&user2, &100);

    assert_eq!(token.balance(&user1), 600);
    assert_eq!(token.balance(&user2), 300);
}

// --- §8.2 allowlist -----------------------------------------------------

#[test]
fn test_allowlist_transfer_ok() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.add_to_allowlist(&vec![&e, user1.clone(), user2.clone()]);
    token.set_gate_active(&true);

    assert!(token.is_allowlisted(&user1));
    assert!(token.is_allowlisted(&user2));

    token.mint(&user1, &1000);
    token.transfer(&user1, &user2, &600);

    assert_eq!(token.balance(&user1), 400);
    assert_eq!(token.balance(&user2), 600);
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_transfer_to_not_allowlisted() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.add_to_allowlist(&vec![&e, user1.clone()]);
    token.set_gate_active(&true);
    token.mint(&user1, &1000);

    token.transfer(&user1, &user2, &100);
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_transfer_from_sender_not_allowlisted() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000); // gate off — user1 funded
    token.add_to_allowlist(&vec![&e, user2.clone()]);
    token.set_gate_active(&true);

    token.transfer(&user1, &user2, &100); // user1 not allowlisted
}

#[test]
fn test_transfer_from_spender_not_checked() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let spender = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000); // gate off
    // Only the holders are allowlisted; `spender` deliberately is not.
    token.add_to_allowlist(&vec![&e, user1.clone(), user2.clone()]);
    token.set_gate_active(&true);

    token.approve(&user1, &spender, &500, &200);
    token.transfer_from(&spender, &user1, &user2, &400);

    assert_eq!(token.balance(&user1), 600);
    assert_eq!(token.balance(&user2), 400);
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_mint_not_allowlisted() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.set_gate_active(&true);
    token.mint(&user1, &1000); // user1 not allowlisted
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_burn_not_allowlisted() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000); // gate off
    token.set_gate_active(&true);
    token.burn(&user1, &100); // user1 not allowlisted
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_transfer_from_holder_not_allowlisted() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let spender = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000); // gate off
    // Only the recipient is allowlisted; the holder `from` is not.
    token.add_to_allowlist(&vec![&e, user2.clone()]);
    token.set_gate_active(&true);

    token.approve(&user1, &spender, &500, &200);
    token.transfer_from(&spender, &user1, &user2, &100); // `from` not allowlisted
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_burn_from_holder_not_allowlisted() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let spender = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.mint(&user1, &1000); // gate off
    token.set_gate_active(&true); // `from` (user1) not allowlisted

    token.approve(&user1, &spender, &500, &200);
    token.burn_from(&spender, &user1, &100); // `from` not allowlisted
}

#[test]
#[should_panic(expected = "Error(Contract, #7)")] // AccountNotAllowed
fn test_transfer_after_remove_from_allowlist() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.add_to_allowlist(&vec![&e, user1.clone(), user2.clone()]);
    token.set_gate_active(&true);
    token.mint(&user1, &1000);

    token.remove_from_allowlist(&vec![&e, user2.clone()]);
    assert!(!token.is_allowlisted(&user2));

    token.transfer(&user1, &user2, &100);
}

// --- §8.3 freeze --------------------------------------------------------

#[test]
fn test_freeze_unfreeze() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.add_to_allowlist(&vec![&e, user1.clone(), user2.clone()]);
    token.set_gate_active(&true);
    token.mint(&user1, &1000);

    token.freeze(&user1);
    assert!(token.is_frozen(&user1));

    // Frozen sender cannot transfer.
    assert_eq!(
        token.try_transfer(&user1, &user2, &100),
        Err(Ok(soroban_sdk::Error::from_contract_error(8))) // AccountFrozen
    );

    token.unfreeze(&user1);
    assert!(!token.is_frozen(&user1));

    token.transfer(&user1, &user2, &100);
    assert_eq!(token.balance(&user2), 100);
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")] // AccountFrozen
fn test_transfer_to_frozen() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let user2 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.add_to_allowlist(&vec![&e, user1.clone(), user2.clone()]);
    token.set_gate_active(&true);
    token.mint(&user1, &1000);

    token.freeze(&user2);
    token.transfer(&user1, &user2, &100); // recipient frozen
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")] // AccountFrozen
fn test_burn_frozen() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user1 = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    token.add_to_allowlist(&vec![&e, user1.clone()]);
    token.set_gate_active(&true);
    token.mint(&user1, &1000);

    token.freeze(&user1);
    token.burn(&user1, &100);
}

// --- §8.2 / §8.3 send_message gate --------------------------------------

#[test]
fn test_send_message_gate() {
    let (env, gov, _, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000); // gate off
    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    token.add_to_allowlist(&vec![&env, user.clone(), fee_receiver_address.clone()]);
    token.set_gate_active(&true);
    let _ = gov;

    let dst_chain_id = 2;
    let dst_address = BytesN::from_array(&env, &[1; 32]);

    token.send_message(&user, &dst_chain_id, &dst_address, &200, &1);
    assert_eq!(token.balance(&user), 750);
}

#[test]
fn test_send_message_not_allowlisted_reverts() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000); // gate off
    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &10,
    );

    token.set_gate_active(&true); // user not allowlisted

    let dst_chain_id = 2;
    let dst_address = BytesN::from_array(&env, &[1; 32]);

    assert_eq!(
        token.try_send_message(&user, &dst_chain_id, &dst_address, &200, &1),
        Err(Ok(Error::AccountNotAllowed))
    );
    // Burn did not happen — balance intact.
    assert_eq!(token.balance(&user), 1000);
}

// --- §8.4 cross-chain receive -------------------------------------------

fn payload_for<'a>(env: &Env, amount: u64, tx_id: u128) -> (soroban_sdk::Bytes, Address) {
    let bytes_dest = [1; 32];
    let dst_address = BytesN::from_array(env, &bytes_dest);
    let user_to = Address::try_from_val(
        env,
        &ScAddress::Account(AccountId(PublicKey::PublicKeyTypeEd25519(Uint256(
            bytes_dest,
        )))),
    )
    .unwrap();
    let payload = serialize_message_payload(
        env,
        MessagePayload {
            dst_address,
            amount,
            tx_id,
        },
    );
    (payload, user_to)
}

#[test]
fn test_receive_message_allowlisted() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let (payload, user_to) = payload_for(&env, 200, 1);

    token.add_to_allowlist(&vec![&env, user_to.clone()]);
    token.set_gate_active(&true);

    let src_chain_id = 1;
    let xdr = Address::generate(&env).to_xdr(&env);
    let src_address = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[7; 32]);

    token.receive_message(
        &user_to,
        &1u128,
        &src_chain_id,
        &src_address,
        &transfer_hash,
        &payload,
    );
    assert_eq!(token.balance(&user_to), 200);
}

#[test]
fn test_receive_message_not_allowlisted_then_retry() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let (payload, user_to) = payload_for(&env, 200, 1);

    token.set_gate_active(&true); // user_to not allowlisted

    let src_chain_id = 1;
    let xdr = Address::generate(&env).to_xdr(&env);
    let src_address: BytesN<32> = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[7; 32]);

    // Blocked receive reverts atomically — no mint, Client never recorded hash.
    assert_eq!(
        token.try_receive_message(
            &user_to,
            &1u128,
            &src_chain_id,
            &src_address,
            &transfer_hash,
            &payload,
        ),
        Err(Ok(Error::AccountNotAllowed))
    );
    assert_eq!(token.balance(&user_to), 0);

    // After allowlisting, the same receive can be retried successfully.
    token.add_to_allowlist(&vec![&env, user_to.clone()]);
    token.receive_message(
        &user_to,
        &1u128,
        &src_chain_id,
        &src_address,
        &transfer_hash,
        &payload,
    );
    assert_eq!(token.balance(&user_to), 200);
}

#[test]
fn test_receive_message_idempotent() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let (payload, user_to) = payload_for(&env, 200, 1);

    token.add_to_allowlist(&vec![&env, user_to.clone()]);
    token.set_gate_active(&true);

    let src_chain_id = 1;
    let xdr = Address::generate(&env).to_xdr(&env);
    let src_address: BytesN<32> = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[7; 32]);

    token.receive_message(
        &user_to,
        &1u128,
        &src_chain_id,
        &src_address,
        &transfer_hash,
        &payload,
    );
    assert_eq!(token.balance(&user_to), 200);

    // Repeat with the same transfer_hash — Client rejects, token reverts,
    // no double mint.
    assert!(token
        .try_receive_message(
            &user_to,
            &1u128,
            &src_chain_id,
            &src_address,
            &transfer_hash,
            &payload,
        )
        .is_err());
    assert_eq!(token.balance(&user_to), 200);
}

#[test]
fn test_receive_message_to_frozen_reverts() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let (payload, user_to) = payload_for(&env, 200, 1);

    token.add_to_allowlist(&vec![&env, user_to.clone()]);
    token.set_gate_active(&true);
    token.freeze(&user_to);

    let src_chain_id = 1;
    let xdr = Address::generate(&env).to_xdr(&env);
    let src_address: BytesN<32> = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[7; 32]);

    assert_eq!(
        token.try_receive_message(
            &user_to,
            &1u128,
            &src_chain_id,
            &src_address,
            &transfer_hash,
            &payload,
        ),
        Err(Ok(Error::AccountFrozen))
    );
    assert_eq!(token.balance(&user_to), 0);
}

// --- §8.5 roles ---------------------------------------------------------

#[test]
fn test_init_roles() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    // Simulate a migrated `asterizm-token-example` instance: legacy `Admin`
    // present, RWA roles absent.
    let old_admin = Address::generate(&e);
    e.as_contract(&token.address, || {
        e.storage().instance().remove(&StorageKey::Governance);
        e.storage().instance().remove(&StorageKey::Operator);
        e.storage()
            .persistent()
            .set(&StorageKey::Admin, &old_admin);
    });

    let new_gov = Address::generate(&e);
    let new_op = Address::generate(&e);
    token.init_roles(&new_gov, &new_op);

    assert_eq!(token.governance(), new_gov);
    assert_eq!(token.operator(), new_op);

    // Second call is rejected — roles cannot be re-initialised.
    assert_eq!(
        token.try_init_roles(&new_gov, &new_op),
        Err(Ok(Error::RolesAlreadyInit))
    );
}

#[test]
fn test_init_roles_rejected_on_fresh_deploy() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    // `__constructor` already populated the roles — init_roles must refuse.
    assert_eq!(
        token.try_init_roles(&gov, &operator),
        Err(Ok(Error::RolesAlreadyInit))
    );
}

#[test]
fn test_set_governance_and_operator() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    let new_gov = Address::generate(&e);
    let new_op = Address::generate(&e);

    token.set_governance(&new_gov);
    token.set_operator(&new_op);

    assert_eq!(token.governance(), new_gov);
    assert_eq!(token.operator(), new_op);
}

#[test]
#[should_panic] // operator's auth does not satisfy a governance-only function
fn test_governance_fn_rejects_operator_auth() {
    let e = Env::default();
    let gov = Address::generate(&e);
    let operator = Address::generate(&e);

    let token = {
        e.mock_all_auths();
        create_token(&e, &gov, &operator)
    };

    // Only `operator` is allowed to sign — `set_gate_active` needs governance.
    e.mock_auths(&[MockAuth {
        address: &operator,
        invoke: &MockAuthInvoke {
            contract: &token.address,
            fn_name: "set_gate_active",
            args: (true,).into_val(&e),
            sub_invokes: &[],
        },
    }]);
    token.set_gate_active(&true);
}

#[test]
#[should_panic] // governance's auth does not satisfy an operator-only function
fn test_operator_fn_rejects_governance_auth() {
    let (env, gov, _, token, _) = setup_cross_chain_test();
    let (payload, user_to) = payload_for(&env, 200, 1);

    let src_chain_id = 1;
    let xdr = Address::generate(&env).to_xdr(&env);
    let src_address: BytesN<32> = xdr.slice(xdr.len() - 32..xdr.len()).try_into().unwrap();
    let transfer_hash = BytesN::from_array(&env, &[7; 32]);

    // Only `governance` is allowed to sign — `receive_message` needs operator.
    env.mock_auths(&[MockAuth {
        address: &gov,
        invoke: &MockAuthInvoke {
            contract: &token.address,
            fn_name: "receive_message",
            args: (
                user_to.clone(),
                1u128,
                src_chain_id,
                src_address.clone(),
                transfer_hash.clone(),
                payload.clone(),
            )
                .into_val(&env),
            sub_invokes: &[],
        },
    }]);
    token.receive_message(
        &user_to,
        &1u128,
        &src_chain_id,
        &src_address,
        &transfer_hash,
        &payload,
    );
}

// --- §8.6 refund re-mint to a frozen user -------------------------------

#[test]
fn test_refund_remint_to_frozen() {
    let (env, _, _, token, _) = setup_cross_chain_test();
    let fee_receiver_address = Address::generate(&env);
    let user = Address::generate(&env);
    let relay_owner = Address::generate(&env);

    token.mint(&user, &1000); // gate off
    token.initialize(
        &fee_receiver_address,
        &relay_owner,
        &true,
        &false,
        &true,
        &50,
        &0, // no refund fee — keep arithmetic simple
    );

    token.add_to_allowlist(&vec![&env, user.clone(), fee_receiver_address.clone()]);
    token.set_gate_active(&true);

    let dst_chain_id = 2;
    let dst_address = BytesN::from_array(&env, &[1; 32]);
    let transfer_hash = BytesN::from_array(&env, &[1; 32]);

    token.send_message(&user, &dst_chain_id, &dst_address, &200, &1);
    assert_eq!(token.balance(&user), 750);

    token.add_refund_request(&user, &transfer_hash);

    // Freeze the user, then process the refund — restitution is NOT gated.
    token.freeze(&user);
    token.process_refund_request(&transfer_hash, &true);
    assert_eq!(token.balance(&user), 950); // 750 + 200 re-minted

    // But the returned tokens cannot be moved while frozen.
    let other = Address::generate(&env);
    token.add_to_allowlist(&vec![&env, other.clone()]);
    assert_eq!(
        token.try_transfer(&user, &other, &10),
        Err(Ok(soroban_sdk::Error::from_contract_error(8))) // AccountFrozen
    );
}

// --- §8.7 upgrade storage compatibility ---------------------------------

#[test]
fn test_upgrade_storage_compat() {
    let e = Env::default();
    e.mock_all_auths();

    let gov = Address::generate(&e);
    let operator = Address::generate(&e);
    let user = Address::generate(&e);
    let token = create_token(&e, &gov, &operator);

    // Write a balance entry using the legacy storage layout — the persistent
    // `StorageKey::Balance` variant kept its position, so the new code reads it.
    e.as_contract(&token.address, || {
        e.storage()
            .persistent()
            .set(&StorageKey::Balance(user.clone()), &4242_i128);
    });

    assert_eq!(token.balance(&user), 4242);
    // New keys default cleanly: gate off, no roles probing needed.
    assert_eq!(token.is_gate_active(), false);
    assert_eq!(token.is_allowlisted(&user), false);
    assert_eq!(token.is_frozen(&user), false);
}
