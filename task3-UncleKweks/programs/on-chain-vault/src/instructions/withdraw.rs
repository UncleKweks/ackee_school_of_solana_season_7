use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    // TODO: Add required accounts and constraints
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(
        mut,
        has_one = vault_authority,
        seeds = [b"vault", vault.vault_authority.as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    // TODO: Implement withdraw functionality
    let vault = &ctx.accounts.vault;

    // Check if vault is locked
    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    // Check if vault has enough balance
    let vault_balance = ctx.accounts.vault.to_account_info().lamports();
    let rent_minimum =
        Rent::get()?.minimum_balance(ctx.accounts.vault.to_account_info().data_len());

    // Ensure we don't withdraw below rent-exempt minimum
    if vault_balance < amount.checked_add(rent_minimum).unwrap() {
        return Err(VaultError::InsufficientBalance.into());
    }

    // Transfer lamports from vault to vault authority
    **ctx
        .accounts
        .vault
        .to_account_info()
        .try_borrow_mut_lamports()? = vault_balance
        .checked_sub(amount)
        .ok_or(VaultError::InsufficientBalance)?;

    **ctx
        .accounts
        .vault_authority
        .to_account_info()
        .try_borrow_mut_lamports()? = ctx
        .accounts
        .vault_authority
        .lamports()
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;

    // Emit withdraw event
    emit!(WithdrawEvent {
        amount,
        vault: vault.key(),
        vault_authority: ctx.accounts.vault_authority.key(),
    });
    Ok(())
    // todo!()
}