mod checks;
mod errors;
mod instructions;
mod state;

use anchor_lang::prelude::*;
use state::party::PartyState;
use state::voter_voted_for::VoterVotedFor;

use crate::instructions::{
    finalize_auth_transfer::finalize_authority_transfer_internal,
    propose_auth_transfer::propose_auth_transfer_internal, register_party::register_party_internal,
    register_vote::register_vote_internal, register_voter::register_voter_internal,
    start_voting::start_voting_internal, vote::vote_internal,
};
use crate::state::{vote::VoteState, vote::VoteType, voter::VoterState};

declare_id!("7aSg21gGCLR3aNUZUGtvDeUdg3CA6ABNKDxach21LDc");

#[program]
pub mod voting_proper {

    use super::*;

    // register a voting with given id // it remembers the initializer aka authority
    pub fn register_vote(ctx: Context<RegisterVote>, vote_id: u64) -> Result<()> {
        register_vote_internal(ctx, vote_id)
    }

    // kick off the voting phase (transition from registration to voting)
    pub fn start_voting(ctx: Context<StartVoting>, vote_id: u64) -> Result<()> {
        start_voting_internal(ctx, vote_id)
    }

    // set pending authority, to be accepted by the new authority
    pub fn propose_new_authority(
        ctx: Context<ProposeAuthorityTransfer>,
        vote_id: u64,
        new_authority: Pubkey,
    ) -> Result<()> {
        propose_auth_transfer_internal(ctx, vote_id, new_authority)
    }

    // accept the pending authority // finalize the authority transfer
    pub fn accept_new_authority(
        ctx: Context<FinalizeAuthorityTransfer>,
        vote_id: u64,
    ) -> Result<()> {
        finalize_authority_transfer_internal(ctx, vote_id)
    }

    // register a party to a specific vote with given id
    pub fn register_party(ctx: Context<RegisterParty>, _vote_id: u64, party_id: u64) -> Result<()> {
        register_party_internal(ctx, party_id)
    }

    // voter registers to a specific vote with given id
    pub fn register_voter(ctx: Context<RegisterVoter>, vote_id: u64) -> Result<()> {
        register_voter_internal(ctx, vote_id)
    }

    // vote for a specific vote with given id
    pub fn vote(
        ctx: Context<Vote>,
        _vote_id: u64,
        _party_id: u64,
        vote_type: VoteType,
    ) -> Result<()> {
        vote_internal(ctx, &vote_type)
    }
}

#[derive(Accounts)]
#[instruction(vote_id: u64)]
pub struct RegisterVote<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(init,
        payer = authority,
        seeds = [b"vote".as_ref(), vote_id.to_le_bytes().as_ref()],
        bump,
        space = VoteState::INIT_SPACE,
    )]
    pub vote_state: Account<'info, VoteState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(_vote_id: u64, party_id: u64)]
pub struct RegisterParty<'info> {
    #[account(mut)]
    #[account(
        constraint = authority.key() == vote_state.current_authority,
    )]
    pub authority: Signer<'info>,

    #[account(
        seeds = [b"vote".as_ref(), _vote_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub vote_state: Account<'info, VoteState>,

    #[account(init,
        payer = authority,
        space = PartyState::INIT_SPACE,
        seeds = [b"party".as_ref(), vote_state.key().as_ref(), party_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub party_state: Account<'info, PartyState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(vote_id: u64)]
pub struct RegisterVoter<'info> {
    // sponsor, voter
    #[account(mut)]
    pub voter: Signer<'info>,
    // vote state
    #[account(
        seeds = [b"vote".as_ref(), vote_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub vote_state: Account<'info, VoteState>,
    // voter state
    #[account(init,
        payer = voter,
        space = VoterState::INIT_SPACE,
        seeds = [b"voter".as_ref(), vote_state.key().as_ref(), voter.key().as_ref()],
        bump,
    )]
    pub voter_state: Account<'info, VoterState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(_party_id: u64)]
pub struct Vote<'info> {
    #[account(mut)]
    pub voter: Signer<'info>,

    #[account(
        seeds = [b"vote".as_ref(), vote_state.vote_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub vote_state: Account<'info, VoteState>,

    #[account(
        seeds = [b"voter".as_ref(), vote_state.key().as_ref(), voter.key().as_ref()],
        bump,
    )]
    pub voter_state: Account<'info, VoterState>,

    #[account(
        seeds = [b"party".as_ref(), vote_state.key().as_ref(), _party_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub party_state: Account<'info, PartyState>,

    #[account(init,
        payer = voter,
        space = VoterVotedFor::INIT_SPACE,
        seeds = [b"voter_voted_for".as_ref(), vote_state.key().as_ref(), voter.key().as_ref(), _party_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub voter_voted_for: Account<'info, VoterVotedFor>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(vote_id: u64)]
pub struct StartVoting<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vote".as_ref(), vote_id.to_le_bytes().as_ref()],
        bump,
        constraint = authority.key() == vote_state.current_authority,
    )]
    pub vote_state: Account<'info, VoteState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(vote_id: u64, new_authority: Pubkey)]
pub struct ProposeAuthorityTransfer<'info> {
    #[account(
        mut,
        constraint = authority.key() == vote_state.current_authority,
    )]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vote".as_ref(), vote_id.to_le_bytes().as_ref()],
        bump,
    )]
    pub vote_state: Account<'info, VoteState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(vote_id: u64)]
pub struct FinalizeAuthorityTransfer<'info> {
    #[account(mut)]
    pub new_authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vote".as_ref(), vote_id.to_le_bytes().as_ref()],
        bump,
        constraint = new_authority.key() == vote_state.pending_authority,
    )]
    pub vote_state: Account<'info, VoteState>,
    pub system_program: Program<'info, System>,
}
