#!/usr/bin/env bash
# Checks that each fork program keypair on this machine matches the program ID the source declares.
# Run it on the machine that holds the keys. It prints public keys only and never reads a key
# file's contents into the output.
#
#   check-fork-keys.sh <keys dir>     e.g. "$HOME/.config/mintvelocity/devnet"
#
# Exits nonzero on the first mismatch, so a deploy script can gate on it.
set -euo pipefail

dir="${1:?usage: check-fork-keys.sh <keys dir>}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
programs=(bordrless_token bordrless_swap bordrless_launch bordrless_kit bordrless_bridge)
fail=0

for p in "${programs[@]}"; do
  key="$dir/$p-keypair.json"
  [[ -f "$key" ]] || { echo "MISSING keypair for $p"; fail=1; continue; }
  have="$(solana-keygen pubkey "$key")"
  declared="$(grep -oE 'declare_id!\("[1-9A-HJ-NP-Za-km-z]{32,44}"\)' "$root/programs/$p/src/lib.rs" | grep -oE '"[^"]+"' | tr -d '"')"
  devnet="$(grep -E "^$p = " "$root/Anchor.toml" | sed -n 2p | grep -oE '"[^"]+"' | tr -d '"')"
  if [[ "$have" == "$declared" && "$have" == "$devnet" ]]; then
    echo "OK       $p $have"
  else
    echo "MISMATCH $p keypair=$have declare_id=$declared anchor_devnet=$devnet"
    fail=1
  fi
done

exit "$fail"
