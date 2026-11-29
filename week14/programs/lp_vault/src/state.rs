use anchor_lang::prelude::*;

pub const TREASURY_SEED: &[u8] = b"treasury";
pub const RESERVE_SEED: &[u8] = b"reserve_a";
pub const LP_MINT_SEED: &[u8] = b"lp_mint";
pub const MEMBER_SEED: &[u8] = b"member";
pub const RESERVE_B_SEED: &[u8] = b"reserve_b";

/// Настройки treasury. PDA: ["treasury", token_mint].
#[account]
#[derive(InitSpace)]
pub struct Treasury {
    /// Администратор (платит за создание, позже управляет средствами).
    pub admin: Pubkey,
    /// Токен, который принимает treasury.
    pub token_mint: Pubkey,
    /// Хранилище токенов (его владелец — PDA treasury).
    pub reserve_a: Pubkey,
    /// LP-токен (mint authority — PDA treasury).
    pub lp_mint: Pubkey,
    /// Сколько токенов treasury считает своими.
    pub assets: u64,
    /// Сколько LP-токенов выпущено.
    pub lp_supply: u64,
    pub bump: u8,
    /// Неделя 12: второй токен пары (TOKEN_B пула) и его хранилище.
    pub token_mint_b: Pubkey,
    pub reserve_b: Pubkey,
    /// Деньги «в рынке» (был swap или открыта позиция): депозит и вывод на паузе.
    pub deployed: bool,
    /// Неделя 13: NFT открытой позиции Raydium (Pubkey::default() — позиции нет).
    pub position_nft: Pubkey,
    pub position_pool: Pubkey,
}

/// Карточка пользователя. PDA: ["member", treasury, owner].
#[account]
#[derive(InitSpace)]
pub struct Member {
    pub treasury: Pubkey,
    pub owner: Pubkey,
    /// Сколько токенов пользователь внёс и ещё не забрал.
    pub contributed: u64,
    /// Сколько LP-токенов он получил и ещё не вернул.
    pub lp: u64,
    pub bump: u8,
}
