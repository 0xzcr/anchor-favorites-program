use anchor_lang::prelude::*;

//program id for our solana program
declare_id!("2DCpScwsHXC4v6sJtpUopkd5fTMzuUQv156JE3zS4L2H");

//anchor discriminator is the number of bytes allocated at the beginning of a Solana account or instruction data to uniquely identify its type, defaulting to 8 bytes in the anchor framework
pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

//whenever we use the program macro in a anchor program, it becomes an instruction in the solana program we write
#[program]
pub mod favorites {
    use super::*; // import all the stuff from above

    pub fn set_favorites(
        context: Context<SetFavorites>,
        number: u64,
        color: String,
        hobbies: Vec<String>,
    ) -> Result<()> {
        msg!("Greetings from {}", context.program_id);
        let user_public_key = context.accounts.user.key();

        // msg! only formats when it gets arguments; a lone string is logged as-is, braces and all
        msg!(
            "User: {} favorite number is {}, favorite color is {} and favorite hobbies are {:?}",
            user_public_key,
            number,
            color,
            hobbies
        ); //:? expands the values in a vector

        //write the info into the favorites account provided
        context.accounts.favorites.set_inner(Favorites {
            number,
            color,
            hobbies,
        });

        Ok(())
    }
}
#[account]
#[derive(InitSpace)]
pub struct Favorites {
    //struct to save favorite stuff of a person in our blockchain
    pub number: u64,

    #[max_len(50)] //we need to define the length of the string
    pub color: String,

    #[max_len(5, 50)]
    //vector is nested so it means we define the length of the vector with the length of each element
    pub hobbies: Vec<String>,
}

//using a signer program tells that the info will be lifetime for the solana account info object
#[derive(Accounts)] //so that anchor knows to derive account info
pub struct SetFavorites<'info> {
    #[account(mut)] //settting the signer to mutable
    pub user: Signer<'info>,

    #[account(
        init_if_needed, //says make the favorites account if it doesn't exist
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
        seeds = [b"favorites", user.key().as_ref()], //seeds is a PDA (program derived address)
        bump
    )]
    pub favorites: Account<'info, Favorites>,

    pub system_program: Program<'info, System>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_space_matches_the_max_len_limits() {
        // u64 + (4-byte length + 50 bytes) + (4-byte count + 5 hobbies of (4-byte length + 50 bytes))
        assert_eq!(Favorites::INIT_SPACE, 8 + (4 + 50) + (4 + 5 * (4 + 50)));
    }

    #[test]
    fn the_largest_allowed_favorites_fit_in_the_account() {
        let largest = Favorites {
            number: u64::MAX,
            color: "c".repeat(50),
            hobbies: vec!["h".repeat(50); 5],
        };
        let bytes = largest.try_to_vec().unwrap();
        assert_eq!(bytes.len(), Favorites::INIT_SPACE);
        // the account also holds the 8-byte discriminator in front of the data
        assert_eq!(ANCHOR_DISCRIMINATOR_SIZE + bytes.len(), 344);
    }
}
