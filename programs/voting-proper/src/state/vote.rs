use crate::errors::ErrorCode;
use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, Debug)]
pub enum VoteType {
    Positive,
    Negative,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
#[repr(u8)]
pub enum VotePhase {
    Registration,
    Voting,
    Results,
}

#[account]
#[derive(InitSpace)]
pub struct VoteState {
    pub vote_id: u64,
    pub current_authority: Pubkey,
    pub pending_authority: Pubkey,
    pub transfer_authority_complete: bool,
    // time
    pub start_time: i64,
    pub registration_end_time: i64,
    pub voting_end_time: i64,
    pub phase: VotePhase,
    //
    pub bump: u8,
}

impl VoteState {
    // minimum registration phase duration in seconds (24 hours)
    pub const MIN_REGISTRATION_DURATION: i64 = 86400;
    // voting phase duration in seconds (7 days)
    pub const VOTING_DURATION: i64 = 604800;

    pub fn initialize(
        self: &mut Self,
        vote_id: &u64,
        vote_initializer_key: &Pubkey,
        start_time: &i64,
    ) {
        self.vote_id = *vote_id;
        self.current_authority = *vote_initializer_key;
        self.start_time = *start_time;
        // registration phase is at least 24 hours
        self.registration_end_time = *start_time + Self::MIN_REGISTRATION_DURATION;
        // total duration includes registration + voting (which is 7 days)
        self.voting_end_time = self.registration_end_time + Self::VOTING_DURATION;
        self.phase = VotePhase::Registration;
        self.pending_authority = Pubkey::default();
    }

    pub fn is_initialized(&self) -> bool {
        self.current_authority != Pubkey::default()
            && self.vote_id != 0
            && self.start_time != 0
            && self.voting_end_time != 0
    }

    pub fn is_registration_phase(&self, current_time: &i64) -> bool {
        self.start_time <= *current_time
            && *current_time < self.registration_end_time
            && self.phase == VotePhase::Registration
    }

    pub fn is_voting_phase(&self, current_time: &i64) -> bool {
        self.registration_end_time <= *current_time
            && *current_time < self.voting_end_time
            && self.phase == VotePhase::Voting
    }

    pub fn is_results_phase(&self, current_time: &i64) -> bool {
        *current_time >= self.voting_end_time || self.phase == VotePhase::Results
    }

    pub fn start_voting_phase(&mut self) {
        self.phase = VotePhase::Voting;
    }

    pub fn end_voting(&mut self) {
        self.phase = VotePhase::Results;
    }

    pub fn seconds_until_voting_ends(&self, current_time: &i64) -> i64 {
        if *current_time >= self.voting_end_time {
            return 0;
        }
        self.voting_end_time - *current_time
    }

    pub fn set_pending_authority(&mut self, new_authority: &Pubkey) -> Result<()> {
        self.pending_authority = *new_authority;
        self.transfer_authority_complete = false;
        Ok(())
    }

    pub fn transfer_authority(&mut self) -> Result<()> {
        self.current_authority = self.pending_authority;
        self.pending_authority = Pubkey::default();
        self.transfer_authority_complete = true;

        Ok(())
    }
}
