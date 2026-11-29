//! Вызовы Raydium CLMM напрямую через CPI (без отдельного крейта).
//!
//! Инструкция Anchor = 8 байт дискриминатора sha256("global:<имя>")[..8] + аргументы в Borsh.
//! Порядок аккаунтов — как в программе Raydium CLMM.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::{AccountMeta, Instruction}, program::invoke_signed};

/// Raydium CLMM в devnet.
pub const CLMM_PROGRAM_ID: Pubkey = pubkey!("DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH");
pub const MEMO_PROGRAM_ID: Pubkey = pubkey!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");

const SWAP_V2: [u8; 8] = [43, 4, 237, 11, 26, 201, 30, 98];
const OPEN_POSITION_T22: [u8; 8] = [77, 255, 174, 82, 125, 29, 201, 46];
const DECREASE_LIQUIDITY_V2: [u8; 8] = [58, 127, 188, 62, 79, 82, 196, 96];
const CLOSE_POSITION: [u8; 8] = [123, 134, 81, 0, 49, 68, 98, 98];

/// Поля PoolState, которые нам нужны (zero-copy, смещения после 8 байт дискриминатора).
pub struct PoolView {
    pub amm_config: Pubkey,
    pub mint_0: Pubkey,
    pub mint_1: Pubkey,
    pub vault_0: Pubkey,
    pub vault_1: Pubkey,
    pub observation: Pubkey,
}

fn key_at(d: &[u8], off: usize) -> Pubkey {
    Pubkey::new_from_array(d[off..off + 32].try_into().unwrap())
}

pub fn read_pool(pool: &AccountInfo) -> Result<PoolView> {
    require_keys_eq!(*pool.owner, CLMM_PROGRAM_ID, crate::error::TreasuryError::WrongPool);
    let d = pool.try_borrow_data()?;
    require!(d.len() > 233, crate::error::TreasuryError::WrongPool);
    Ok(PoolView {
        amm_config: key_at(&d, 9),
        mint_0: key_at(&d, 73),
        mint_1: key_at(&d, 105),
        vault_0: key_at(&d, 137),
        vault_1: key_at(&d, 169),
        observation: key_at(&d, 201),
    })
}

/// Поля PersonalPositionState: nft_mint, pool_id, liquidity.
pub fn read_position(pos: &AccountInfo) -> Result<(Pubkey, Pubkey, u128)> {
    require_keys_eq!(*pos.owner, CLMM_PROGRAM_ID, crate::error::TreasuryError::NoOpenPosition);
    let d = pos.try_borrow_data()?;
    require!(d.len() >= 97, crate::error::TreasuryError::NoOpenPosition);
    Ok((key_at(&d, 9), key_at(&d, 41), u128::from_le_bytes(d[81..97].try_into().unwrap())))
}

fn meta(a: &AccountInfo, writable: bool, signer: bool) -> AccountMeta {
    if writable { AccountMeta::new(*a.key, signer) } else { AccountMeta::new_readonly(*a.key, signer) }
}

fn call<'info>(
    data: Vec<u8>,
    metas: Vec<AccountMeta>,
    infos: Vec<AccountInfo<'info>>,
    signer: &[&[&[u8]]],
) -> Result<()> {
    let ix = Instruction { program_id: CLMM_PROGRAM_ID, accounts: metas, data };
    invoke_signed(&ix, &infos, signer).map_err(Into::into)
}

/// swap_v2(amount, other_amount_threshold, sqrt_price_limit_x64 = 0, is_base_input = true)
#[allow(clippy::too_many_arguments)]
pub fn swap_v2<'info>(
    payer: &AccountInfo<'info>,
    amm_config: &AccountInfo<'info>,
    pool: &AccountInfo<'info>,
    input_account: &AccountInfo<'info>,
    output_account: &AccountInfo<'info>,
    input_vault: &AccountInfo<'info>,
    output_vault: &AccountInfo<'info>,
    observation: &AccountInfo<'info>,
    token_program: &AccountInfo<'info>,
    token_program_2022: &AccountInfo<'info>,
    memo: &AccountInfo<'info>,
    input_mint: &AccountInfo<'info>,
    output_mint: &AccountInfo<'info>,
    remaining: &[AccountInfo<'info>],
    amount_in: u64,
    min_out: u64,
    signer: &[&[&[u8]]],
) -> Result<()> {
    let mut data = SWAP_V2.to_vec();
    data.extend_from_slice(&amount_in.to_le_bytes());
    data.extend_from_slice(&min_out.to_le_bytes());
    data.extend_from_slice(&0u128.to_le_bytes());
    data.push(1);
    let mut metas = vec![
        meta(payer, false, true), meta(amm_config, false, false), meta(pool, true, false),
        meta(input_account, true, false), meta(output_account, true, false),
        meta(input_vault, true, false), meta(output_vault, true, false), meta(observation, true, false),
        meta(token_program, false, false), meta(token_program_2022, false, false), meta(memo, false, false),
        meta(input_mint, false, false), meta(output_mint, false, false),
    ];
    let mut infos = vec![
        payer.clone(), amm_config.clone(), pool.clone(), input_account.clone(), output_account.clone(),
        input_vault.clone(), output_vault.clone(), observation.clone(), token_program.clone(),
        token_program_2022.clone(), memo.clone(), input_mint.clone(), output_mint.clone(),
    ];
    for r in remaining {
        metas.push(meta(r, true, false));
        infos.push(r.clone());
    }
    call(data, metas, infos, signer)
}

pub struct OpenArgs {
    pub tick_lower: i32,
    pub tick_upper: i32,
    pub tick_array_lower_start: i32,
    pub tick_array_upper_start: i32,
    pub amount_0_max: u64,
    pub amount_1_max: u64,
    pub base_0: bool,
}

/// open_position_with_token22_nft: payer — админ (платит ренту и подписывает списание токенов
/// как delegate), position_nft_owner — PDA treasury.
pub fn open_position<'info>(accs: &[AccountInfo<'info>; 20], remaining: &[AccountInfo<'info>], a: &OpenArgs) -> Result<()> {
    let mut data = OPEN_POSITION_T22.to_vec();
    for v in [a.tick_lower, a.tick_upper, a.tick_array_lower_start, a.tick_array_upper_start] {
        data.extend_from_slice(&v.to_le_bytes());
    }
    data.extend_from_slice(&0u128.to_le_bytes()); // liquidity = 0 → считает Raydium от base
    data.extend_from_slice(&a.amount_0_max.to_le_bytes());
    data.extend_from_slice(&a.amount_1_max.to_le_bytes());
    data.push(0); // with_metadata = false
    data.extend_from_slice(&[1, a.base_0 as u8]); // Option<bool> = Some(base_0)
    // payer, nft_owner, nft_mint, nft_account, pool, protocol_position, tick_lower, tick_upper,
    // personal_position, token_account_0, token_account_1, vault_0, vault_1, rent, system,
    // token_program, ata_program, token_program_2022, vault_0_mint, vault_1_mint
    let w = [true, false, true, true, true, false, true, true, true, true, true, true, true, false, false, false, false, false, false, false];
    let s = [true, false, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false];
    let mut metas: Vec<AccountMeta> = (0..20).map(|i| meta(&accs[i], w[i], s[i])).collect();
    let mut infos: Vec<AccountInfo> = accs.to_vec();
    for r in remaining {
        metas.push(meta(r, true, false));
        infos.push(r.clone());
    }
    call(data, metas, infos, &[])
}

/// decrease_liquidity_v2: nft_owner = PDA treasury. liquidity = 0 → только забрать комиссии.
pub fn decrease_liquidity<'info>(
    accs: &[AccountInfo<'info>; 16],
    remaining: &[AccountInfo<'info>],
    liquidity: u128,
    amount_0_min: u64,
    amount_1_min: u64,
    signer: &[&[&[u8]]],
) -> Result<()> {
    let mut data = DECREASE_LIQUIDITY_V2.to_vec();
    data.extend_from_slice(&liquidity.to_le_bytes());
    data.extend_from_slice(&amount_0_min.to_le_bytes());
    data.extend_from_slice(&amount_1_min.to_le_bytes());
    // nft_owner, nft_account, personal_position, pool, protocol_position, vault_0, vault_1,
    // tick_lower, tick_upper, recipient_0, recipient_1, token_program, token_program_2022, memo, mint_0, mint_1
    let w = [false, false, true, true, false, true, true, true, true, true, true, false, false, false, false, false];
    let mut metas: Vec<AccountMeta> = (0..16).map(|i| meta(&accs[i], w[i], i == 0)).collect();
    let mut infos: Vec<AccountInfo> = accs.to_vec();
    for r in remaining {
        metas.push(meta(r, true, false));
        infos.push(r.clone());
    }
    call(data, metas, infos, signer)
}

/// close_position: nft_owner = PDA treasury, token_program = Token-2022 (NFT позиции на Token-2022).
pub fn close_position<'info>(accs: &[AccountInfo<'info>; 6], signer: &[&[&[u8]]]) -> Result<()> {
    // nft_owner, nft_mint, nft_account, personal_position, system, token_program
    let w = [true, true, true, true, false, false];
    let metas: Vec<AccountMeta> = (0..6).map(|i| meta(&accs[i], w[i], i == 0)).collect();
    call(CLOSE_POSITION.to_vec(), metas, accs.to_vec(), signer)
}
