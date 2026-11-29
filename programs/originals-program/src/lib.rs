use anchor_lang::prelude::*;

declare_id!("rLq244jjwGJpC4gBG9vqnxqk9bqWJGSBPuq8S6Myz4f"); // Replaced after anchor build/keys sync

#[program]
pub mod originals_badges {
    use super::*;

    pub fn mint_badge(ctx: Context<MintBadge>, streak_days: u16) -> Result<()> {
        require!(
            matches!(streak_days, 3 | 7 | 14 | 30),
            BadgeError::InvalidMilestone
        );

        let badge = &mut ctx.accounts.badge;
        badge.owner = ctx.accounts.owner.key();
        badge.streak_days = streak_days;
        badge.minted_at = Clock::get()?.unix_timestamp;
        badge.bump = ctx.bumps.badge;

        msg!(
            "Originals {}-day streak badge minted for {}",
            streak_days,
            badge.owner
        );
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(streak_days: u16)]
pub struct MintBadge<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + StreakBadge::INIT_SPACE,
        seeds = [b"badge", owner.key().as_ref(), &streak_days.to_le_bytes()],
        bump
    )]
    pub badge: Account<'info, StreakBadge>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct StreakBadge {
    pub owner: Pubkey,
    pub streak_days: u16,
    pub minted_at: i64,
    pub bump: u8,
}

#[error_code]
pub enum BadgeError {
    #[msg("Streak milestone must be 3, 7, 14, or 30 days.")]
    InvalidMilestone,
}
