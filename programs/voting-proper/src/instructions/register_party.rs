use anchor_lang::prelude::*;

use crate::{checks::*, state::vote::VoteState, RegisterParty};

pub(crate) fn register_party_internal(ctx: Context<RegisterParty>, party_id: u64) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;
    let party_state = &mut ctx.accounts.party_state;
    let vote_state = &mut ctx.accounts.vote_state;
    let party_initializer_key = &ctx.accounts.authority.key();

    mandatory_checks(&party_id, &vote_state, &current_time)?;
    party_state.initialize(&party_id, &party_initializer_key)?;

    Ok(())
}

#[must_use]
fn mandatory_checks(
    party_id: &u64,
    vote_state: &Account<'_, VoteState>,
    current_time: &i64,
) -> Result<()> {
    party_id_validate(&party_id)?;
    must_be_in_registration_phase(vote_state, current_time)?;

    Ok(())
}
