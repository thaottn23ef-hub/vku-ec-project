# ClassFund

## Project Title
ClassFund – Classroom Fund Management Smart Contract

## Project Description
ClassFund is a smart contract built on the Stellar Soroban platform to manage and record classroom fund contributions. It allows an administrator to initialize the contract and create a fund with a specific name and contribution goal. Members can contribute by submitting their addresses, payment IDs, and contribution amounts. The contract records individual contributions, tracks the total amount, and prevents duplicate payment records.

## Project Vision
ClassFund aims to make classroom fund management more transparent, organized, and reliable through blockchain technology. It helps administrators manage contribution records and allows members to verify their contributions. By storing contribution data on the blockchain, the project reduces the risk of inaccurate or duplicated records.

## Key Features
- **Contract Initialization:** The administrator initializes the contract by providing an administrator address. This function can only be called once.
- **Fund Creation:** The administrator creates a fund with a name and a positive contribution goal. Only one fund can be created in the current implementation.
- **Contribution Recording:** Members submit their contribution amount with a unique payment ID. Each member must authorize their own contribution.
- **Duplicate Payment Prevention:** The contract rejects a contribution if the same member uses a payment ID that has already been recorded.
- **Total Contribution Tracking:** Users can retrieve the total amount recorded in the fund.
- **Member Contribution Tracking:** Users can check the total contribution recorded for a specific member.
- **Fund Information Retrieval:** Users can retrieve the fund name, goal, total contributions, and creation timestamp.

## Usage Instructions
1. **Initialize the Contract:** Call `init` with the administrator's address to initialize the contract.
2. **Create a Fund:** The administrator calls `create_fund` with the fund name and contribution goal.
3. **Record a Contribution:** Each member calls `contribute` with their address, a unique payment ID, and a positive contribution amount.
4. **Check Total Contributions:** Call `get_total` to retrieve the total recorded contribution amount.
5. **Check Member Contributions:** Call `get_member_contribution` with a member address to retrieve their contribution amount.
6. **View Fund Information:** Call `get_fund` to retrieve the fund details.

Note: The current contract records contribution amounts on the blockchain but does not transfer actual XLM or other tokens.

## Future Scope
- Support multiple funds within one contract.
- Integrate actual XLM or token transfers.
- Add fund closing and withdrawal functions.
- Implement contribution approval and refund mechanisms.
- Develop a web interface for administrators and members.
- Add more detailed transaction history and reporting features.

## Technology Stack
- Rust and soroban-sdk
- Stellar Testnet
- Stellar CLI

## Contract Detail
Contract ID: CDKMBIGCP77MTPQTARVFWVOELXGMGFOKQHQK34EBA7LYKDRDO6NVF4VH

Deployer: GBJZJ7AQVP44ZNAED64XGPD4PFZ3