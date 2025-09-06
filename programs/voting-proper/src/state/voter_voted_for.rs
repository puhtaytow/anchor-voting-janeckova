use crate::errors::ErrorCode;
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct VoterVotedFor {
    pub voter_key: Pubkey,
    pub vote_id: u64,
    pub party_id: u64,
    pub voted: bool,
    pub bump: u8,
}

impl VoterVotedFor {
    pub fn cast_vote(&mut self, voter_key: &Pubkey, vote_id: &u64, party_id: &u64) -> Result<()> {
        // don't re-cast vote
        require!(!self.voted, ErrorCode::VoterAlreadyVoted);

        self.voter_key = *voter_key;
        self.vote_id = *vote_id;
        self.party_id = *party_id;
        self.voted = true;

        Ok(())
    }
}
