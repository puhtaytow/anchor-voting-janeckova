use crate::ProposeAuthorityTransfer;
use anchor_lang::prelude::*;

pub(crate) fn propose_auth_transfer_internal(
    ctx: Context<ProposeAuthorityTransfer>,
    _vote_id: u64,
    new_authority: Pubkey,
) -> Result<()> {
    let vote_state = &mut ctx.accounts.vote_state;
    vote_state.set_pending_authority(&new_authority)?;

    Ok(())
}
