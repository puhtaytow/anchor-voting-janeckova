use anchor_lang::prelude::*;

use crate::{
    errors::ErrorCode,
    state::{
        party::PartyState,
        vote::{VoteState, VoteType},
        voter::VoterState,
    },
};

pub fn party_state_must_be_initialized(party_state: &Account<'_, PartyState>) -> Result<()> {
    require!(party_state.is_initialized(), ErrorCode::PartyNotInitialized);
    Ok(())
}

pub fn vote_id_validate(vote_id: &u64) -> Result<()> {
    require!(*vote_id != 0, ErrorCode::InvalidVotingId);
    Ok(())
}

pub fn party_id_validate(party_id: &u64) -> Result<()> {
    require!(*party_id != 0, ErrorCode::InvalidPartyId);
    Ok(())
}

pub fn voter_must_be_eligible_to_vote(
    voter_state: &Account<'_, VoterState>,
    vote_type: &VoteType,
) -> Result<()> {
    voter_state.is_eligible_to_vote(vote_type)
}

pub fn must_be_in_registration_phase(
    voting_state: &Account<'_, VoteState>,
    current_time: &i64,
) -> Result<()> {
    require!(
        voting_state.is_registration_phase(current_time),
        ErrorCode::NotInRegistrationPhase
    );
    Ok(())
}

pub fn must_be_in_voting_phase(
    voting_state: &Account<'_, VoteState>,
    current_time: &i64,
) -> Result<()> {
    require!(
        voting_state.is_voting_phase(current_time),
        ErrorCode::NotInVotingPhase
    );
    Ok(())
}

pub fn voting_must_be_ongoing(
    voting_state: &Account<'_, VoteState>,
    current_time: &i64,
) -> Result<()> {
    require!(
        !voting_state.is_results_phase(current_time),
        ErrorCode::VotingEnded
    );
    Ok(())
}
