use anchor_lang::prelude::*;
mod state;
mod contexts;
use contexts::*;

declare_id!("2KdHvMf4cprVH9WZv1eEXpGabdgdwKY6bEQtZ8wpyCj6");

#[program]
pub mod vote_app {
    use super::*;

    pub fn initialize_treasury(ctx: Context<InitializeTreasury>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeTreasury {}


