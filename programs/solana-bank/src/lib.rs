use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWxqSWX4Sg1sAq3M4tqspZxk1zXw");

#[program]
pub mod solana_bank {
    use super::*;

    // Deposit SOL into user's bank account
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let bank_account = &mut ctx.accounts.bank_account;
        **bank_account.to_account_info().try_borrow_mut_lamports()? += amount;
        **ctx.accounts.user.to_account_info().try_borrow_mut_lamports()? -= amount;
        bank_account.balance += amount;
        Ok(())
    }

    // Withdraw SOL from user's bank account
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let bank_account = &mut ctx.accounts.bank_account;
        require!(bank_account.balance >= amount, BankError::InsufficientFunds);

        **bank_account.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.user.to_account_info().try_borrow_mut_lamports()? += amount;
        bank_account.balance -= amount;
        Ok(())
    }

    // Initialize a new bank account (creates the account and sets initial balance)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let bank_account = &mut ctx.accounts.bank_account;
        bank_account.balance = 0;
        Ok(())
    }
}

#[account]
pub struct BankAccount {
    pub balance: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = user, space = 8 + 8)]
    pub bank_account: Account<'info, BankAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub bank_account: Account<'info, BankAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub bank_account: Account<'info, BankAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
}

#[error_code]
pub enum BankError {
    #[msg("Insufficient funds in bank account.")]
    InsufficientFunds,
}
