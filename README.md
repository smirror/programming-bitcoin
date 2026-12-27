# Programming Bitcoin

## Requirements

- Python 3.11+
    - RSA
    - requests
    - pycryptodome
    - pytest
- Rust 1.85+
    - bitcoin
    - serde_json
    - ureq
    - num-rational

## Tests

- Python: `python -m pytest src/python`
- Rust: `cargo test --locked`
    - Chapter 5: `cargo test --locked --test chapter5`
    - Exercise 6.3: `cargo test --locked --test chapter6 ex6_3`

## Reference

- [programming-bitcoin](https://github.com/jimmysong/programmingbitcoin)
