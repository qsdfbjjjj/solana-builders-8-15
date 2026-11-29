use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    mint_to, transfer_checked, Mint, MintTo, TokenAccount, TokenInterface, TransferChecked,
};

use crate::{error::TreasuryError, state::*};

#[derive(Accounts)]
pub struct Deposit<'info> {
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

    /// Без карточки депозит невозможен: аккаунт по этим seeds должен существовать.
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

    #[account(mut, token::mint = token_mint, token::authority = user)]
    pub user_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, token::mint = lp_mint)]
    pub user_lp_account: Box<InterfaceAccount<'info, TokenAccount>>,

    pub token_program: Interface<'info, TokenInterface>,
}

/// Сколько LP-токенов положено за `amount` токенов.
/// Первый вкладчик — 1:1, дальше пропорционально доле в котле.
pub fn shares_for_deposit(amount: u64, assets: u64, lp_supply: u64) -> Result<u64> {
    if lp_supply == 0 || assets == 0 {
        return Ok(amount);
    }
    let s = (amount as u128)
        .checked_mul(lp_supply as u128)
        .ok_or(TreasuryError::MathOverflow)?
        / assets as u128;
    u64::try_from(s).map_err(|_| TreasuryError::MathOverflow.into())
}

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    require!(amount > 0, TreasuryError::ZeroAmount);
    let v = &ctx.accounts.treasury;
    require!(!v.deployed, TreasuryError::Deployed);
    let lp = shares_for_deposit(amount, v.assets, v.lp_supply)?;
    require!(lp > 0, TreasuryError::LpTooSmall);

    // 1. Токены пользователя → хранилище treasury (подписывает пользователь)
    transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.user_token_account.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.reserve_a.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        amount,
        ctx.accounts.token_mint.decimals,
    )?;

    // 2. Treasury выпускает LP-токены (подписывает PDA treasury через seeds)
    let mint_key = ctx.accounts.token_mint.key();
    let seeds: &[&[u8]] = &[TREASURY_SEED, mint_key.as_ref(), &[v.bump]];
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            MintTo {
                mint: ctx.accounts.lp_mint.to_account_info(),
                to: ctx.accounts.user_lp_account.to_account_info(),
                authority: ctx.accounts.treasury.to_account_info(),
            },
            &[seeds],
        ),
        lp,
    )?;

    // 3. Учёт
    let v = &mut ctx.accounts.treasury;
    v.assets = v.assets.checked_add(amount).ok_or(TreasuryError::MathOverflow)?;
    v.lp_supply = v.lp_supply.checked_add(lp).ok_or(TreasuryError::MathOverflow)?;
    let c = &mut ctx.accounts.member;
    c.contributed = c.contributed.checked_add(amount).ok_or(TreasuryError::MathOverflow)?;
    c.lp = c.lp.checked_add(lp).ok_or(TreasuryError::MathOverflow)?;

    msg!("deposit: {} токенов → {} lp", amount, lp);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::shares_for_deposit;
    #[test]
    fn first_deposit_is_one_to_one() {
        assert_eq!(shares_for_deposit(100, 0, 0).unwrap(), 100);
    }
    #[test]
    fn later_deposit_is_proportional() {
        // пример из методички: 1100 токенов, 1000 lp, вносит 110 → 100 lp
        assert_eq!(shares_for_deposit(110, 1100, 1000).unwrap(), 100);
    }
}
