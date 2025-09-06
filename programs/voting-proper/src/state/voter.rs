use anchor_lang::prelude::*;

use crate::errors::ErrorCode;
use crate::state::vote::VoteType;

#[account]
#[derive(InitSpace)]
pub struct VoterState {
    pub vote_id: u64,
    pub voted_positive: u8,
    pub voted_negative: u8,
    pub bump: u8,
}

impl VoterState {
    pub const MAX_POSITIVE_VOTES: u8 = 2;
    pub const MAX_NEGATIVE_VOTES: u8 = 1;

    pub fn initialize(&mut self, vote_id: &u64) {
        self.vote_id = *vote_id;
    }

    pub fn is_eligible_to_vote(&self, vote_type: &VoteType) -> Result<()> {
        match vote_type {
            VoteType::Positive => {
                require!(
                    self.voted_positive < Self::MAX_POSITIVE_VOTES,
                    ErrorCode::MaxPositiveVotesReached
                );
            }
            VoteType::Negative => {
                // negative vote is only allowed after two positive votes
                require!(
                    self.voted_positive == Self::MAX_POSITIVE_VOTES,
                    ErrorCode::InsufficientPositiveVotes
                );

                // check if max negative votes reached
                require!(
                    self.voted_negative < Self::MAX_NEGATIVE_VOTES,
                    ErrorCode::MaxNegativeVotesReached
                );
            }
        }

        Ok(())
    }

    pub(crate) fn update_vote_count(&mut self, vote_type: &VoteType) -> Result<()> {
        match vote_type {
            VoteType::Positive => self.voted_positive += 1,
            VoteType::Negative => self.voted_negative += 1,
        }

        Ok(())
    }
}
