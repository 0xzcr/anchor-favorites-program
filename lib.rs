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
    ) -> Return<()> {
        msg!("Greetings from {}", context.program_id);
        let user_public_key = context.accounts.user.key();

        msg!(
            "User: {user_public_key's} favorite number is {number},
        favorite color is {color}
        and favorite hobbies are {hobbies:?} "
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
#[derive(accounts)] //so that anchor knows to derive account info
pub struct SetFavorites<'info> {
    #[account(mut)] //settting the signer to mutable
    pub user: Signer<'info>,

    #[account(
        init_if_needed, //says make the favorites account if it doesn't exist
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
        seeds = [b"favorites", user.key().as_ref()] //seeds is a PDA (program derived address)
        bump
    )]
    pub favorites: Account<'info, Favorites>,

    pub system_program: Program<'info, System>,
}
