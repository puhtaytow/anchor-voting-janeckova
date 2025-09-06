use anchor_lang::prelude::*;

use crate::{checks::*, state::vote::VoteState, RegisterVoter};

pub(crate) fn register_voter_internal(ctx: Context<RegisterVoter>, vote_id: u64) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;
    let voting_state = &ctx.accounts.vote_state;
    let voter_state = &mut ctx.accounts.voter_state;

    mandatory_checks(&vote_id, voting_state, &current_time)?;
    voter_state.initialize(&vote_id);

    Ok(())
}

#[must_use]
fn mandatory_checks(
    vote_id: &u64,
    voting_state: &Account<'_, VoteState>,
    current_time: &i64,
) -> Result<()> {
    vote_id_validate(vote_id)?;
    voting_must_be_ongoing(voting_state, current_time)?;

    Ok(())
}
