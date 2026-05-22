#Contracts

###Testnet
```bash
Relay: CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU
Initializer: CABIQLTPJ773ORTVHQFQ3VR5FT64JHUA7UH55BZVMJ2LY2SOCFANQ6XM
Client: CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG
Token: CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB
```

###Mainnet
```bash
Relay: CCPUIEAPR3TVL5YJAVPYD6VJENCDSUH76ILPBXPKN5IM3H4FBTO5LF5T
Initializer: CAH4EKSLGLPO7O3QAJDO4U5Q24GCNUE6GCVWG6KDEL5GELS5HPPWPRPQ
Client: CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4
Token: CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ
LiqvidToken: CAA4SZLVEY6FQTO7GA2AIWRPBKHS2F5VXIXWE3YIOIC6A6DI6PKBIP2K
LiqvidToken2: CDIYF2ZZFABEFPDBSIOQ5IUEHVBD3YUCDJE6FRM2VJ3SANMFWL7QIJSP
```

# Setup

## Mainnet

### Relayer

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

### Initializer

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

### Client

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

### Token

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
  --amount 10000000000 \
  --tx_id 2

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



## Testnet

### Relayer

```bash
stellar contract invoke \
  --id CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  initialize \
  --system_relayer_owner GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --local_chain_id 70001 \
  --manager GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --system_fee 0 

stellar contract invoke \
  --id CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  create_chain \
  --id 97 \
  --name BscTestnet \
  --chain_type 1

stellar contract invoke \
  --id CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  set_initializer \
  --address CABIQLTPJ773ORTVHQFQ3VR5FT64JHUA7UH55BZVMJ2LY2SOCFANQ6XM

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
  --id CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  transfer_message \
  --relay_owner GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --src_chain_id 70001 \
  --src_address 957be1e4950049bf1652ac175950879df88a9f63329eb943450e8bb6046883bc \
  --dst_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --tx_id 2 \
  --transfer_hash cdb520578ef1a6a1ea6d08a8366de3edc38d118a208d4921e53ab64e6438e551

```

### Initializer

```bash
stellar contract invoke \
  --id CABIQLTPJ773ORTVHQFQ3VR5FT64JHUA7UH55BZVMJ2LY2SOCFANQ6XM \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  initialize \
  --manager GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --local_chain_id 70001

stellar contract invoke \
  --id CABIQLTPJ773ORTVHQFQ3VR5FT64JHUA7UH55BZVMJ2LY2SOCFANQ6XM \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  set_relayer \
  --address CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU

stellar contract invoke \
  --id CABIQLTPJ773ORTVHQFQ3VR5FT64JHUA7UH55BZVMJ2LY2SOCFANQ6XM \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  set_client \
  --address CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG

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

### Client

```bash
stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  initialize \
  --local_chain_id 70001 \
  --manager GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  set_initializer \
  --address CABIQLTPJ773ORTVHQFQ3VR5FT64JHUA7UH55BZVMJ2LY2SOCFANQ6XM

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  set_relayer \
  --address CAZXMLJKSRKME3BFKNHS26LLHKPRPHG7PEOYGDXEK4ZDGGTHNIIZMYFU

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmTestOwner \
#  --network testnet \
#  -- \
#  create_client \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --relay_owner GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU \
#  --notify_transfer_sending_result true \
#  --disable_hash_validation false \
#  --refund_enabled true 

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmTestOwner \
#  --network testnet \
#  -- \
#  create_trusted_addr \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --chain_id 70001 \
#  --address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ
#
#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmTestOwner \
#  --network testnet \
#  -- \
#  remove_trusted_addr \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --chain_id 70001

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmTestOwner \
#  --network testnet \
#  -- \
#  create_sender \
#  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
#  --address GABWGZAYSXK6346WF6BSNLIK6X75NF73JQRLAYBMJKWUU5ESV7NKKFAU


#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmTestOwner \
#  --network testnet \
#  -- \
#  init_send_msg \
#  --user_address user_address \
#  --dst_chain_id dst_chain_id \
#  --payload payload \
#  --tx_id tx_id

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  send_message \
  --authorizer GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --user_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --dst_chain_id 56 \
  --tx_id 1 \
  --transfer_hash 4159dc352a0bd7aa5f5b48c30067053f22916578512a0531813d0cc316dd8d8d \
  --value 50000000

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  resend_message \
  --user_address user_address \
  --transfer_hash transfer_hash \
  --value value

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  add_refund_req \
  --user_address user_address \
  --transfer_hash transfer_hash

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  process_refund_req \
  --user_address user_address \
  --transfer_hash transfer_hash \
  --status status

stellar contract invoke \
  --id CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  confirm_incoming_refund \
  --user_address user_address \
  --transfer_hash transfer_hash

#stellar contract invoke \
#  --id CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4 \
#  --source-account AsterizmTestOwner \
#  --network testnet \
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

### Token

```bash
stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  set_client \
  --address CBIVGEHHFEEVOS7GZ3DZFG2WZARGVZU2KSV7MOBSYXRUVBMDGEWNC3MG

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  initialize \
  --fee_receiver_address GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --relay_owner GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --notify_transfer_sending_result true \
  --disable_hash_validation false \
  --refund_enabled true \
  --fee 0 \
  --refund_fee 0

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  create_sender \
  --address GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  create_trusted_addr \
  --chain_id 97 \
  --address 0000000000000000000000009d49d6128bbb79131a58707ba70fa631bd5aec25

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  remove_trusted_addr \
  --chain_id 97

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  mint \
  --to GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --amount 1000000000000000

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  send_message \
  --from GCTKS7EI2LAZG7Y2JCDJPOYHUVYESM3GX6MKH2OA7F33GEC3HYGVKQ6J \
  --dst_chain_id 97 \
  --dst_address 000000000000000000000000f9e3b4ac4ceff24464840c426e7e3506dc145c44 \
  --amount 10000000000 \
  --tx_id 4

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  receive_message \
  --dst_address CBNIW2U77RJ5Y6H4GF7FFQ5XJ7NAISWFFB32RSQ7KOTC55ILUOBWLURQ \
  --tx_id 0 \
  --src_chain_id 56 \
  --src_address 00000000000000000000000013cb819be579379b40ea0873781b0a058bd4d59b \
  --transfer_hash 9A968574D38B9F46221CAFD0F0DB3C5B8AC0C9C0D91947DBC5319695504960A0 \
  --payload 0363641895D5EDF3D62F8326AD0AF5FFD697FB4C22B0602C4AAD4A7492AFDAA5000000000000000000000000000000000000000000000000000000001DCD65000000000000000000000000000000000000000000000000000000000000000000 

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  add_refund_request \
  --from from \
  --transfer_hash transfer_hash

stellar contract invoke \
  --id CAYCLU6XRTXWZRM27YUCAJQPSPVKGAXELQC67VFYU6LAB2Z3WZVB6JPB \
  --source-account AsterizmTestOwner \
  --network testnet \
  -- \
  process_refund_request \
  --user_address user_address \
  --transfer_hash transfer_hash \
  --status status

stellar contract invoke \
  --id token \
  --source-account alice \
  --network testnet \
  -- \
  create_trusted_addr \
  --chain_id chain_id \
  --address address

stellar contract invoke \
  --id token \
  --source-account alice \
  --network testnet \
  -- \
  remove_trusted_addr \
  --chain_id chain_id

stellar contract invoke \
  --id token \
  --source-account alice \
  --network testnet \
  -- \
  create_sender \
  --address address

stellar contract invoke \
  --id token \
  --source-account alice \
  --network testnet \
  -- \
  remove_sender \
  --address address

```

# RWA Token (`asterizm-rwa-example`)

`asterizm-rwa-example` is a copy of `asterizm-token-example` plus a compliance
gate: a holder allowlist, per-account freeze, and a `governance`/`operator`
role split (the legacy single `Admin` role is gone). The persistent storage
layout is byte-for-byte compatible with `asterizm-token-example`, so a deployed
instance of that contract (e.g. `LiqvidToken`) can be upgraded onto this wasm
without losing state. Artifact: `asterizm_rwa_example.wasm`.

Roles:

- `governance` — rare/privileged ops: `upgrade`, `set_client`, `initialize`,
  `mint`, `set_metadata`, `create/remove_trusted_addr`, `create/remove_sender`,
  allowlist management, freeze/unfreeze, `set_gate_active`, `set_governance`,
  `set_operator`. Recommended to be a Stellar multisig account.
- `operator` — frequent automated ops: `receive_message`,
  `process_refund_request`. This is the ClientServerGo automation key.

The gate is OFF by default (`GateActive` absent → `false`): right after a fresh
deploy or an upgrade the token behaves exactly like `asterizm-token-example`.

## Build & upgrade

```bash
# Build the wasm artifact.
stellar contract build
# -> target/wasm32v1-none/release/asterizm_rwa_example.wasm

# Upload the wasm and capture the returned wasm hash.
stellar contract upload \
  --wasm target/wasm32v1-none/release/asterizm_rwa_example.wasm \
  --source-account AsterizmProdOwner \
  --network CustomMainnet
# -> <WASM_HASH>

# Upgrade an existing token instance onto the new code.
stellar contract invoke \
  --id <TOKEN_ID> \
  --source-account AsterizmProdOwner \
  --network CustomMainnet \
  -- \
  upgrade \
  --new_wasm_hash <WASM_HASH>
```

## `LiqvidToken` mainnet migration runbook

`LiqvidToken` (`CAA4SZLVEY6FQTO7GA2AIWRPBKHS2F5VXIXWE3YIOIC6A6DI6PKBIP2K`) is a
deployed `asterizm-token-example` instance. Mainnet Client:
`CAP2XM6YGBT6Y4IMYBJOAL5NVKOOCCPWK7XFMFA3Q2UNZ7RE4X5DHFS4`.

This runbook is executed by the CTO / governance. Steps 1–6 cause **zero
downtime** (the gate stays `false`); step 7 activates the gate and must only be
run after the allowlist has been fully verified.

1. **upload + upgrade** — build `asterizm_rwa_example.wasm`, `stellar contract
   upload` it, then `upgrade --new_wasm_hash <hash>` on `LiqvidToken`. Source =
   the legacy `Admin` account. Instance state (balances, allowances, `Client`,
   `CoinClient`, refund records) is preserved; only the executable code changes.

   ```bash
   stellar contract invoke \
     --id CAA4SZLVEY6FQTO7GA2AIWRPBKHS2F5VXIXWE3YIOIC6A6DI6PKBIP2K \
     --source-account <LEGACY_ADMIN> \
     --network CustomMainnet \
     -- \
     upgrade \
     --new_wasm_hash <WASM_HASH>
   ```

2. **init_roles** — one-shot; populates `Governance`/`Operator`. Source = the
   legacy `Admin` account. The gate stays `false`.

   ```bash
   stellar contract invoke \
     --id CAA4SZLVEY6FQTO7GA2AIWRPBKHS2F5VXIXWE3YIOIC6A6DI6PKBIP2K \
     --source-account <LEGACY_ADMIN> \
     --network CustomMainnet \
     -- \
     init_roles \
     --governance <G> \
     --operator <O>
   ```

3. **create_sender(operator)** — registers `operator` as a Sender in the
   Client; otherwise `receive_message`/`process_refund_request` would fail.
   Source = governance.

   ```bash
   stellar contract invoke \
     --id CAA4SZLVEY6FQTO7GA2AIWRPBKHS2F5VXIXWE3YIOIC6A6DI6PKBIP2K \
     --source-account <G> \
     --network CustomMainnet \
     -- \
     create_sender \
     --address <O>
   ```

4. **(optional) remove_sender** for the legacy admin Sender (source = governance).

5. **add_to_allowlist** — populate the allowlist with the existing holders in
   batches (holder list from scanner/indexer). MUST include `fee_receiver`, the
   `governance` address, and `operator` if it will hold tokens.

6. **Verify** `is_allowlisted` for the key addresses.

7. **set_gate_active(true)** — source = governance. Activate the gate ONLY after
   the allowlist has been fully verified — enabling it with an incomplete
   allowlist instantly cuts off every non-listed holder.

## Role / allowlist / freeze / gate commands

Replace `<TOKEN_ID>` and `<NET>` (`CustomMainnet` or `testnet`) accordingly.
`Vec<Address>` arguments are passed as a JSON array.

```bash
# --- roles ---
stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- set_governance --new_governance <A>

stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- set_operator --new_operator <A>

# --- allowlist ---
stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- add_to_allowlist --accounts '[ "<A1>", "<A2>" ]'

stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- remove_from_allowlist --accounts '[ "<A1>", "<A2>" ]'

# optional maintenance: proactively extend TTL of allowlist entries
stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- bump_allowlist --accounts '[ "<A1>", "<A2>" ]'

# --- freeze ---
stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- freeze --account <A>

stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- unfreeze --account <A>

# --- gate master switch ---
stellar contract invoke --id <TOKEN_ID> --source-account <G> --network <NET> \
  -- set_gate_active --active true

# --- views (read-only) ---
stellar contract invoke --id <TOKEN_ID> --source-account <ANY> --network <NET> \
  -- is_allowlisted --account <A>
stellar contract invoke --id <TOKEN_ID> --source-account <ANY> --network <NET> \
  -- is_frozen --account <A>
stellar contract invoke --id <TOKEN_ID> --source-account <ANY> --network <NET> \
  -- is_gate_active
```

## Manual `receive_message` (stopgap)

> The primary path for redelivering a stuck incoming transfer is the
> ClientServerGo console command `retry-receive <transfer_hash>` (chain-agnostic).
> The direct call below is a **manual stopgap** for debugging or when
> ClientServerGo is unavailable — not the normal path.
>
> ⚠️ Before running it, make sure the transfer has NOT been refunded on the
> source chain. If it has, `confirm_incoming_refund` must have been called on
> the Stellar Client (then this command correctly reverts). Re-delivering a
> non-refunded transfer is safe; delivering a refunded one is a double-mint
> attempt.

`receive_message` is authorized by `operator`:

```bash
stellar contract invoke \
  --id <TOKEN_ID> \
  --source-account <OPERATOR_KEY> \
  --network <NET> \
  -- \
  receive_message \
  --dst_address <DST> \
  --tx_id <TX_ID> \
  --src_chain_id <SRC_CHAIN_ID> \
  --src_address <SRC_ADDR> \
  --transfer_hash <HASH> \
  --payload <PAYLOAD>
```

Arguments come from the original incoming message (scanner / `payload_recv`
event).

## `confirm_incoming_refund` (on the Client)

Called when a source-chain refund completes (usually automated by ClientServerGo;
template provided for manual operations). Authorized by `operator`;
`user_address` is the token contract address.

```bash
stellar contract invoke \
  --id <CLIENT_ID> \
  --source-account <OPERATOR_KEY> \
  --network <NET> \
  -- \
  confirm_incoming_refund \
  --authorizer <OPERATOR> \
  --user_address <TOKEN_ID> \
  --transfer_hash <HASH>
```

