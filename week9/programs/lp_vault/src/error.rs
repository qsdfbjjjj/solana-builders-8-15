use anchor_lang::prelude::*;

#[error_code]
pub enum TreasuryError {
    #[msg("Сумма должна быть больше нуля")]
    ZeroAmount,
    #[msg("Депозит слишком мал: LP-токенов вышло бы 0")]
    LpTooSmall,
    #[msg("Переполнение при расчёте")]
    MathOverflow,
}
