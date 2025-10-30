use std::str::FromStr;

use crate::{jupiter::program::Jupiter, VaultAccount};
use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

pub fn jupiter_program_id() -> Pubkey {
    Pubkey::from_str("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4").unwrap()
}

#[derive(Accounts)]
pub struct JupSwap<'info> {
    #[account(
        mut,
        seeds = [b"vault".as_ref(), signer.key().as_ref(), vault_account.token_x_mint.as_ref(), vault_account.token_y_mint.as_ref()],
        bump
    )]
    pub vault_account: Account<'info, VaultAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,

    pub input_mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = input_mint,
        associated_token::authority = vault_account,
        associated_token::token_program = input_token_program
    )]
    pub vault_input_token_account: InterfaceAccount<'info, TokenAccount>,
    pub input_token_program: Interface<'info, TokenInterface>,

    pub output_mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = output_mint,
        associated_token::authority = vault_account,
        associated_token::token_program = output_token_program
    )]
    pub vault_output_token_account: InterfaceAccount<'info, TokenAccount>,
    pub output_token_program: Interface<'info, TokenInterface>,

    pub jupiter_program: Program<'info, Jupiter>,
}

pub fn jup_swap<'a, 'b, 'c, 'info>(
    ctx: Context<'a, 'b, 'c, 'info, JupSwap<'info>>,
    data: Vec<u8>,
) -> Result<()> {
    let accounts: Vec<AccountMeta> = ctx
        .remaining_accounts
        .iter()
        .map(|acc| {
            let is_signer = acc.key == &ctx.accounts.vault_account.key();
            AccountMeta {
                pubkey: *acc.key,
                is_signer,
                is_writable: acc.is_writable,
            }
        })
        .collect();

    let accounts_infos: Vec<AccountInfo> = ctx
        .remaining_accounts
        .iter()
        .map(|acc| AccountInfo { ..acc.clone() })
        .collect();

    let signer = ctx.accounts.signer.key();
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"vault",
        signer.as_ref(),
        ctx.accounts.vault_account.token_x_mint.as_ref(),
        ctx.accounts.vault_account.token_y_mint.as_ref(),
        &[ctx.bumps.vault_account],
    ]];

    invoke_signed(
        &Instruction {
            program_id: ctx.accounts.jupiter_program.key(),
            accounts,
            data,
        },
        &accounts_infos,
        signer_seeds,
    )?;

    Ok(())
}
