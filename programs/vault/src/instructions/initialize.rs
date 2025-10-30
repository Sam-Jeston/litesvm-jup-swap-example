use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_2022::TransferChecked, token_interface};

use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::VaultAccount;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + VaultAccount::INIT_SPACE,
        seeds = [b"vault".as_ref(), signer.key().as_ref(), token_x_mint.key().as_ref(), token_y_mint.key().as_ref()],
        bump
    )]
    pub vault_account: Account<'info, VaultAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
    pub token_x_mint: InterfaceAccount<'info, Mint>,
    pub token_x_program: Interface<'info, TokenInterface>,
    #[account(
        init,
        payer = signer,
        associated_token::mint = token_x_mint,
        associated_token::authority = vault_account,
        associated_token::token_program = token_x_program
    )]
    pub token_x_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_y_mint: InterfaceAccount<'info, Mint>,
    pub token_y_program: Interface<'info, TokenInterface>,
    #[account(
        init,
        payer = signer,
        associated_token::mint = token_y_mint,
        associated_token::authority = vault_account,
        associated_token::token_program = token_y_program
    )]
    pub token_y_ata: InterfaceAccount<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,

    #[account(mut)]
    pub vault_owner_token_x: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub vault_owner_token_y: InterfaceAccount<'info, TokenAccount>,
}

pub fn initialize<'a, 'b, 'c, 'info>(
    ctx: Context<'a, 'b, 'c, 'info, Initialize<'info>>,
    amount_x: u64,
    amount_y: u64,
) -> Result<()> {
    ctx.accounts.vault_account.token_x_mint = ctx.accounts.token_x_mint.key();
    ctx.accounts.vault_account.token_y_mint = ctx.accounts.token_y_mint.key();
    ctx.accounts.vault_account.owner = ctx.accounts.signer.key();

    if amount_x > 0 {
        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_x_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.vault_owner_token_x.to_account_info(),
                    to: ctx.accounts.token_x_ata.to_account_info(),
                    authority: ctx.accounts.signer.to_account_info(),
                    mint: ctx.accounts.token_x_mint.to_account_info(),
                },
            ),
            amount_x,
            ctx.accounts.token_x_mint.decimals,
        )?;
    }

    if amount_y > 0 {
        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_y_program.to_account_info(),
                TransferChecked {
                    from: ctx.accounts.vault_owner_token_y.to_account_info(),
                    to: ctx.accounts.token_y_ata.to_account_info(),
                    authority: ctx.accounts.signer.to_account_info(),
                    mint: ctx.accounts.token_y_mint.to_account_info(),
                },
            ),
            amount_y,
            ctx.accounts.token_y_mint.decimals,
        )?;
    }

    Ok(())
}
