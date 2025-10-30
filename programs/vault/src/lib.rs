// https://github.com/coral-xyz/anchor/issues/3401#issuecomment-2513466441
#![allow(unexpected_cfgs)]
use anchor_lang::prelude::*;

pub mod instructions;
pub use instructions::*;

pub mod program_accounts;
pub use program_accounts::*;

declare_program!(jupiter);

declare_id!("2SBPDVA1GY2oW3BHkoht4V6ryBM7hAcejoeWdTm1RUea");

#[program]
pub mod vault {

    use super::*;

    pub fn initialize<'a, 'b, 'c, 'info>(
        ctx: Context<'a, 'b, 'c, 'info, Initialize<'info>>,
        amount_x: u64,
        amount_y: u64,
    ) -> Result<()> {
        instructions::initialize::initialize(ctx, amount_x, amount_y)
    }

    pub fn jup_swap<'a, 'b, 'c, 'info>(
        ctx: Context<'a, 'b, 'c, 'info, JupSwap<'info>>,
        data: Vec<u8>,
    ) -> Result<()> {
        instructions::swap::jup_swap(ctx, data)
    }
}
