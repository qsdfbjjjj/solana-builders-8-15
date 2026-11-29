//! Недели 12–13: treasury работает с Raydium CLMM. Все действия — только админ.
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::Token2022,
    token_interface::{approve, revoke, Approve, Mint, Revoke, TokenAccount, TokenInterface},
};

use crate::{error::TreasuryError, raydium, state::*};

// ───────────────────────── set_pair_token ─────────────────────────

#[derive(Accounts)]
pub struct SetPairToken<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(mut, has_one = admin @ TreasuryError::Unauthorized)]
    pub treasury: Box<Account<'info, Treasury>>,
    pub token_mint_b: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        init,
        payer = admin,
        seeds = [RESERVE_B_SEED, treasury.token_mint.as_ref()],
        bump,
        token::mint = token_mint_b,
        token::authority = treasury,
        token::token_program = token_program,
    )]
    pub reserve_b: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handle_set_pair_token(ctx: Context<SetPairToken>) -> Result<()> {
    let v = &mut ctx.accounts.treasury;
    require!(v.token_mint_b == Pubkey::default(), TreasuryError::PairAlreadySet);
    v.token_mint_b = ctx.accounts.token_mint_b.key();
    v.reserve_b = ctx.accounts.reserve_b.key();
    Ok(())
}

// ───────────────────────── swap (неделя 12) ─────────────────────────

/// Общие аккаунты treasury для работы с пулом.
#[derive(Accounts)]
pub struct Swap<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin @ TreasuryError::Unauthorized,
        has_one = token_mint,
        has_one = reserve_a,
        has_one = reserve_b,
        has_one = token_mint_b,
    )]
    pub treasury: Box<Account<'info, Treasury>>,
    pub token_mint: Box<InterfaceAccount<'info, Mint>>,
    pub token_mint_b: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub reserve_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub reserve_b: Box<InterfaceAccount<'info, TokenAccount>>,

    /// CHECK: проверяется в read_pool (владелец — Raydium CLMM, пара токенов совпадает)
    #[account(mut)]
    pub pool_state: UncheckedAccount<'info>,
    /// CHECK: должен совпадать с pool_state.amm_config
    pub amm_config: UncheckedAccount<'info>,
    /// CHECK: должен совпадать с pool_state.observation_key
    #[account(mut)]
    pub observation_state: UncheckedAccount<'info>,
    /// CHECK: хранилища пула, сверяются с pool_state
    #[account(mut)]
    pub pool_vault_a: UncheckedAccount<'info>,
    /// CHECK: см. выше
    #[account(mut)]
    pub pool_vault_b: UncheckedAccount<'info>,

    /// CHECK: адрес программы Raydium CLMM
    #[account(address = raydium::CLMM_PROGRAM_ID)]
    pub clmm_program: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub token_program_2022: Program<'info, Token2022>,
    /// CHECK: адрес Memo program
    #[account(address = raydium::MEMO_PROGRAM_ID)]
    pub memo_program: UncheckedAccount<'info>,
    // remaining_accounts: tick_array_bitmap_extension + tick arrays по пути обмена
}

/// Проверить, что пул — это пара A/B treasury, и вернуть (vault_a, vault_b) пула в порядке A/B.
fn check_pool(pool: &AccountInfo, mint_a: Pubkey, mint_b: Pubkey, vault_a: Pubkey, vault_b: Pubkey) -> Result<raydium::PoolView> {
    let p = raydium::read_pool(pool)?;
    let ok = (p.mint_0 == mint_a && p.mint_1 == mint_b && p.vault_0 == vault_a && p.vault_1 == vault_b)
        || (p.mint_0 == mint_b && p.mint_1 == mint_a && p.vault_0 == vault_b && p.vault_1 == vault_a);
    require!(ok, TreasuryError::WrongPool);
    Ok(p)
}

pub fn handle_swap<'info>(ctx: Context<'info, Swap<'info>>, amount_in: u64, min_amount_out: u64, a_to_b: bool) -> Result<()> {
    let a = &ctx.accounts;
    let p = check_pool(&a.pool_state, a.token_mint.key(), a.token_mint_b.key(), a.pool_vault_a.key(), a.pool_vault_b.key())?;
    require_keys_eq!(p.amm_config, a.amm_config.key(), TreasuryError::WrongPool);
    require_keys_eq!(p.observation, a.observation_state.key(), TreasuryError::WrongPool);

    let (inp, out, inp_vault, out_vault, inp_mint, out_mint) = if a_to_b {
        (&a.reserve_a, &a.reserve_b, &a.pool_vault_a, &a.pool_vault_b, &a.token_mint, &a.token_mint_b)
    } else {
        (&a.reserve_b, &a.reserve_a, &a.pool_vault_b, &a.pool_vault_a, &a.token_mint_b, &a.token_mint)
    };
    // u64::MAX = весь баланс входного токена в момент выполнения
    let amount = if amount_in == u64::MAX { inp.amount } else { amount_in };
    require!(amount > 0, TreasuryError::ZeroAmount);

    let mint_key = a.token_mint.key();
    let seeds: &[&[u8]] = &[TREASURY_SEED, mint_key.as_ref(), &[a.treasury.bump]];
    raydium::swap_v2(
        &a.treasury.to_account_info(), &a.amm_config, &a.pool_state,
        &inp.to_account_info(), &out.to_account_info(), inp_vault, out_vault, &a.observation_state,
        &a.token_program.to_account_info(), &a.token_program_2022.to_account_info(), &a.memo_program,
        &inp_mint.to_account_info(), &out_mint.to_account_info(),
        ctx.remaining_accounts, amount, min_amount_out, &[seeds],
    )?;

    ctx.accounts.treasury.deployed = true;
    msg!("swap: {} {} через Raydium", amount, if a_to_b { "A→B" } else { "B→A" });
    Ok(())
}

// ───────────────────────── resync ─────────────────────────

#[derive(Accounts)]
pub struct Resync<'info> {
    pub admin: Signer<'info>,
    #[account(mut, has_one = admin @ TreasuryError::Unauthorized, has_one = reserve_a, has_one = reserve_b)]
    pub treasury: Box<Account<'info, Treasury>>,
    pub reserve_a: Box<InterfaceAccount<'info, TokenAccount>>,
    pub reserve_b: Box<InterfaceAccount<'info, TokenAccount>>,
}

/// Вернуть treasury в обычный режим: позиции нет, TOKEN_B = 0, assets = реальный баланс A.
/// Прибыль или убыток от рынка делится между всеми держателями lp автоматически.
pub fn handle_resync(ctx: Context<Resync>) -> Result<()> {
    let v = &mut ctx.accounts.treasury;
    require!(v.position_nft == Pubkey::default(), TreasuryError::PositionOpen);
    require!(ctx.accounts.reserve_b.amount == 0, TreasuryError::TokenBNotZero);
    msg!("sync: assets {} → {}", v.assets, ctx.accounts.reserve_a.amount);
    v.assets = ctx.accounts.reserve_a.amount;
    v.deployed = false;
    Ok(())
}

// ───────────────────────── open_position (неделя 13) ─────────────────────────

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    /// Админ платит ренту за NFT и служебные аккаунты Raydium.
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin @ TreasuryError::Unauthorized,
        has_one = token_mint,
        has_one = token_mint_b,
        has_one = reserve_a,
        has_one = reserve_b,
    )]
    pub treasury: Box<Account<'info, Treasury>>,
    pub token_mint: Box<InterfaceAccount<'info, Mint>>,
    pub token_mint_b: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub reserve_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub reserve_b: Box<InterfaceAccount<'info, TokenAccount>>,

    /// Новый NFT позиции (новый keypair, подписывает).
    #[account(mut)]
    pub position_nft_mint: Signer<'info>,
    /// CHECK: ATA (nft_mint, treasury, Token-2022) — создаёт Raydium
    #[account(mut)]
    pub position_nft_account: UncheckedAccount<'info>,
    /// CHECK: PDA Raydium ["position", nft_mint] — создаёт Raydium
    #[account(mut)]
    pub personal_position: UncheckedAccount<'info>,
    /// CHECK: проверяется в read_pool
    #[account(mut)]
    pub pool_state: UncheckedAccount<'info>,
    /// CHECK: tick arrays — проверяет Raydium по seeds
    #[account(mut)]
    pub tick_array_lower: UncheckedAccount<'info>,
    /// CHECK: см. выше
    #[account(mut)]
    pub tick_array_upper: UncheckedAccount<'info>,
    /// CHECK: сверяется с pool_state
    #[account(mut)]
    pub pool_vault_a: UncheckedAccount<'info>,
    /// CHECK: сверяется с pool_state
    #[account(mut)]
    pub pool_vault_b: UncheckedAccount<'info>,

    /// CHECK: адрес программы Raydium CLMM
    #[account(address = raydium::CLMM_PROGRAM_ID)]
    pub clmm_program: UncheckedAccount<'info>,
    pub rent: Sysvar<'info, Rent>,
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program_2022: Program<'info, Token2022>,
    // remaining_accounts: tick_array_bitmap_extension
}

#[allow(clippy::too_many_arguments)]
pub fn handle_open_position<'info>(
    ctx: Context<'info, OpenPosition<'info>>,
    tick_lower: i32,
    tick_upper: i32,
    tick_array_lower_start: i32,
    tick_array_upper_start: i32,
    amount_a_max: u64,
    amount_b_max: u64,
    base_a: bool,
) -> Result<()> {
    let a = &ctx.accounts;
    require!(a.treasury.position_nft == Pubkey::default(), TreasuryError::PositionAlreadyOpen);
    let p = check_pool(&a.pool_state, a.token_mint.key(), a.token_mint_b.key(), a.pool_vault_a.key(), a.pool_vault_b.key())?;
    let a_is_0 = p.mint_0 == a.token_mint.key();

    let mint_key = a.token_mint.key();
    let bump = a.treasury.bump;
    let seeds: &[&[u8]] = &[TREASURY_SEED, mint_key.as_ref(), &[bump]];

    // Raydium списывает токены от имени payer (админа) → на время вызова даём ему разрешение
    // потратить не больше max с аккаунтов treasury, сразу после — снимаем.
    for (acc, max) in [(&a.reserve_a, amount_a_max), (&a.reserve_b, amount_b_max)] {
        approve(
            CpiContext::new_with_signer(a.token_program.key(), Approve {
                to: acc.to_account_info(), delegate: a.admin.to_account_info(), authority: a.treasury.to_account_info(),
            }, &[seeds]),
            max,
        )?;
    }

    let (acc0, acc1, pv0, pv1, m0, m1) = if a_is_0 {
        (a.reserve_a.to_account_info(), a.reserve_b.to_account_info(), a.pool_vault_a.to_account_info(), a.pool_vault_b.to_account_info(), a.token_mint.to_account_info(), a.token_mint_b.to_account_info())
    } else {
        (a.reserve_b.to_account_info(), a.reserve_a.to_account_info(), a.pool_vault_b.to_account_info(), a.pool_vault_a.to_account_info(), a.token_mint_b.to_account_info(), a.token_mint.to_account_info())
    };
    let (max0, max1) = if a_is_0 { (amount_a_max, amount_b_max) } else { (amount_b_max, amount_a_max) };
    let accs = [
        a.admin.to_account_info(), a.treasury.to_account_info(), a.position_nft_mint.to_account_info(),
        a.position_nft_account.to_account_info(), a.pool_state.to_account_info(),
        a.personal_position.to_account_info(), // protocol_position: устаревшее поле Raydium
        a.tick_array_lower.to_account_info(), a.tick_array_upper.to_account_info(),
        a.personal_position.to_account_info(), acc0, acc1, pv0, pv1,
        a.rent.to_account_info(), a.system_program.to_account_info(), a.token_program.to_account_info(),
        a.associated_token_program.to_account_info(), a.token_program_2022.to_account_info(), m0, m1,
    ];
    raydium::open_position(&accs, ctx.remaining_accounts, &raydium::OpenArgs {
        tick_lower, tick_upper, tick_array_lower_start, tick_array_upper_start,
        amount_0_max: max0, amount_1_max: max1, base_0: base_a == a_is_0,
    })?;

    for acc in [&a.reserve_a, &a.reserve_b] {
        revoke(CpiContext::new_with_signer(a.token_program.key(), Revoke {
            source: acc.to_account_info(), authority: a.treasury.to_account_info(),
        }, &[seeds]))?;
    }

    let nft = a.position_nft_mint.key();
    let pool = a.pool_state.key();
    let v = &mut ctx.accounts.treasury;
    v.position_nft = nft;
    v.position_pool = pool;
    v.deployed = true;
    msg!("open_position: тики {}..{}, NFT {}", tick_lower, tick_upper, nft);
    Ok(())
}

// ───────────────────────── collect_fees / close_position ─────────────────────────

#[derive(Accounts)]
pub struct ManagePosition<'info> {
    /// mut: при close_position админу возвращается рента
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin @ TreasuryError::Unauthorized,
        has_one = token_mint,
        has_one = token_mint_b,
        has_one = reserve_a,
        has_one = reserve_b,
    )]
    pub treasury: Box<Account<'info, Treasury>>,
    pub token_mint: Box<InterfaceAccount<'info, Mint>>,
    pub token_mint_b: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub reserve_a: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub reserve_b: Box<InterfaceAccount<'info, TokenAccount>>,

    /// CHECK: должен совпадать с treasury.position_nft
    #[account(mut, address = treasury.position_nft @ TreasuryError::NoOpenPosition)]
    pub position_nft_mint: UncheckedAccount<'info>,
    /// CHECK: NFT-аккаунт treasury (Raydium проверяет владельца)
    #[account(mut)]
    pub position_nft_account: UncheckedAccount<'info>,
    /// CHECK: проверяется в read_position
    #[account(mut)]
    pub personal_position: UncheckedAccount<'info>,
    /// CHECK: должен совпадать с treasury.position_pool, проверяется в read_pool
    #[account(mut, address = treasury.position_pool @ TreasuryError::NoOpenPosition)]
    pub pool_state: UncheckedAccount<'info>,
    /// CHECK: проверяет Raydium
    #[account(mut)]
    pub tick_array_lower: UncheckedAccount<'info>,
    /// CHECK: проверяет Raydium
    #[account(mut)]
    pub tick_array_upper: UncheckedAccount<'info>,
    /// CHECK: сверяется с pool_state
    #[account(mut)]
    pub pool_vault_a: UncheckedAccount<'info>,
    /// CHECK: сверяется с pool_state
    #[account(mut)]
    pub pool_vault_b: UncheckedAccount<'info>,

    /// CHECK: адрес программы Raydium CLMM
    #[account(address = raydium::CLMM_PROGRAM_ID)]
    pub clmm_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub token_program_2022: Program<'info, Token2022>,
    /// CHECK: адрес Memo program
    #[account(address = raydium::MEMO_PROGRAM_ID)]
    pub memo_program: UncheckedAccount<'info>,
    // remaining_accounts: tick_array_bitmap_extension
}

fn decrease<'info>(ctx: &Context<'info, ManagePosition<'info>>, liquidity: Option<u128>, min_a: u64, min_b: u64) -> Result<u128> {
    let a = &ctx.accounts;
    let p = check_pool(&a.pool_state, a.token_mint.key(), a.token_mint_b.key(), a.pool_vault_a.key(), a.pool_vault_b.key())?;
    let (nft, pool, liq) = raydium::read_position(&a.personal_position)?;
    require_keys_eq!(nft, a.treasury.position_nft, TreasuryError::NoOpenPosition);
    require_keys_eq!(pool, a.pool_state.key(), TreasuryError::NoOpenPosition);
    let liquidity = liquidity.map(|_| liq).unwrap_or(0);
    let a_is_0 = p.mint_0 == a.token_mint.key();

    let (r0, r1, pv0, pv1, m0, m1) = if a_is_0 {
        (a.reserve_a.to_account_info(), a.reserve_b.to_account_info(), a.pool_vault_a.to_account_info(), a.pool_vault_b.to_account_info(), a.token_mint.to_account_info(), a.token_mint_b.to_account_info())
    } else {
        (a.reserve_b.to_account_info(), a.reserve_a.to_account_info(), a.pool_vault_b.to_account_info(), a.pool_vault_a.to_account_info(), a.token_mint_b.to_account_info(), a.token_mint.to_account_info())
    };
    let (min0, min1) = if a_is_0 { (min_a, min_b) } else { (min_b, min_a) };
    let mint_key = a.token_mint.key();
    let seeds: &[&[u8]] = &[TREASURY_SEED, mint_key.as_ref(), &[a.treasury.bump]];
    let accs = [
        a.treasury.to_account_info(), a.position_nft_account.to_account_info(), a.personal_position.to_account_info(),
        a.pool_state.to_account_info(), a.personal_position.to_account_info(), pv0, pv1,
        a.tick_array_lower.to_account_info(), a.tick_array_upper.to_account_info(), r0, r1,
        a.token_program.to_account_info(), a.token_program_2022.to_account_info(), a.memo_program.to_account_info(), m0, m1,
    ];
    raydium::decrease_liquidity(&accs, ctx.remaining_accounts, liquidity, min0, min1, &[seeds])?;
    Ok(liquidity)
}

/// Забрать комиссии позиции в treasury: decrease_liquidity с ликвидностью 0.
pub fn handle_collect_fees<'info>(ctx: Context<'info, ManagePosition<'info>>) -> Result<()> {
    let (a0, b0) = (ctx.accounts.reserve_a.amount, ctx.accounts.reserve_b.amount);
    decrease(&ctx, None, 0, 0)?;
    ctx.accounts.reserve_a.reload()?;
    ctx.accounts.reserve_b.reload()?;
    msg!("collect_fees: +{} A, +{} B", ctx.accounts.reserve_a.amount - a0, ctx.accounts.reserve_b.amount - b0);
    Ok(())
}

/// Вывести всю ликвидность и комиссии в treasury и закрыть позицию. min_* — защита от проскальзывания.
pub fn handle_close_position<'info>(ctx: Context<'info, ManagePosition<'info>>, amount_a_min: u64, amount_b_min: u64) -> Result<()> {
    let liq = decrease(&ctx, Some(0), amount_a_min, amount_b_min)?;
    let a = &ctx.accounts;
    let mint_key = a.token_mint.key();
    let seeds: &[&[u8]] = &[TREASURY_SEED, mint_key.as_ref(), &[a.treasury.bump]];
    raydium::close_position(&[
        a.treasury.to_account_info(), a.position_nft_mint.to_account_info(), a.position_nft_account.to_account_info(),
        a.personal_position.to_account_info(), a.system_program.to_account_info(), a.token_program_2022.to_account_info(),
    ], &[seeds])?;

    // Рента закрытых аккаунтов Raydium пришла на PDA treasury (владелец NFT). Платил её админ —
    // возвращаем всё сверх минимума для хранения Treasury. Аккаунт наш, списывать можем напрямую.
    let vault_info = ctx.accounts.treasury.to_account_info();
    let min = Rent::get()?.minimum_balance(vault_info.data_len());
    let extra = vault_info.lamports().saturating_sub(min);
    if extra > 0 {
        **vault_info.try_borrow_mut_lamports()? -= extra;
        **ctx.accounts.admin.to_account_info().try_borrow_mut_lamports()? += extra;
    }
    let v = &mut ctx.accounts.treasury;
    v.position_nft = Pubkey::default();
    v.position_pool = Pubkey::default();
    msg!("close_position: ликвидность {} выведена, рента {} лампортов → админу", liq, extra);
    Ok(())
}
