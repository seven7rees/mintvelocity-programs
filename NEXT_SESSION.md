# Mintvelocity: notes for the next session (as of Nov 28, 2026, 12:30 AM MT)

## State
- main is still the original Apache-2.0 snapshot at 3a590d6. It is the only branch on GitHub besides this one.
- The Mac session's work is NOT on GitHub: branch `claude/eloquent-faraday-q4x4vu` (program ID/PDA rewrite, PR #1, docs/fork-devnet-record.md) and branch `devnet-binaries` were never pushed.
- Program IDs in declare_id!, Anchor.toml (all clusters), IDLs, cross-program constants (programs/bordrless_kit/src/constants.rs, programs/bordrless_swap/src/constants.rs), hardcoded PDAs and the vendored SDK tarball are still the upstream Bordrless mainnet addresses.
- security.txt in each program still points to upstream; HOOK_UPGRADE_AUTHORITIES still lists upstream authorities.
- Tests (Nov 9 review): 179 pass, 3 fail. All 3 failures are missing fixtures `studio_blank.so` and `studio_sell_tax.so`, not program logic. The '190 pass / 2 fail' note was not reproducible.
- scripts/solana/deploy.sh deploys whatever keypair is in keys/<cluster>/<program>-keypair.json (gitignored, not in repo) and skips bordrless_companion by default.
- Docs repo seven7rees/mintvelocity-docs is public (one commit, 'Mintvelocity docs v1').
- Solana Foundation grant application submitted Nov 8; no reply found as of Nov 28.
- Google Workspace for mintvelocity.com was set up Nov 27 (free trial).

## Next steps (in order)
1. On the Mac: push `claude/eloquent-faraday-q4x4vu` and `devnet-binaries` with normal pushes (no force-push), and open PR #1 against main. Never commit keypair files.
2. Make sure the new program IDs land consistently in declare_id!, Anchor.toml, IDLs, cross-program constants, hardcoded PDAs and bumps, SDK constants, security.txt and HOOK_UPGRADE_AUTHORITIES.
3. Add the two missing test fixtures (or document why they are excluded) and get the suite green.
4. Ask for a fresh read-only review before any devnet deploy.

## Rules
- Devnet only. Nothing on mainnet, no real SOL, no spending, no paid services.
- No new program keypairs beyond the ones already on the Mac. No force-pushes. No `--final` on deploys.
- No secrets anywhere; keys and seed words never leave the Mac.
- Nothing public (posts, announcements, visibility changes) without Patrick's explicit OK.
- In any grant or public text: say it is a fork, label everything devnet, never imply mainnet.
