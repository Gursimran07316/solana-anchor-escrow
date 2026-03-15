# Anchor Escrow Swap Program

A simple **escrow-based token swap program** built on the **Solana blockchain using the Anchor framework**.

This program allows a user to create an offer by locking one SPL token into a vault account. Another user can accept the offer by sending the requested token in exchange. If the offer is not accepted, the original offerer can refund their tokens from the vault.

---

# Features

- Create a token swap offer
- Lock offered tokens in a vault token account
- Accept an offer and swap tokens securely
- Refund tokens back to the offerer if the offer is cancelled
- Uses PDAs for offer state management
- Built with Anchor and SPL Token Interface

---

# Program Instructions

## make_offer

Creates a new offer and transfers the offered tokens into a vault controlled by the program.

**Parameters**

- `id: u64` — unique offer id
- `token_a_offered_amount: u64` — amount of token A being deposited
- `token_b_wanted_amount: u64` — amount of token B expected in return

---

## take_offer

Accepts an existing offer.

The taker sends the desired token to the maker, and the program releases the offered token from the vault to the taker.

**Parameters**

- `id: u64` — offer id
- `token_a_taken_amount: u64` — amount of token A being taken

---

## refund_token

Cancels an offer and sends the locked tokens back to the offerer.

**Parameters**

- `id: u64` — offer id

---

# How It Works

### 1. Maker Creates an Offer

The maker calls `make_offer` and deposits token A into a vault token account.

### 2. Offer Data Is Stored

The program stores:

- offer id  
- maker public key  
- offered mint  
- desired mint  
- desired amount  
- PDA bump  

---

### 3. Taker Accepts the Offer

The taker calls `take_offer`:

- sends token B to the maker  
- receives token A from the vault  

---

### 4. Refund Flow

If no one accepts the offer, the maker can call `refund_token` to withdraw token A back from the vault.

---

# Account Architecture

## Offer Account (PDA)

The offer account is a PDA derived from:

```rust
[b"offer", offerer.key().as_ref(), id.to_le_bytes().as_ref()]
```

It stores the swap details and acts as the authority for the vault token account.

---

## Vault Token Account

The vault is an **associated token account owned by the offer PDA**.

It temporarily holds the offered tokens until:

- the taker accepts the swap
- the maker refunds the offer

---

# Project Structure

```
programs/
└── swap/
    ├── src/
    │   ├── constants.rs
    │   ├── error.rs
    │   ├── instructions/
    │   │   ├── make_offer.rs
    │   │   ├── take_offer.rs
    │   │   └── refund_token.rs
    │   ├── state/
    │   │   └── offer.rs
    │   └── lib.rs
```

---

# Tech Stack

- Solana
- Anchor Framework
- Rust
- SPL Token Interface
- Associated Token Program

---

# Core Concepts Used

- Program Derived Addresses (PDAs)
- Associated Token Accounts (ATAs)
- CPI calls with signer seeds
- Escrow-style token vault
- Secure token transfers using `transfer_checked`

---

# Example Flow

1. Maker creates an offer  
2. Program creates the offer PDA and vault account  
3. Maker deposits token A  
4. Taker accepts the offer and sends token B  
5. Vault releases token A to taker  

Or  

Maker cancels the offer and receives tokens back.

---

# Why I Built This

This project was built to practice:

- Anchor account constraints
- PDA signing
- Vault escrow patterns
- SPL token transfers
- Solana smart contract development

---

# Author

**Gursimran Khela**

Learning and building with **Solana, Anchor, Rust, and Web3**.