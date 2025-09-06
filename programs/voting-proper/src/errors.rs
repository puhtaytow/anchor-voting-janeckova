use anchor_lang::error_code;

#[error_code]
pub enum ErrorCode {
    #[msg("please register the party first")]
    PartyNotFound,
    #[msg("voting is ended")]
    VotingEnded,
    #[msg("voting is not initialized")]
    VotingNotInitialized,
    #[msg("invalid voting id - should be between 1 and MAX_U64")]
    InvalidVotingId,
    #[msg("invalid party id")]
    InvalidPartyId,
    #[msg("party already registered")]
    PartyAlreadyRegistered,
    #[msg("party not initialized")]
    PartyNotInitialized,
    #[msg("voter already initialized")]
    VoterAlreadyInitialized,
    #[msg("max positive votes reached")]
    MaxPositiveVotesReached,
    #[msg("insufficient positive votes")]
    InsufficientPositiveVotes,
    #[msg("max negative votes reached")]
    MaxNegativeVotesReached,
    #[msg("voter not initialized")]
    VoterNotInitialized,
    #[msg("voter voted for already initialized")]
    VoterVotedForAlreadyInitialized,
    #[msg("vote already initialized")]
    VoteAlreadyInitialized,
    #[msg("party initializer is not vote initializer")]
    PartyInitializerIsNotVoteInitializer,
    #[msg("not in registration phase")]
    NotInRegistrationPhase,
    #[msg("registration period not complete")]
    RegistrationPeriodNotComplete,
    #[msg("not in voting phase")]
    NotInVotingPhase,
    #[msg("voter already voted for this party")]
    VoterAlreadyVotedForParty,
    #[msg("invalid authority for this operation")]
    InvalidAuthority,
    #[msg("invalid pending authority")]
    InvalidPendingAuthority,
    #[msg("authority transfer complete")]
    AuthorityTransferComplete,
    #[msg("voter already voted")]
    VoterAlreadyVoted,
}
