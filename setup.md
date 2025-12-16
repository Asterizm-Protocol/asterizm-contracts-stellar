# Contracts

### Testnet
```bash
Relay: CAGNM7J66XFAE6CEUDOBNU5JBH2VOX7NHTK33JOTZORHRMA52RXE57JM
Initializer: CCTLOMMLI6CM6NQELPWDU7IEZ5J3OM6KQ4WTK4NW3VNRTXHWCVFV3CWE
Client: CCBNP2R7QTK6FZRSTQLHEFVSXB27DFZYBBFI6K7VYA6P5UE6CZCNPJBD
Token: CCKXXYPESUAETPYWKKWBOWKQQ6O7RCU7MMZJ5OKDIUHIXNQENCB3Z6GK
```

### Mainnet
```bash
Relay: CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T
Initializer: CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ
Client: CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4
Token: CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ
```

# Setup

## Relayer

```bash
stellar contract invoke \
  --id CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  initialize \
  --system_relayer_owner GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --local_chain_id 70000 \
  --manager GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --system_fee 0 

stellar contract invoke \
  --id CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  create_chain \
  --id 56 \
  --name Bsc \
  --chain_type 1

stellar contract invoke \
  --id CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  set_initializer \
  --address CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ

#stellar contract invoke \
#  --id CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  transfer_sending_result \
#  --relay_owner relay_owner \
#  --dst_address dst_address \
#  --transfer_hash transfer_hash \
#  --status_code status_code \

stellar contract invoke \
  --id CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  transfer_message \
  --relay_owner GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --src_chain_id 70001 \
  --src_address 957be1e4950049bf1652ac175950879df88a9f63329eb943450e8bb6046883bc \
  --dst_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --tx_id 2 \
  --transfer_hash cdb520578ef1a6a1ea6d08a8366de3edc38d118a208d4921e53ab64e6438e551

```

## Initializer

```bash
stellar contract invoke \
  --id CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  initialize \
  --manager GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --local_chain_id 70000

stellar contract invoke \
  --id CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  set_relayer \
  --address CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T

stellar contract invoke \
  --id CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  set_client \
  --address CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4

stellar contract invoke \
  --id initializer \
  --source-account alice \
  --network CustomMainnet \
  -- \
  block_account_local \
  --chain_id chain_id \
  --user_address user_address

stellar contract invoke \
  --id initializer \
  --source-account alice \
  --network CustomMainnet \
  -- \
  block_account_other \
  --chain_id chain_id \
  --user_address user_address

stellar contract invoke \
  --id initializer \
  --source-account alice \
  --network CustomMainnet \
  -- \
  unblock_account_local \
  --chain_id chain_id \
  --user_address user_address

stellar contract invoke \
  --id initializer \
  --source-account alice \
  --network CustomMainnet \
  -- \
  unblock_account_other \
  --chain_id chain_id \
  --user_address user_address

```

## Client

```bash
stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  initialize \
  --local_chain_id 70000 \
  --manager GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  set_initializer \
  --address CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  set_relayer \
  --address CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  create_client \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --relay_owner GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
#  --notify_transfer_sending_result true \
#  --disable_hash_validation false \
#  --refund_enabled true 

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  create_trusted_addr \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --chain_id 70001 \
#  --address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ
#
#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  remove_trusted_addr \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --chain_id 70001

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  create_sender \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --address GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU


#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  init_send_msg \
#  --user_address user_address \
#  --dst_chain_id dst_chain_id \
#  --payload payload \
#  --tx_id tx_id

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  send_message \
  --authorizer GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --dst_chain_id 56 \
  --tx_id 1 \
  --transfer_hash 4159dc352a0bd7aa5f5b48c30067053f22916578512a0531813d0cc316dd8d8d \
  --value 50000000

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  resend_message \
  --user_address user_address \
  --transfer_hash transfer_hash \
  --value value

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  add_refund_req \
  --user_address user_address \
  --transfer_hash transfer_hash

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  process_refund_req \
  --user_address user_address \
  --transfer_hash transfer_hash \
  --status status

stellar contract invoke \
  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  confirm_incoming_refund \
  --user_address user_address \
  --transfer_hash transfer_hash

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmProdOwner \
#  --network CustomMainnet \
#  -- \
#  receive_message \
#  --dst_address dst_address \
#  --tx_id tx_id \
#  --src_chain_id src_chain_id \
#  --src_address src_address \
#  --transfer_hash transfer_hash \
#  --payload payload

stellar contract invoke \
  --id client \
  --source-account alice \
  --network CustomMainnet \
  -- \
  get_serialized_init_message_hash \
  --src_chain_id src_chain_id \
  --src_address src_address \
  --dst_chain_id dst_chain_id \
  --dst_address dst_address \
  --tx_id tx_id \
  --payload payload \
  --token_type token_type

```

## Token

```bash
stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  set_client \
  --address CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  initialize \
  --fee_receiver_address GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --relay_owner GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --notify_transfer_sending_result true \
  --disable_hash_validation false \
  --refund_enabled true \
  --fee 0 \
  --refund_fee 0

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  create_sender \
  --address GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  create_trusted_addr \
  --chain_id 56 \
  --address 00000000000000000000000013cb819be579379b40ea0873781b0a058bd4d59b

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  remove_trusted_addr \
  --chain_id 70001

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  mint \
  --to GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --amount 1000000000000000

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  send_message \
  --from GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
  --dst_chain_id 56 \
  --dst_address 00000000000000000000000010bb279126abd92d886aa3f2a60955c28bf14926 \
  --amount 1000000000 \
  --tx_id 1

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  receive_message \
  --dst_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --tx_id 0 \
  --src_chain_id 56 \
  --src_address 00000000000000000000000013cb819be579379b40ea0873781b0a058bd4d59b \
  --transfer_hash 9A968574D38B9F46221CAFD0F0DB3C5B8AC0C9C0D91947DBC5319695504960A0 \
  --payload 0363641895D5EDF3D62F8326AD0AF5FFD697FB4C22B0602C4AAD4A7492AFDAA5000000000000000000000000000000000000000000000000000000001DCD65000000000000000000000000000000000000000000000000000000000000000000 

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  add_refund_request \
  --from from \
  --transfer_hash transfer_hash

stellar contract invoke \
  --id CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  process_refund_request \
  --user_address user_address \
  --transfer_hash transfer_hash \
  --status status

stellar contract invoke \
  --id token \
  --source-account alice \
  --network CustomMainnet \
  -- \
  create_trusted_addr \
  --chain_id chain_id \
  --address address

stellar contract invoke \
  --id token \
  --source-account alice \
  --network CustomMainnet \
  -- \
  remove_trusted_addr \
  --chain_id chain_id

stellar contract invoke \
  --id token \
  --source-account alice \
  --network CustomMainnet \
  -- \
  create_sender \
  --address address

stellar contract invoke \
  --id token \
  --source-account alice \
  --network CustomMainnet \
  -- \
  remove_sender \
  --address address

```
