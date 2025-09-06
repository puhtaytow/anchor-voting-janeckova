use anchor_lang::prelude::*;

use crate::checks::*;
use crate::state::{
    party::PartyState,
    vote::{VoteState, VoteType},
    voter::VoterState,
};
use crate::Vote;

pub(crate) fn vote_internal(ctx: Context<Vote>, vote_type: &VoteType) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;
    let voter_key = &ctx.accounts.voter.key();
    let voting_state = &mut ctx.accounts.vote_state;
    let voter_state = &mut ctx.accounts.voter_state;
    let party_state = &mut ctx.accounts.party_state;
    let voter_voted_for = &mut ctx.accounts.voter_voted_for;

    mandatory_checks(
        &current_time,
        &voting_state,
        &voter_state,
        &party_state,
        &vote_type,
    )?;

    party_state.update_vote_count(vote_type)?;
    voter_state.update_vote_count(vote_type)?;
    voter_voted_for.cast_vote(voter_key, &voting_state.vote_id, &party_state.party_id)?;

    Ok(())
}

#[must_use]
fn mandatory_checks<'info>(
    current_time: &i64,
    voting_state: &Account<'_, VoteState>,
    voter_state: &Account<'_, VoterState>,
    party_state: &Account<'_, PartyState>,
    vote_type: &VoteType,
) -> Result<()> {
    party_state_must_be_initialized(party_state)?;
    must_be_in_voting_phase(voting_state, current_time)?;
    voter_must_be_eligible_to_vote(voter_state, vote_type)?;

    Ok(())
}
