//-------------------------------------------------------------------------------
///
/// TASK: Implement the deposit functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;
use crate::errors::VaultError;
use crate::events::DepositEvent;
use crate::state::Vault;

#[derive(Accounts)]

pub struct Deposit<'info> {
    // TODO: Add required accounts and constraints
     #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    // TODO: Implement deposit functionality
    let vault = &ctx.accounts.vault;

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let user_balance = ctx.accounts.user.lamports();
    let min_balance_for_rent_exemption = 5000; // Rough estimate for transaction fees

    if user_balance < amount.checked_add(min_balance_for_rent_exemption).unwrap() {
        return Err(VaultError::InsufficientBalance.into());
    }

    // Transfer lamports from user to vault using CPI
    let ix = transfer(
        &ctx.accounts.user.key(),
        &ctx.accounts.vault.key(),
        amount,
    );

    invoke(
        &ix,
        &[
            ctx.accounts.user.to_account_info(),
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    // Emit deposit event
    emit!(DepositEvent {
        amount,
        user: ctx.accounts.user.key(),
        vault: vault.key(),
    });

    Ok(())
    //todo!()
}