//-------------------------------------------------------------------------------
///
/// TASK: Implement the initialize tweet functionality for the Twitter program
/// 
/// Requirements:
/// - Validate that topic and content don't exceed maximum lengths
/// - Initialize a new tweet account with proper PDA seeds
/// - Set tweet fields: topic, content, author, likes, dislikes, and bump
/// - Initialize counters (likes and dislikes) to zero
/// - Use topic in PDA seeds for tweet identification
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;

use crate::errors::TwitterError;
use crate::states::*;

pub fn initialize_tweet(
    ctx: Context<InitializeTweet>,
    topic: String,
    content: String,
) -> Result<()> {
    // TODO: Implement initialize tweet functionality
    if topic.len() > TOPIC_LENGTH {
        return Err(TwitterError::TopicTooLong.into());
    } else if content.len() > CONTENT_LENGTH {
        return Err(TwitterError::ContentTooLong.into());
    } else {
        let acc = &mut ctx.accounts.tweet;
        acc.tweet_author = ctx.accounts.tweet_authority.key();
        acc.topic = topic;
        acc.content = content;
        acc.likes = 0;
        acc.dislikes = 0;
        acc.bump = ctx.bumps.tweet;

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(topic: String)]
pub struct InitializeTweet<'info> {
    // TODO: Add required account constraints
    #[account(mut)]
    pub tweet_authority: Signer<'info>,
    #[account(
        init,
        space = 8 + Tweet::INIT_SPACE,
        payer = tweet_authority,
        seeds = [
            topic.as_bytes(),
            TWEET_SEED.as_bytes(),
            tweet_authority.key().as_ref()
        ],
        bump
    )]
    pub tweet: Account<'info, Tweet>,
    pub system_program: Program<'info, System>,
}
