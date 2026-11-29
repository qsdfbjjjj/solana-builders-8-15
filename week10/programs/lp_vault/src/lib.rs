//! Liquidity Vault — учебный DeFi-treasury на Solana.
//!
//! Недели 8–10: каркас, депозит и LP-токены, вывод через CPI. Программа сама владеет деньгами через PDA:
//! настройки treasury, LP-токен, хранилище токенов и карточка пользователя.

use anchor_lang::prelude::*;

pub mod error;
pub mod instructions;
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
}
