use crate::{errors::ErrorCode, StartVoting};
use anchor_lang::prelude::*;

pub(crate) fn start_voting_internal(ctx: Context<StartVoting>, _vote_id: u64) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;
    let vote_state = &mut ctx.accounts.vote_state;

    // is the registration phase active and the minimum registration time has passed
    require!(
        vote_state.is_registration_phase(&current_time),
        ErrorCode::NotInRegistrationPhase
    );
    require!(
        current_time >= vote_state.registration_end_time,
        ErrorCode::RegistrationPeriodNotComplete
    );
    vote_state.start_voting_phase();

    Ok(())
}
