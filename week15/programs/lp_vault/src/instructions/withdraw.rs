use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    burn, transfer_checked, Burn, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::{error::TreasuryError, state::*};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [TREASURY_SEED, token_mint.key().as_ref()],
        bump = treasury.bump,
        has_one = token_mint,
        has_one = reserve_a,
        has_one = lp_mint,
    )]
    pub treasury: Box<Account<'info, Treasury>>,

    #[account(
        mut,
        seeds = [MEMBER_SEED, treasury.key().as_ref(), user.key().as_ref()],
        bump = member.bump,
    )]
    pub member: Box<Account<'info, Member>>,

    pub token_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub lp_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub reserve_a: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(mut, token::mint = token_mint)]
    pub user_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, token::mint = lp_mint, token::authority = user)]
    pub user_lp_account: Box<InterfaceAccount<'info, TokenAccount>>,

    pub token_program: Interface<'info, TokenInterface>,
}

/// Сколько токенов положено за `lp`: доля lp × всё, что лежит в treasury.
pub fn tokens_for_shares(lp: u64, assets: u64, lp_supply: u64) -> Result<u64> {
    require!(lp_supply > 0, TreasuryError::NoLiquidity);
    let t = (lp as u128)
        .checked_mul(assets as u128)
        .ok_or(TreasuryError::MathOverflow)?
        / lp_supply as u128;
    u64::try_from(t).map_err(|_| TreasuryError::MathOverflow.into())
}

pub fn handler(ctx: Context<Withdraw>, lp: u64) -> Result<()> {
    require!(lp > 0, TreasuryError::ZeroAmount);
    let v = &ctx.accounts.treasury;
    require!(!v.deployed, TreasuryError::Deployed);
    let amount = tokens_for_shares(lp, v.assets, v.lp_supply)?;
    require!(amount > 0, TreasuryError::WithdrawTooSmall);

    // 1. CPI в Token program: burn — сжигаем lp пользователя (подписывает пользователь)
    burn(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            Burn {
                mint: ctx.accounts.lp_mint.to_account_info(),
                from: ctx.accounts.user_lp_account.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        lp,
    )?;

    // 2. CPI в Token program: transfer из хранилища — подписывает PDA treasury (invoke_signed)
    let mint_key = ctx.accounts.token_mint.key();
    let seeds: &[&[u8]] = &[TREASURY_SEED, mint_key.as_ref(), &[v.bump]];
    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.reserve_a.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.treasury.to_account_info(),
            },
            &[seeds],
        ),
        amount,
        ctx.accounts.token_mint.decimals,
    )?;

    // 3. Учёт
    let v = &mut ctx.accounts.treasury;
    v.assets = v.assets.checked_sub(amount).ok_or(TreasuryError::MathOverflow)?;
    v.lp_supply = v.lp_supply.checked_sub(lp).ok_or(TreasuryError::MathOverflow)?;
    let c = &mut ctx.accounts.member;
    c.lp = c.lp.saturating_sub(lp);
    c.contributed = c.contributed.saturating_sub(amount);

    msg!("withdraw: {} lp → {} токенов", lp, amount);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::tokens_for_shares;
    #[test]
    fn proportional_withdraw() {
        assert_eq!(tokens_for_shares(50, 150, 150).unwrap(), 50);
        // treasury заработал: 1100 токенов на 1000 lp → 100 lp стоят 110
        assert_eq!(tokens_for_shares(100, 1100, 1000).unwrap(), 110);
    }
}
