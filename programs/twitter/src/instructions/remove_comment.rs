// remove_comment.rs
//-------------------------------------------------------------------------------
// Implement remove comment using account constraints (close = comment_author)
//-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;

use crate::errors::TwitterError;
use crate::states::*;

pub fn remove_comment(_ctx: Context<RemoveCommentContext>) -> Result<()> {
    // No runtime logic needed. Constraints (close & seeds) will enforce ownership and return rent.
    Ok(())
}

#[derive(Accounts)]
pub struct RemoveCommentContext<'info> {
    /// The author who must sign to close the comment
    #[account(mut)]
    pub comment_author: Signer<'info>,

    /// The comment account must:
    /// - be mutable
    /// - be closed to the comment_author (rent returned)
    /// - be derived using the same seeds used when creating it
    /// - have bump equal to stored bump
    #[account(
        mut,
        close = comment_author,
        has_one = comment_author @ TwitterError::TopicTooLong,
        seeds = [
            COMMENT_SEED.as_bytes(),
            comment_author.key().as_ref(),
            {&hash(comment.content.as_bytes()).to_bytes()},
            comment.parent_tweet.as_ref()
        ],
        bump = comment.bump
    )]
    pub comment: Account<'info, Comment>,
}
