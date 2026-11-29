//! Liquidity Vault — учебный DeFi-treasury на Solana.
//!
//! Недели 8–13: каркас, депозит, вывод через CPI, swap и позиция в Raydium CLMM. Программа сама владеет деньгами через PDA:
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

    /// Неделя 13: открыть позицию Raydium CLMM в диапазоне [tick_lower, tick_upper].
    #[allow(clippy::too_many_arguments)]
    pub fn open_position<'info>(
        ctx: Context<'info, OpenPosition<'info>>,
        tick_lower: i32, tick_upper: i32, tick_array_lower_start: i32, tick_array_upper_start: i32,
        amount_a_max: u64, amount_b_max: u64, base_a: bool,
    ) -> Result<()> {
        instructions::market::handle_open_position(ctx, tick_lower, tick_upper, tick_array_lower_start, tick_array_upper_start, amount_a_max, amount_b_max, base_a)
    }

    /// Забрать накопленные комиссии позиции в treasury.
    pub fn collect_fees<'info>(ctx: Context<'info, ManagePosition<'info>>) -> Result<()> {
        instructions::market::handle_collect_fees(ctx)
    }

    /// Вывести всю ликвидность и закрыть позицию.
    pub fn close_position<'info>(ctx: Context<'info, ManagePosition<'info>>, amount_a_min: u64, amount_b_min: u64) -> Result<()> {
        instructions::market::handle_close_position(ctx, amount_a_min, amount_b_min)
    }
}
