use anchor_lang::prelude::*;

#[error_code]
pub enum TreasuryError {
    #[msg("Сумма должна быть больше нуля")]
    ZeroAmount,
    #[msg("Депозит слишком мал: LP-токенов вышло бы 0")]
    LpTooSmall,
    #[msg("В treasury нет lp")]
    NoLiquidity,
    #[msg("Вывод слишком мал: токенов вышло бы 0")]
    WithdrawTooSmall,
    #[msg("Переполнение при расчёте")]
    MathOverflow,
    #[msg("Только администратор treasury")]
    Unauthorized,
    #[msg("Пара токенов уже задана")]
    PairAlreadySet,
    #[msg("Пара токенов ещё не задана")]
    PairNotSet,
    #[msg("Пул не той пары или не той программы")]
    WrongPool,
    #[msg("Средства treasury в рынке: депозит и вывод на паузе")]
    Deployed,
    #[msg("На treasury ещё есть TOKEN_B")]
    TokenBNotZero,
    #[msg("Позиция уже открыта")]
    PositionAlreadyOpen,
    #[msg("Позиция открыта — сначала закройте её")]
    PositionOpen,
    #[msg("Нет открытой позиции (или это чужая позиция)")]
    NoOpenPosition,
}
