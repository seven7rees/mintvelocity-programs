# Mintvelocity devnet fork: record

Written 2026-11-04. Public facts only. No keys, no seed words, no passwords.

## What this is

A fork of the Apache-2.0 Bordrless programs, re-keyed under its own program IDs for a devnet test.
The programs are the five the launchpad needs: token, swap, bridge, launch and kit. Nothing is
deployed to mainnet. Nobody has audited this fork.

## Where the work lives

| What | Where |
| --- | --- |
| Source rewrite | pull request 1 in `seven7rees/mintvelocity-programs`, branch `claude/eloquent-faraday-q4x4vu` |
| Commits | `a181d9d` IDs, addresses, bumps, security.txt. `687842b` token names. `3fd3ac3` test-side hook signers |
| Base | `main` at `a7f3fe4` |
| Binaries for the Mac | pull request 2, branch `devnet-binaries`. Temporary. Delete after the deploy |

## Program IDs (devnet and localnet)

| Program | ID | Bytes |
| --- | --- | --- |
| token | `2mRmv3vwGP5umHLJyg3zPiXUaD7SCrXzr3LyXRfiYFtq` | 326528 |
| swap | `5cEzXEbryi1U6ir3DXGRYp8ofPUC8AKpnHghTJGBs1n4` | 447816 |
| launch | `GniCJ9THvnd6caS1s2PFkengX2bqf9GUSy7nq1ntp5Rb` | 546120 |
| kit | `G3PDXfFypAURafYNXg6YbUrcaTSWLVjaD4uhzZmSxZ6C` | 287688 |
| bridge | `AYejimLW6EkpAqrHhXSechwAHXRJNNTsxJhwiJ5RyzYP` | 291984 |

Devnet payer, public address only: `5ggdYWWEArFutYa1e4RsXheHzyYATyQGxsabXnNVoq3M`. It is a throwaway
and the upgrade authority on devnet. The keypairs live on the Mac in `~/.config/mintvelocity/devnet`,
outside Git. They are not here.

## Binaries (sha256)

Built from `3fd3ac3` with Agave 4.3.0, platform-tools v1.57 and `cargo build-sbf`. This is not a
verified build: the pinned Docker image was not available. Use it for devnet only.

```
b1d922a08ad05a12c65b7376cf635c95a98832a6d70f609210da6ce525416a18  bordrless_token.so
ed523e3bb866954c11e2ebd2677fa6c0e92bf86112991f7f6886dd2a474a943c  bordrless_swap.so
1227e34cb3affcf59dc56c12685c38341ce924b5a584beac2833420293932cb3  bordrless_launch.so
4aaa3c767331a10e2d4aa67f95391f788bce7cf2e5ecda813be9ca91cd489a36  bordrless_kit.so
10542a25ded5ef19be63401bbe2b5d20d60f07e63db39283e68caab0cf3bc5b4  bordrless_bridge.so
```

## Fixed addresses and bumps under the fork IDs

Each value was derived with the original seeds. The method was first checked against all ten
original constants and matched all ten. `programs/tests/tests/fork_addresses.rs` re-checks them.

| Constant | Address | Bump |
| --- | --- | --- |
| bridge config | `Aar6PqCdSNJdnTM7AmeCXSJi6YqyUvY9Bagtgy3v2mwo` | 254 (was 250) |
| bridge sol vault | `Mr3eewkfLKUoeGuAUMHYs4HdtSQiGBdkfuKyLwS4DX2` | 255 |
| swap config | `5Y9vyJWU3ytUKXqi68cvsYWH3nWbYTGifcxNTzkB3esM` | 251 (was 254) |
| bridged SOL mint | `GzFCcDgkwyRpf3j4z9qcX48ECgt5HYvuZwMx8HXpHSoN` | 254 |
| DEX signer for launch callbacks | `EKDBjYKZMDU4xzM14fLshLV2B5iXUvT8MpYqyQ65Rrys` | 251 |
| launch config | `295DfHwzUdVTScTypSFnvmJSn6U2WZruAM79RXpjZUMh` | 254 (was 253) |
| launch hook authority | `5vLDANryJjdYY49XzG5i3vFQNaW9yqC9z48L9tLkQEjJ` | 254 (was 255) |
| kit hook authority | `FLkJuHDgGkSpyPASwc8XBTPRFeWfifaRrif89f9H2Pjv` | 255 |
| token signer for the kit | `7KZ5tCgagMdYEeRmTJxkah84VbFoLqnHuwKw4nRYseQd` | 255 |
| token event authority | `2wGgiH73xsFCzj98d4gUgDUmzdk3j2kTKBAXDAfQuxyM` | 253 |

## Decisions

- Security contact in `security.txt` and `SECURITY.md`: the GitHub advisory link of `seven7rees/mintvelocity-programs`.
  Switch to a project email plus the link before any mainnet deploy. Turn on private vulnerability
  reporting in the repo settings.
- Token names are "Mintvelocity SOL" and "Mintvelocity LP", symbol MLP. No platform token.
- Custom hooks stay off. Two hardcoded Bordrless upgrade keys remain in `HOOK_UPGRADE_AUTHORITIES`,
  and a test pins them.
- The Bordrless companion ID stays in the kit constants. The companion is not part of the fork.
- `half_life`, `tax_hook` and `hook_tester` keep their original IDs. Their stored hook signers were
  re-derived under the fork token and swap IDs so the test suite runs.

## Test results

- Host address tests: 10 of 10 pass.
- Full suite on the new binaries: 190 pass, 2 fail.
- The two failures are `studio_template`. They load prebuilt Bordrless Studio binaries with the
  original token ID baked in, so they cannot work under a fork ID. No fork program is affected.

## Local validator route (no faucet, no keys from the Mac)

Result on 2026-11-04: all five programs loaded under their fork IDs, and each program dumped from the
validator matched the hash above.

```
solana-keygen new --silent --no-bip39-passphrase --outfile local-authority.json
solana-test-validator --reset --ledger ./ledger \
  --upgradeable-program 2mRmv3vwGP5umHLJyg3zPiXUaD7SCrXzr3LyXRfiYFtq bordrless_token.so  <AUTHORITY_PUBKEY> \
  --upgradeable-program 5cEzXEbryi1U6ir3DXGRYp8ofPUC8AKpnHghTJGBs1n4 bordrless_swap.so   <AUTHORITY_PUBKEY> \
  --upgradeable-program GniCJ9THvnd6caS1s2PFkengX2bqf9GUSy7nq1ntp5Rb bordrless_launch.so <AUTHORITY_PUBKEY> \
  --upgradeable-program G3PDXfFypAURafYNXg6YbUrcaTSWLVjaD4uhzZmSxZ6C bordrless_kit.so    <AUTHORITY_PUBKEY> \
  --upgradeable-program AYejimLW6EkpAqrHhXSechwAHXRJNNTsxJhwiJ5RyzYP bordrless_bridge.so <AUTHORITY_PUBKEY>
solana --url localhost --keypair local-authority.json airdrop 100
solana --url localhost program dump <PROGRAM_ID> out.so    # then compare sha256
```

Limits: it proves the files load and match. It does not run a launch. The init script and the site
live in the web/SDK repository and were not part of this check.

## Devnet deploy plan

- Order: launch, swap, token, bridge, kit. Biggest first keeps the peak balance lowest.
- A deploy briefly holds the program account and a buffer at once, so the peak is about the rent so
  far plus the current program's size. Mainnet-rate estimate: about 15.2 SOL peak, 13.2 SOL total.
- Devnet rent measured lower than that estimate (token ProgramData 1.66 SOL). Do not use devnet rent
  for any mainnet budget. Measure on mainnet.
- Before each deploy: payer balance covers ProgramData rent, buffer rent and 0.05 SOL. After each
  deploy: dump the program and compare its sha256. Never `--final`.
- Status: all five deployed to devnet. Kit was deployed after the four others, once the payer was funded.

## Deployed to devnet (four on 2026-11-05, kit later)

Payer `5ggdYWWEArFutYa1e4RsXheHzyYATyQGxsabXnNVoq3M` is the upgrade authority of each. No `--final`.
For each program: the deployed ID equals the table above, the data length equals the build size, the
owner is the upgradeable loader, and the program dumped from devnet matches the sha256 above. No upload
buffer was left behind.

| Program | ID | Signature |
| --- | --- | --- |
| launch | `GniCJ9THvnd6caS1s2PFkengX2bqf9GUSy7nq1ntp5Rb` | `3M2GgUrYU9BoHawTqcYvymwBZGpZkmh3sXLcD5uf3fYofMTUMZCm7K1mgGARP4H9R4HTbHwom7vDKw4JtsZ4PWFo` |
| swap | `5cEzXEbryi1U6ir3DXGRYp8ofPUC8AKpnHghTJGBs1n4` | `2M35xGLntu4pc3raZoL53W1TZcThMJZb29C6cRpGTxrYR36rqgJo9RpqMmAD6q5cXRqPAYGYPuAXbqAxRGwj6g8D` |
| token | `2mRmv3vwGP5umHLJyg3zPiXUaD7SCrXzr3LyXRfiYFtq` | `2zY1Zd7AXgHRXLWpLzq1WqLhDVDZjJCUdRj7SW9JzeX6DuqRAN1p6FnRZWqCPbpkNiTLhANdVJ9B8ary6o2maP7L` |
| bridge | `AYejimLW6EkpAqrHhXSechwAHXRJNNTsxJhwiJ5RyzYP` | `66KpCMuE3KGGzPrXT6YEeynFfgo7YAxRdX1DZhGHFkVgWUNQ62niGw8H6Xqf6qycRVQE5Yyx55amqibCGAHaBjWp` |
| kit | `G3PDXfFypAURafYNXg6YbUrcaTSWLVjaD4uhzZmSxZ6C` | `492kTRvHKompmnU53tENZ3XHHgy9M1utjyPFxEzVZ14sHc8PQndC5c8rzwPLsss7SGEfQeFHQoKFj81dQwdDyKiy` |

- Measured devnet rent is about 5,080 lamports per byte. Kit needs 2.974627120 SOL at its peak
  (ProgramData 1.462333880 plus buffer 1.462293240 plus a 0.05 SOL margin). The payer has 1.793861320 SOL,
  so it is about 1.18 SOL short.
- The deploy CLI prints a 12 word phrase for its temporary upload buffer. It is worthless once the deploy
  finishes. Filter it out of any output before sharing it.
- Kit verified on devnet: ID equals the table, owner is the upgradeable loader, authority is the payer, data length 287688, and a dump from devnet matches the sha256 above. No buffer left behind. Payer balance afterward: 10.42924932 SOL.
- Next: fill the three ID files, run the check script, then the init script's dry run.


## Initialized on devnet

The init script ran with `--yes` after a dry run that passed every pre-flight check: devnet genesis hash,
all five programs executable with the payer as upgrade authority, and the five fixed addresses equal to
the values derived independently. The payer was admin, treasury and fee collector, for devnet only.

Read back from devnet afterward (owner is the program that owns it):

| Account | Address | Owner | Data length |
| --- | --- | --- | --- |
| bridge config | `Aar6PqCdSNJdnTM7AmeCXSJi6YqyUvY9Bagtgy3v2mwo` | bridge | 83 |
| SOL wrapper | `G7Hi2i8CKW4oh2LTLgDK142kRsZHpQjxFF8geVpdzgSP` | bridge | 221 |
| bridged SOL mint | `GzFCcDgkwyRpf3j4z9qcX48ECgt5HYvuZwMx8HXpHSoN` | token | 519 |
| swap config | `5Y9vyJWU3ytUKXqi68cvsYWH3nWbYTGifcxNTzkB3esM` | swap | 189 |
| launch config | `295DfHwzUdVTScTypSFnvmJSn6U2WZruAM79RXpjZUMh` | launch | 250 |

The payer went from 10.42924932 to 10.41891692 SOL, which is the rent for these accounts plus fees.
Site side (local, never merged): the ID change is `9fce3ed` and the ID consistency check is `3b454a2` on
`prep/devnet-init`.

## Open items

1. Run a local copy of the site, API and indexer against devnet, then the end to end test and the demo (see docs/devnet-runbook.md).
2. Close pull request 2 and delete the `devnet-binaries` branch after the deploy.
3. Review `scripts/devnet-init.mjs` from the web/SDK repository before running it.
4. Regenerate the IDLs, and update the README and `docs/` to the fork IDs.
5. Before mainnet: a verified build in the pinned Docker image, a real authority and treasury plan,
   a measured mainnet cost, an audit, and a separate approval.
6. Hand-off hygiene: keys stay on the Mac. No keys, tokens or passwords in Git, chat or Dockerfiles.
