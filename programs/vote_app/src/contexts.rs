use anchor_lang::prelude::*;
use crate::state::*;

use crate::state::TreasuryConfig;
#[derive(Accounts)]
pub struct InitializeTreasury<'info>{
    #[account(mut)]
    pub authority:Signer<'info>,

    #[account(
        init,
        payer=authority,
        space=8+TreasuryConfig::INIT_SPACE,
        seeds=[b"treasury_config"],
        bump
    )]

    pub treasury_config_account:Account<'info,TreasuryConfig>,

    #[account(
        init,
    )]
    pub x_mint:Account<'info,Mint>,
    pub treasury_token_account:Account<'info,TokenAccount>,

    #[account(mut,seeds=[b"sol_vault"],bump)]
    pub sol_vault:AccountInfo<'info>,

    #[account(seeds=[b"mint_authority"],bump)]
    pub mint_authority:AccountInfo<'info>,
    pub system_program:Program<'info,System>

}