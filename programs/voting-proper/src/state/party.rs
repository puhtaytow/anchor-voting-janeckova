use anchor_lang::prelude::*;

use crate::state::vote::VoteType;
#[account]
#[derive(InitSpace)]
pub struct PartyState {
    pub party_id: u64,
    pub initialized_by: Pubkey,
    pub positive_votes: u64,
    pub negative_votes: u64,
    pub bump: u8,
}

impl PartyState {
    pub fn initialize(&mut self, party_id: &u64, initialized_by: &Pubkey) -> Result<()> {
        self.party_id = *party_id;
        self.initialized_by = *initialized_by;

        Ok(())
    }

    pub fn is_initialized(&self) -> bool {
        self.party_id != 0 && self.initialized_by != Pubkey::default()
    }

    pub(crate) fn update_vote_count(&mut self, vote_type: &VoteType) -> Result<()> {
        match vote_type {
            VoteType::Positive => self.positive_votes += 1,
            VoteType::Negative => self.negative_votes += 1,
        }
        Ok(())
    }
}
