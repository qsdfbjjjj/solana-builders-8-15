use anchor_lang::prelude::*;

use crate::state::*;

#[derive(Accounts)]
pub struct RegisterMember<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub treasury: Account<'info, Treasury>,

    /// Адрес карточки вычисляется из treasury и пользователя, поэтому у одного
    /// пользователя в одном treasury она может быть только одна.
    #[account(
        init,
        payer = user,
        space = 8 + Member::INIT_SPACE,
        seeds = [MEMBER_SEED, treasury.key().as_ref(), user.key().as_ref()],
        bump
    )]
    pub member: Account<'info, Member>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RegisterMember>) -> Result<()> {
    let c = &mut ctx.accounts.member;
    c.treasury = ctx.accounts.treasury.key();
    c.owner = ctx.accounts.user.key();
    c.contributed = 0;
    c.lp = 0;
    c.bump = ctx.bumps.member;
    Ok(())
}
