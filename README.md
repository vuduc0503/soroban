# StellarPay: Cross-Border QR Wallet

## Project Title
StellarPay Cross-Border Wallet

## Project Description
StellarPay is a decentralized multi-currency wallet built on the Stellar blockchain using the Soroban SDK. Designed for global travelers and cross-border commerce, the smart contract manages multiple tokenized fiat currencies (VND, USD, THB, JPY). It provides a secure on-chain environment for holding balances and executing transfers. The off-chain backend handles scanning local QR codes (e.g., VietQR, PromptPay, Alipay), fetching real-time exchange rates via Oracles, and instructing the smart contract to execute the final currency conversion and payment seamlessly.

## Project Vision
The vision of StellarPay is to eliminate the friction of foreign exchange fees and complex banking networks. By bridging local QR payment standards with Stellar's high-speed and low-cost blockchain infrastructure, we aim to empower users to pay like a local anywhere in the world using a single decentralized wallet.

## Key Features
- **Multi-Currency Vault:** Users can hold and manage various tokenized fiat currencies simultaneously.
- **Trustless Ledger:** All deposits, balances, and payment deductions are recorded securely on-chain.
- **Off-Chain Synergies:** Contract is designed to accept calculated conversion data from backend services handling complex QR decodings.
- **Secure Authentication:** Every payment requires the user's cryptographic signature via Soroban's `require_auth()`.

## Usage Instructions
1. **Initialize Wallet:** Users create an account and deposit tokenized funds (e.g., VND) into the contract.
2. **Scan QR (Off-chain):** The companion mobile app scans a foreign QR code (e.g., Thai PromptPay).
3. **Fetch Rates (Off-chain):** The backend decodes the QR, calculates the required THB amount, and fetches exchange rates via Oracle/DEX.
4. **Execute Payment (On-chain):** The backend submits the transaction; the Soroban smart contract deducts the exact source currency amount from the user and transfers the target currency to the merchant.
5. **Verify:** Both parties can verify the transaction settlement instantly on the Stellar explorer.

## Future Scope
- **On-chain DEX Integration:** Shift the currency swapping logic entirely on-chain using Soroban-based automated market makers (AMMs).
- **Oracle Smart Contracts:** Integrate decentralized price oracles directly into the contract to fetch rates without backend reliance.
- **Merchant Settlement Dashboard:** Provide tools for local merchants to auto-convert received foreign tokens to their preferred stablecoins.
- **NFC Support:** Expand payment methods beyond QR codes to physical NFC taps.

## Technology Stack
- **Smart Contract:** Rust & Soroban SDK v25.
- **Blockchain:** Stellar Network (Testnet).
- **Compile Target:** `wasm32v1-none`.
- **System Architecture:** Hybrid model (Backend handles QR parsing & Oracle rates; Soroban handles state & fund transfers).

## Author
Developed as a personal project by **Vũ Minh Đức**.

## License
This project is licensed under the MIT License.

### Contract Detail
- **Network:** Testnet
- **Contract ID:** CDEV7HBWPKLNNVWENFKIEECN43VKSQWF4B7XKC4ZUZIZH4IGHV5LHESU
- **Transaction Hash:** 6f50aec152945cb7813c1d217ea6eae0b47ea0d0ce0814cb185a5f71afccad41
