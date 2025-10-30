use anchor_lang::AnchorDeserialize;
use litesvm::LiteSVM;
use solana_keypair::{Keypair as SKeypair, Signer as SSigner};
use solana_sdk::pubkey::Pubkey;
use solana_sdk::{signature::Keypair, signer::Signer};
use vault::VaultAccount;

use crate::helpers::account::load_account;
use crate::helpers::initialize_ix::initialize_vault_ix;
use crate::helpers::program::load_vault_program;
use crate::helpers::token::create_and_fund_token_account;
use crate::helpers::transaction::prepare_v0_tx;

const USDC_MINT: Pubkey = solana_sdk::pubkey!("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");
const USDT_MINT: Pubkey = solana_sdk::pubkey!("Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB");

#[test]
fn test_initialize() {
    let svm_user = SKeypair::new();
    let user = Keypair::from_bytes(&svm_user.to_bytes()).unwrap();

    let mut svm = LiteSVM::new();
    load_vault_program(&mut svm);

    svm.airdrop(&user.pubkey().to_bytes().into(), 1_000_000_000)
        .unwrap();

    load_account(&mut svm, &USDC_MINT);
    load_account(&mut svm, &USDT_MINT);

    let user_ata_x = create_and_fund_token_account(
        &mut svm,
        &user.pubkey(),
        &USDC_MINT,
        1_000_000_000,
        &anchor_spl::token::ID,
    );
    let user_ata_y = create_and_fund_token_account(
        &mut svm,
        &user.pubkey(),
        &USDT_MINT,
        1_000_000_000,
        &anchor_spl::token::ID,
    );

    let (initialize_ix, vault_pda, _, _, _) = initialize_vault_ix(
        &user,
        &USDC_MINT,
        &USDT_MINT,
        &anchor_spl::token::ID,
        &anchor_spl::token::ID,
        1_000_000_000,
        1_000_000_000,
        &user_ata_x,
        &user_ata_y,
    );

    let tx = prepare_v0_tx(
        &mut svm,
        &svm_user.pubkey(),
        &[&svm_user],
        &[],
        &[initialize_ix],
    );
    let sim_res = svm.simulate_transaction(tx.clone()).unwrap();
    let meta = svm.send_transaction(tx).unwrap();
    assert_eq!(sim_res.meta, meta);
    assert!(meta.compute_units_consumed < 200_000);

    let vault_account = svm.get_account(&vault_pda.to_bytes().into()).unwrap();
    let vault_account_data = VaultAccount::try_from_slice(&vault_account.data[8..]).unwrap();
    assert_eq!(vault_account_data.owner, user.pubkey());
}
