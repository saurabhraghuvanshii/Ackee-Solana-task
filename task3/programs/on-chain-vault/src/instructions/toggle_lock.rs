//-------------------------------------------------------------------------------
///
/// TASK: Toggle the lock state of the vault (on/off)
/// 
/// Requirements:
/// - Only vault_authority can toggle lock
/// - Flip the boolean `locked`
/// - Emit ToggleLockEvent
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::ToggleLockEvent;

#[derive(Accounts)]
pub struct ToggleLock<'info> {
    pub vault_authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump,
        has_one = vault_authority @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, Vault>,
}

pub fn _toggle_lock(ctx: Context<ToggleLock>) -> Result<()> {
    let vault = &mut ctx.accounts.vault;

    vault.locked = !vault.locked;

    emit!(ToggleLockEvent {
        locked: vault.locked,
        vault: vault.key(),
        vault_authority: ctx.accounts.vault_authority.key(),
    });

    Ok(())
}
