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
}
