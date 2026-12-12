//! The Mintvelocity fork's fixed addresses and bumps.
//!
//! The programs hard-code a few derived addresses and bumps (config PDAs, hook authorities, the
//! bridged SOL mint) because they compare against them on chain. Changing a program ID changes every
//! one of them. Each test here derives the address fresh from the seeds and the fork IDs and
//! compares it with the constant, so a stale or mistyped value fails here and not on a cluster.
//! Nothing here loads a `.so`; it runs on the host.

use anchor_lang::prelude::Pubkey;
use bordrless_hook::HOOK_AUTHORITY_SEED;

const EVENT_AUTHORITY_SEED: &[u8] = b"__event_authority";

/// The five fork program IDs, pinned so a program ID can only change on purpose.
const FORK_TOKEN: Pubkey = Pubkey::from_str_const("2mRmv3vwGP5umHLJyg3zPiXUaD7SCrXzr3LyXRfiYFtq");
const FORK_SWAP: Pubkey = Pubkey::from_str_const("5cEzXEbryi1U6ir3DXGRYp8ofPUC8AKpnHghTJGBs1n4");
const FORK_LAUNCH: Pubkey = Pubkey::from_str_const("GniCJ9THvnd6caS1s2PFkengX2bqf9GUSy7nq1ntp5Rb");
const FORK_KIT: Pubkey = Pubkey::from_str_const("G3PDXfFypAURafYNXg6YbUrcaTSWLVjaD4uhzZmSxZ6C");
const FORK_BRIDGE: Pubkey = Pubkey::from_str_const("AYejimLW6EkpAqrHhXSechwAHXRJNNTsxJhwiJ5RyzYP");

fn derive(seeds: &[&[u8]], program: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(seeds, program)
}

#[test]
fn the_declared_ids_are_the_fork_ids() {
    assert_eq!(bordrless_token::ID, FORK_TOKEN);
    assert_eq!(bordrless_swap::ID, FORK_SWAP);
    assert_eq!(bordrless_launch::ID, FORK_LAUNCH);
    assert_eq!(bordrless_kit::ID, FORK_KIT);
    assert_eq!(bordrless_bridge::ID, FORK_BRIDGE);
}

#[test]
fn every_cross_program_id_is_the_fork_id() {
    use bordrless_kit::constants as kit;
    assert_eq!(kit::LAUNCH_ID, FORK_LAUNCH);
    assert_eq!(kit::SWAP_ID, FORK_SWAP);
    assert_eq!(kit::BRIDGE_ID, FORK_BRIDGE);
    assert_eq!(kit::TOKEN_ID, FORK_TOKEN);
    assert_eq!(bordrless_swap::constants::LAUNCHPAD_ID, FORK_LAUNCH);
    assert_eq!(bordrless_swap::constants::BRIDGE_ID, FORK_BRIDGE);
    assert_eq!(bordrless_launch::constants::KIT_ID, FORK_KIT);
}

#[test]
fn the_bridge_addresses_and_bumps() {
    use bordrless_bridge::constants as c;
    assert_eq!(derive(&[c::CONFIG_SEED], &FORK_BRIDGE).1, c::CONFIG_BUMP);
    assert_eq!(derive(&[c::SOL_VAULT_SEED], &FORK_BRIDGE).1, c::SOL_VAULT_BUMP);
}

#[test]
fn bridged_sol_is_the_fork_bridges_wrapped_native_mint() {
    use bordrless_bridge::constants as c;
    let (mint, _) = derive(&[c::WRAPPED_SEED, c::NATIVE_MINT.as_ref()], &FORK_BRIDGE);
    assert_eq!(bordrless_swap::constants::BRIDGED_SOL_MINT, mint);
}

#[test]
fn the_dex_config_and_its_bump() {
    use bordrless_swap::constants as c;
    let (config, bump) = derive(&[c::CONFIG_SEED], &FORK_SWAP);
    assert_eq!(bump, c::CONFIG_BUMP);
    assert_eq!(bordrless_launch::constants::DEX_CONFIG, config);
}

#[test]
fn the_dex_signer_of_every_launch_callback() {
    let (authority, _) = derive(&[HOOK_AUTHORITY_SEED, FORK_LAUNCH.as_ref()], &FORK_SWAP);
    assert_eq!(bordrless_launch::constants::DEX_HOOK_AUTHORITY, authority);
}

#[test]
fn the_launch_config_and_hook_authority() {
    use bordrless_launch::constants as c;
    let (config, config_bump) = derive(&[c::CONFIG_SEED], &FORK_LAUNCH);
    assert_eq!(c::CONFIG_ADDRESS, config);
    assert_eq!(c::CONFIG_BUMP, config_bump);
    let (hook, hook_bump) = derive(&[HOOK_AUTHORITY_SEED], &FORK_LAUNCH);
    assert_eq!(c::LAUNCH_HOOK_AUTHORITY, hook);
    assert_eq!(c::HOOK_AUTHORITY_BUMP, hook_bump);
}

#[test]
fn the_kit_hook_authorities() {
    use bordrless_kit::constants as c;
    let (own, own_bump) = derive(&[HOOK_AUTHORITY_SEED], &FORK_KIT);
    assert_eq!(c::HOOK_AUTHORITY, own);
    assert_eq!(c::HOOK_AUTHORITY_BUMP, own_bump);
    let (token_signer, _) = derive(&[HOOK_AUTHORITY_SEED, FORK_KIT.as_ref()], &FORK_TOKEN);
    assert_eq!(c::TOKEN_HOOK_AUTHORITY, token_signer);
    assert_eq!(bordrless_launch::constants::TOKEN_HOOK_AUTHORITY, token_signer);
    let (token_event, _) = derive(&[EVENT_AUTHORITY_SEED], &FORK_TOKEN);
    assert_eq!(c::TOKEN_EVENT_AUTHORITY, token_event);
}

#[test]
fn every_event_authority_is_the_forks() {
    let programs = [
        (FORK_TOKEN, bordrless_token::EVENT_AUTHORITY_AND_BUMP),
        (FORK_SWAP, bordrless_swap::EVENT_AUTHORITY_AND_BUMP),
        (FORK_BRIDGE, bordrless_bridge::EVENT_AUTHORITY_AND_BUMP),
        (FORK_LAUNCH, bordrless_launch::EVENT_AUTHORITY_AND_BUMP),
        (FORK_KIT, bordrless_kit::EVENT_AUTHORITY_AND_BUMP),
    ];
    for (program, (address, bump)) in programs {
        assert_eq!(derive(&[EVENT_AUTHORITY_SEED], &program), (address, bump));
    }
}

/// Custom hooks stay limited to the two keys the source names until the policy is changed on
/// purpose. A new authority has to change this test in the same commit.
#[test]
fn the_custom_hook_upgrade_authorities_are_pinned() {
    assert_eq!(
        bordrless_launch::constants::HOOK_UPGRADE_AUTHORITIES,
        [
            Pubkey::from_str_const("CS1NRyXNCPxEUP4CRoa26cHQSeSJCxXh5SPijwFhDW6W"),
            Pubkey::from_str_const("5xsibKwtiN6ruxsYrEyWVpV3KcwuzSPbQd1n28a7spEd"),
        ]
    );
}
