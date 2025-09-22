//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,

    #[account(
        mut,
        has_one = vault_authority @ VaultError::Unauthorized
    )]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let authority = &ctx.accounts.vault_authority;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let vault_balance = **vault.to_account_info().lamports.borrow();
    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    invoke(
        &transfer(&vault.key(), &authority.key(), amount),
        &[
            vault.to_account_info(),
            authority.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    emit!(WithdrawEvent {
        amount,
        vault_authority: authority.key(),
        vault: vault.key(),
    });

    Ok(())
}