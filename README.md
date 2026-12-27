# Programming Bitcoin

『プログラミング・ビットコイン』の演習を Rust で実装しています。Rust 1.85 以上と Cargo を使用します。

```sh
cargo test --locked                   # 全章
cargo test --locked --test chapter5   # 第5章のみ
cargo test --locked --test chapter6 ex6_3
cargo run --locked                    # 第1章の計算例
```

| 章 | 内容 | 実装 | 演習 |
| --- | --- | --- | --- |
| 1 | 有限体 | [ecc.rs](src/ecc.rs) | [chapter1](tests/chapter1.rs) |
| 2 | 楕円曲線上の点の加算 | [ecc.rs](src/ecc.rs) | [chapter2](tests/chapter2.rs) |
| 3 | 有限体上の楕円曲線、ECDSA | [ecc.rs](src/ecc.rs) | [chapter3](tests/chapter3.rs) |
| 4 | SEC、DER、Base58、アドレス | [helper.rs](src/helper.rs) | [chapter4](tests/chapter4.rs) |
| 5 | トランザクション、手数料 | [tx.rs](src/tx.rs) | [chapter5](tests/chapter5.rs) |
| 6 | Script の読み書きと評価 | [script.rs](src/script.rs) | [chapter6](tests/chapter6.rs) |

第1〜3章の `FieldElement` と `Point` は小さい数で計算を追うための実装です。第2章では除算を正確に扱うため、座標に `Rational64` を使います。Bitcoin の鍵・署名と取引形式には [rust-bitcoin](https://github.com/rust-bitcoin/rust-bitcoin) を使います。

取引のテストは同梱の `tx.cache` を使い、外部 API に接続しません。`TxFetcher` は `with_network` を指定した場合のみ、キャッシュにない取引を Blockstream から取得します。

第6章は学習用です。署名ハッシュを呼び出し側から渡し、演習用に `OP_MUL` を使えるようにしています。Bitcoin のコンセンサス検証には使えません。

## Python 版

元の実装とテストは [src/python](src/python) にあります。CI と同じ Python 3.11 または 3.12 の仮想環境で、リポジトリのルートから実行します。

```sh
python -m pip install -r requirements.txt
python -m pytest src/python
```

## 参考

- [Programming Bitcoin](https://github.com/jimmysong/programmingbitcoin)
