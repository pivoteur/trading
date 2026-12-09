# `sendan`

`sendan` (Old English: "to send") is a one-shot ERC-20 transfer -- sends a
given amount of a token from a keystore-controlled wallet to any address you
name. Unlike `tvá`/`maegen`, it holds no state and makes no trading
decisions; it's a single command that either sends or doesn't. Every
invocation is independent -- there's nothing to replay.

## Usage

`$ sendan [--dry-run] [--debug] [--wallet-address <addr>] [--keystore-path <path>] [--blockchain BLOCKCHAIN] <AMOUNT> <TOKEN> <TO_ADDRESS>`

e.g. `$ sendan 1100 UNDEAD 0x12345...`

where:

* `<BLOCKCHAIN>` selects which chain's token registry to load, from
  `data/tokens/<BLOCKCHAIN>.toml` -- e.g. `avalanche` reads `data/tokens/avalanche.toml`.
* `<AMOUNT>` how much to send, e.g. `1100`.
* `<TOKEN>` the ticker to send, e.g. `UNDEAD` -- must have an entry with a
  real contract address in `data/<BLOCKCHAIN>.toml`. Native coins (no
  contract address) aren't supported -- `sendan` only does ERC-20
  `transfer()` calls.
* `<TO_ADDRESS>` destination wallet address. Checked for shape (`0x` +
  40 hex characters) before anything touches the keystore or the network --
  a malformed address errors out immediately instead of being baked into
  the transfer calldata.
* `[--wallet-address]` / `[--keystore-path]` default to `TVA_WALLET_ADDRESS`
  / `TVA_KEYSTORE_PATH` (tvá's own wallet), but can point at any other
  wallet, as long as its tokens are in that chain's `data/<BLOCKCHAIN>.toml`.
* `[--dry-run]` validates the address and checks the wallet's balance only
  -- never touches the keystore or sends a tx. Still writes a log row
  (outcome `WOULD_SEND`) when the send would have gone through; a bad
  address or insufficient balance is never logged, dry-run or not.
* `[--debug]` prints extra play-by-play via `book::debug!` -- without it,
  a run collapses to one or two summary lines.

> n.b: `<BLOCKCHAIN>` only selects which `data/<BLOCKCHAIN>.toml` is used to
> look up the token's contract address/decimals and to check the wallet's
> balance -- the transfer itself always executes on Avalanche C-Chain, same
> as `tvá`. There's currently nowhere else it could execute; this only
> matters if `sendan` is ever pointed at a chain other than `avalanche`.

> n.b: `SENDAN_KEYSTORE_PATH` you'll see in the source is an internal
> implementation detail, not something to set yourself -- `sendan` sets it
> automatically from whatever `--keystore-path` resolves to, right before
> signing. `TVA_WALLET_ADDRESS`/`TVA_KEYSTORE_PATH` are the actual defaults
> if you omit `--wallet-address`/`--keystore-path`; `KEYSTORE_PASSWORD` is
> optional, same as `tvá` -- set it for unattended runs, omit it locally to
> be prompted interactively instead.

* [source](../../quizzes/src/quiz01/d_sendan/mod.rs)

## State

No pivots, no persisted position -- each run either sends or errors, and
that's the whole story.

A bad address or an insufficient balance is caught before anything is 
attempted and isn't logged at all, dry-run or not -- there was never a real 
send to record.

## Revisions

* 1.4.2, 2026-12-08: using `test_connection` for test-wallet
* 1.4.1, 2026-12-02: Integrating Execution-mode into factory-connector
* 1.4.0, 2026-11-30: Dttm-type represents dates
* 1.3.3, 2026-10-20: `mock_wallet` is now `async`
* 1.3.1 and 1.3.2, 2026-10-12: libs refactor and testing; `dry_run` now 
`Execution`
* 1.3.0, 2026-10-10: sending native tokens now; tested Avalanche and Binance
* 1.2.1, 2026-10-08: fast-fail on trying to send native tokens (e.g. AVAX),
(until I implement that functionality)
* 1.2.0, 2026-10-07: switch to the `Wallet` trait
* 1.1.4, 2026-09-21: pushed safety-checks (and their unit tests) to trading-libs
* 1.1.3, 2026-09-20: DUST from library, amount now f32
* 1.1.2, 2026-09-18: directory-restructuring
* 1.1.1, 2026-09-17: permit comma-floats for amount to send
* 1.1.0, 2026-09-15: library-refactoring
* 0.1.0, 2026-08-19: initial version -- one-shot ERC-20 transfer to any
  address, address-shape validation, balance pre-check, append-only send
  log with `WOULD_SEND`/`SENT`/`FAILED` outcomes.

-----

## Verifications

| blockchain | sent   | amt     | received? | protocol token? | date       | tx_id  |
| :--------- | :----- | ------: | :-------: | :-------------: | :--------- | :----- |
| Avalanche  | UNDEAD | 1000.00 |      ✅   | no             | 2026-10-20 | [https://snowtrace.io/tx/0x9835...ca6d](https://snowtrace.io/tx/0x983521808ba5d8ab21c86ed57e531a17fc9e994bd4c0e8b1d6a4495258d1ca6d) |
| Avalanche  | AVAX   | 0.01    |   ✅      | ✅              | 2026-10-20 | [https://snowtrace.io/tx/0x3980...0591](https://snowtrace.io/tx/0x39800d9fd00955a8570f22e09e6eab7d08c4bf25651788d6a1fd395b9a940591) |
| Binance    | BNB    | 0.01    |   ✅      | ✅              | 2026-10-20 | [https://bscscan.com/tx/0x89a4...740c](https://bscscan.com/tx/0x89a4340126458f299593b4cc36ae2e3dba7be5d59c1adb1bd9a17e5a4e99740c) |
| Binance    | DOGE   | 10.00   |   ✅      | no             | 2026-10-20 | [https://bscscan.com/tx/0x9e6c...7eac](https://bscscan.com/tx/0x9e6cea7f0ff21dc6bc17248d704a19f85b4b7463263287c52f83ab4b87707eac) |

