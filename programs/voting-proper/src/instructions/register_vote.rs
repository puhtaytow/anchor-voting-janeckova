use anchor_lang::prelude::*;

use crate::checks::*;
use crate::RegisterVote;

pub(crate) fn register_vote_internal(ctx: Context<RegisterVote>, vote_id: u64) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;
    let vote_state = &mut ctx.accounts.vote_state;
    let vote_initializer_key = &ctx.accounts.authority.key();

    mandatory_checks(&vote_id)?;
    vote_state.initialize(&vote_id, vote_initializer_key, &current_time);

    Ok(())
}

#[must_use]
fn mandatory_checks(vote_id: &u64) -> Result<()> {
    vote_id_validate(&vote_id)?;

    Ok(())
}
