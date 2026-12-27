# Programming Bitcoin

Rust and Python implementations of the exercises in Chapters 1–6 of *Programming Bitcoin*.

## Features

- Chapter 1: Perform arithmetic in finite fields.
- Chapter 2: Add and double points on elliptic curves.
- Chapter 3: Sign messages and verify ECDSA signatures on secp256k1.
- Chapter 4: Encode public keys and signatures in SEC and DER formats, and generate Bitcoin addresses.
- Chapter 5: Parse transactions and calculate fees from previous outputs.
- Chapter 6: Evaluate Bitcoin Script, including arithmetic and signature checks.

The Rust and Python tests share [sample transactions](tests/fixtures/transactions.json). You do not need a Bitcoin node, a wallet, or funds. The Script evaluator is for learning, not for validating transactions on the Bitcoin network.

## Requirements

Choose either Rust or Python. You do not need both.

- Rust 1.85+ (2024 Edition)
    - Cargo
    - A C compiler (Clang or GCC) for native dependencies
    - CMake if required by the native build on your platform
- Python 3.11 or 3.12
    - pip and venv
    - [requirements.txt](requirements.txt): rsa, requests, pycryptodome, pytest

## Usage

Run the commands from the repository root.

### Rust

```sh
cargo run --locked                        # Run the Chapter 1 example
cargo test --locked                       # Run all Rust tests
cargo test --locked --test chapter5       # Check transaction parsing and fees
cargo test --locked --test chapter6 ex6_3 # Run Exercise 6.3
```

### Python

```sh
python3 -m venv .venv
source .venv/bin/activate
python -m pip install -r requirements.txt
python -m pytest src/python
```

## Reference

- [programming-bitcoin](https://github.com/jimmysong/programmingbitcoin)
