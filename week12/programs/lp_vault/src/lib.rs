//! Liquidity Vault — учебный DeFi-treasury на Solana.
//!
//! Недели 8–12: каркас, депозит, вывод через CPI, swap через Raydium CLMM. Программа сама владеет деньгами через PDA:
//! настройки treasury, LP-токен, хранилище токенов и карточка пользователя.

use anchor_lang::prelude::*;

pub mod error;
pub mod instructions;
pub mod raydium;
pub mod state;

pub use instructions::*;
pub use state::*;

declare_id!("HKYpREVAF7cpu4N2n1bvrkGNu5KEYFp8KwPbCbveNucR");

#[program]
pub mod lp_vault {
    use super::*;

    /// Один раз создаёт настройки treasury, LP-токен и хранилище токенов.
    pub fn open_treasury(ctx: Context<OpenTreasury>) -> Result<()> {
        instructions::open_treasury::handler(ctx)
    }

    /// Пользователь создаёт свою карточку («открывает позицию»).
    pub fn register_member(ctx: Context<RegisterMember>) -> Result<()> {
        instructions::register_member::handler(ctx)
    }

    /// Пользователь вносит токены и получает LP-токены — свою долю в treasury.
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    /// Пользователь возвращает LP-токены и забирает свою долю токенов.
    pub fn withdraw(ctx: Context<Withdraw>, lp: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, lp)
    }

    /// Админ один раз задаёт второй токен пары и создаёт для него хранилище treasury.
    pub fn set_pair_token(ctx: Context<SetPairToken>) -> Result<()> {
        instructions::market::handle_set_pair_token(ctx)
    }

    /// Неделя 12: treasury меняет токены через пул Raydium CLMM (amount_in = u64::MAX — весь баланс).
    pub fn swap<'info>(ctx: Context<'info, Swap<'info>>, amount_in: u64, min_amount_out: u64, a_to_b: bool) -> Result<()> {
        instructions::market::handle_swap(ctx, amount_in, min_amount_out, a_to_b)
    }

    /// Вернуть treasury в обычный режим, когда всё снова в TOKEN_A.
    pub fn resync(ctx: Context<Resync>) -> Result<()> {
        instructions::market::handle_resync(ctx)
    }
}
