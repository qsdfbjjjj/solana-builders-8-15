use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::state::*;

#[derive(Accounts)]
pub struct OpenTreasury<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub token_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        space = 8 + Treasury::INIT_SPACE,
        seeds = [TREASURY_SEED, token_mint.key().as_ref()],
        bump
    )]
    pub treasury: Box<Account<'info, Treasury>>,

    /// Хранилище: токен-аккаунт, которым владеет PDA treasury.
    #[account(
        init,
        payer = admin,
        seeds = [RESERVE_SEED, token_mint.key().as_ref()],
        bump,
        token::mint = token_mint,
        token::authority = treasury,
        token::token_program = token_program,
    )]
    pub reserve_a: Box<InterfaceAccount<'info, TokenAccount>>,

    /// LP-токен: выпускать его может только PDA treasury.
    #[account(
        init,
        payer = admin,
        seeds = [LP_MINT_SEED, token_mint.key().as_ref()],
        bump,
        mint::decimals = 6,
        mint::authority = treasury,
        mint::token_program = token_program,
    )]
    pub lp_mint: Box<InterfaceAccount<'info, Mint>>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<OpenTreasury>) -> Result<()> {
    let v = &mut ctx.accounts.treasury;
    v.admin = ctx.accounts.admin.key();
    v.token_mint = ctx.accounts.token_mint.key();
    v.reserve_a = ctx.accounts.reserve_a.key();
    v.lp_mint = ctx.accounts.lp_mint.key();
    v.assets = 0;
    v.lp_supply = 0;
    v.bump = ctx.bumps.treasury;
    v.token_mint_b = Pubkey::default();
    v.reserve_b = Pubkey::default();
    v.deployed = false;
    v.position_nft = Pubkey::default();
    v.position_pool = Pubkey::default();
    Ok(())
}
