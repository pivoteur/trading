# gelic

Old English *gelīc* — "like, similar, alike," the ancestor of Modern English
"like" and the "-ly" suffix. Pronounced **yeh-LEECH**.

A read-only wallet reader. Give it an address and it prints what's actually
in that wallet — no keystore, no trading, no log.

## Usage

```sh
# every token in the wallet
gelic 0x123abc69

# a different chain (defaults to avalanche)
gelic 0x123abc69 --blockchain binance
```

`wallet_address` is a required arg

* [source](../../quizzes/src/quiz01/b_gelic/mod.rs) 

## Revisions

* 1.5.0, 2026-12-08: switch to read_only_wallet to fetch balances
* 1.4.1, 2026-12-02: using factory to deliver wallet-connection
* 1.4.0, 2026-11-30: Dttm-type represents dates
* 1.3.4, 2026-10-20: `mock_wallet` is now `async`
* 1.3.3, 2026-10-12: libs refactor and testing
* 1.3.2, 2026-10-11: made libs implementation-work opaque
* 1.3.1, 2026-10-08: annotated `date` argument
* 1.3.0, 2026-10-07: simplified balances to `Assets`
* 1.2.0, 1.2.1, 1.2.2, 2026-10-05: transitioned to a `Wallet` trait 
implementation; defaulted `Wallet` traits; Boxed dynamic wallets
* 1.1.4, 2026-09-20: returns USDC price as $1.00 (instead of erroring out)
* 1.1.2 and 1.1.3, 2026-09-20: using fetch_wallet_balances from trading-libs
* 1.1.1, 2026-09-18: directory-restructuring
* 1.1.0, 2026-09-15: library-refactoring
* 0.1.0, 2026-09-04: The initial build of `gelic` with some simple tests. 
