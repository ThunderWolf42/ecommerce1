# Soroban Project

## Project Structure

This repository uses the recommended structure for a Soroban project:
```text
.
├── contracts
│   └── hello_world
│       ├── src
│       │   ├── lib.rs
│       │   └── test.rs
│       └── Cargo.toml
├── Cargo.toml
└── README.md
```

This project is a simple e-commerce platform built on the XX Blockchain, where users can browse products, add them to their cart, and proceed to checkout. The key feature is blockchain-based payment using the Stellar network, allowing users to complete transactions securely and transparently with digital assets. When users click “Checkout,” the system connects to the Stellar smart contract to process the payment and confirm the transaction. Currently, the main challenge lies in integrating the blockchain payment logic with the front-end interface, as connecting the web components with the Stellar network requires complex configuration and authentication steps. Once completed, the project will demonstrate a smooth and decentralized e-commerce flow using blockchain technology for real payments.
