use crate::FinalizeAuthorityTransfer;
use anchor_lang::prelude::*;

pub(crate) fn finalize_authority_transfer_internal(
    ctx: Context<FinalizeAuthorityTransfer>,
    _vote_id: u64,
) -> Result<()> {
    let vote_state = &mut ctx.accounts.vote_state;
    vote_state.transfer_authority()?;

    Ok(())
}
