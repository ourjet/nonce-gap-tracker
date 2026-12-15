# nonce-gap-tracker

Reads a JSONL transaction log and reports missing nonces for one account, so a stuck queue shows up before the next send is attempted.

Every line looks like `{"address":"0xabc","nonce":7}`. Blank lines and lines starting with `#` are skipped. Nonces for a single address are sorted before they are checked, so log order does not matter.

```sh
cargo run -- txs.jsonl --address 0xabc
```

Output lists each gap and the total number of missing nonces. Exit codes: `0` contiguous, `1` gaps found, `2` bad arguments or unreadable log.

```sh
cargo test
```
