# solana favorites

this is a simple solana program built using rust and the anchor framework.

the idea is straightforward: a user can store their favorite number, favorite color, and favorite hobbies directly on the solana blockchain.

even though the project is small, it introduces some important concepts used throughout solana development, such as accounts, pdas, signers, account initialization, account space, serialization, and program instructions.

## what does this project do?

the program has one instruction called `set_favorites`.

a user can call this instruction and provide something like:

```text
number: 7
color: "blue"
hobbies: ["coding", "gaming", "music"]
```

the program then stores this information inside a `favorites` account associated with that user.

the basic flow looks like this:

```text
user
  |
  | calls set_favorites()
  v
solana program
  |
  | finds or creates the user's favorites pda
  v
favorites account
  |
  |-- number: 7
  |-- color: "blue"
  |-- hobbies: ["coding", "gaming", "music"]
```

the important thing to understand is that the program itself does not permanently store these values in normal rust variables.

instead, the values are stored inside a solana account.

```text
program
   |
   | operates on
   v
accounts
   |
   | hold
   v
persistent state
```

## technologies used

- rust
- solana
- anchor
- solana playground

## build and test

`lib.rs` builds as a normal crate (see `Cargo.toml`; `init_if_needed` needs anchor's `init-if-needed` feature). the tests check the account-space arithmetic explained below: `Favorites::INIT_SPACE` is 336 bytes, and the largest allowed favorites (50-character color, five 50-character hobbies) serialize to exactly that, plus the 8-byte discriminator.

```bash
cargo test
# no local rust toolchain? run it in docker:
docker run --rm -v "$PWD":/work -w /work rust:1.91 cargo test
```

to deploy, paste `lib.rs` into [solana playground](https://beta.solpg.io) or drop it into an anchor workspace's `programs/favorites/src/`.

## program id

every solana program has a unique program id.

this project uses:

```rust
declare_id!("2DCpScwsHXC4v6sJtpUopkd5fTMzuUQv156JE3zS4L2H");
```

the program id is basically the identity of the program on solana.

when a transaction wants to execute our program, solana uses this address to identify which program should handle the instruction.

## the `#[program]` macro

the main program is defined using:

```rust
#[program]
pub mod favorites {
    ...
}
```

the `#[program]` macro is provided by anchor.

inside this module, we define the instructions that users or other programs can call.

in this project, we have one instruction:

```rust
pub fn set_favorites(...)
```

so conceptually:

```text
client
  |
  | transaction
  v
solana runtime
  |
  v
favorites program
  |
  v
set_favorites()
```

`set_favorites` is therefore not just an ordinary rust function. it becomes an instruction that can be invoked through a solana transaction.

## the `set_favorites` instruction

the instruction looks like this:

```rust
pub fn set_favorites(
    context: Context<SetFavorites>,
    number: u64,
    color: String,
    hobbies: Vec<String>,
) -> Result<()> {
```

there are four parameters here.

### context

```rust
context: Context<SetFavorites>
```

this contains the accounts required by the instruction.

anchor uses the `SetFavorites` structure to figure out:

- which accounts are required
- which accounts need to sign
- which accounts can be modified
- which accounts need to be created
- how the pda should be derived
- who pays for account creation

### number

```rust
number: u64
```

this stores the user's favorite number.

for example:

```text
7
```

### color

```rust
color: String
```

this stores the user's favorite color.

for example:

```text
"blue"
```

### hobbies

```rust
hobbies: Vec<String>
```

this stores a list of hobbies.

for example:

```text
[
    "coding",
    "gaming",
    "music"
]
```

`Vec<String>` basically means a growable list containing strings.

## why does the function return `Result<()>`?

anchor instruction handlers normally return:

```rust
Result<()>
```

at the end of the function we have:

```rust
Ok(())
```

this means that the instruction completed successfully.

conceptually:

```text
if everything worked:
    Ok(())

if something went wrong:
    return an error
```

## logging with `msg!`

the program contains:

```rust
msg!("Greetings from {}", context.program_id);
```

and:

```rust
msg!(
    "User: {} favorite number is {}, favorite color is {} and favorite hobbies are {:?}",
    user_public_key,
    number,
    color,
    hobbies
);
```

the values are passed as arguments on purpose. `msg!` with a single string logs it exactly as written, without formatting, so `msg!("User: {user_public_key}")` would print the braces literally instead of the key.

`msg!` writes messages to the solana program logs.

this is mainly useful for debugging and seeing what happened while a transaction was executing.

the `:?` in:

```text
{:?}
```

uses rust's debug formatting.

this is useful for printing structures such as vectors.

## getting the user's public key

we get the user's public key using:

```rust
let user_public_key = context.accounts.user.key();
```

the `user` account comes from:

```rust
pub user: Signer<'info>,
```

so the flow is:

```text
context.accounts.user
        |
        v
user account
        |
        | .key()
        v
user public key
```

## the `Favorites` account

the data we want to store is represented by:

```rust
#[account]
#[derive(InitSpace)]
pub struct Favorites {
    pub number: u64,

    #[max_len(50)]
    pub color: String,

    #[max_len(5, 50)]
    pub hobbies: Vec<String>,
}
```

this struct represents the state that will be stored on-chain.

conceptually:

```text
favorites account
|
|-- number
|     `-- 7
|
|-- color
|     `-- "blue"
|
`-- hobbies
      |-- "coding"
      |-- "gaming"
      `-- "music"
```

## what does `#[account]` mean?

when we write:

```rust
#[account]
```

we are telling anchor that this struct represents an on-chain account.

anchor then handles a lot of the work involved in storing and reading the struct.

without anchor, we'd have to deal much more directly with things such as:

- serialization
- deserialization
- account discriminators
- account data layout

anchor abstracts much of this away.

## account discriminators

anchor accounts have a discriminator at the beginning of their account data.

this project defines:

```rust
pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;
```

so conceptually, the account looks something like:

```text
+-------------------------+
| 8 byte discriminator    |
+-------------------------+
| number                  |
+-------------------------+
| color                   |
+-------------------------+
| hobbies                 |
+-------------------------+
```

the discriminator helps anchor determine what type of account it is dealing with.

for example, anchor can distinguish a `Favorites` account from some other account type.

## why does `color` need `max_len`?

the field:

```rust
pub color: String,
```

is dynamically sized.

rust strings don't have a fixed size.

for example:

```text
"red"
```

and:

```text
"this is a much longer string"
```

require different amounts of space.

but when a solana account is created, we need to know how much storage to allocate.

that's why we use:

```rust
#[max_len(50)]
pub color: String,
```

this tells anchor the maximum size we expect for the string.

## why does `hobbies` need two values?

the hobbies field is:

```rust
pub hobbies: Vec<String>,
```

this is a dynamic vector containing dynamic strings.

therefore we use:

```rust
#[max_len(5, 50)]
pub hobbies: Vec<String>,
```

this means:

```text
maximum number of hobbies = 5
maximum size of each hobby = 50
```

so something like this is within the intended limits:

```text
[
    "coding",
    "gaming",
    "music"
]
```

but the account is not designed to hold an unlimited number of hobbies.

## `InitSpace`

the struct uses:

```rust
#[derive(InitSpace)]
```

this allows anchor to calculate the amount of space required by the account based on the fields and their size constraints.

we later use:

```rust
space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE
```

so conceptually:

```text
required account space
        =
8 byte discriminator
        +
space required by Favorites
```

this is particularly useful when dealing with dynamic fields such as `String` and `Vec`.

## the `SetFavorites` account context

the accounts required by the instruction are defined here:

```rust
#[derive(Accounts)]
pub struct SetFavorites<'info> {
    ...
}
```

this is where we tell anchor which accounts are required and what rules they must satisfy before the instruction can execute.

the complete structure is:

```rust
#[derive(Accounts)]
pub struct SetFavorites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
        seeds = [b"favorites", user.key().as_ref()],
        bump
    )]
    pub favorites: Account<'info, Favorites>,

    pub system_program: Program<'info, System>,
}
```

## the user account

the user is defined as:

```rust
#[account(mut)]
pub user: Signer<'info>,
```

there are two important things here:

```rust
Signer<'info>
```

and:

```rust
#[account(mut)]
```

### `Signer`

`Signer<'info>` means that this account must have signed the transaction.

this is important because the program is storing favorites for the user.

someone should not be able to simply provide another person's public key and modify their favorites.

the transaction therefore looks conceptually like:

```text
user
  |
  | signs transaction
  v
transaction
  |
  v
set_favorites()
```

anchor verifies that the required signer actually signed the transaction.

### `mut`

`#[account(mut)]` means the account is allowed to be modified during the instruction.

the user needs to be mutable here because the user is paying for the creation of the favorites account.

## the favorites pda

the most important solana concept in this project is the pda.

the favorites account is defined using:

```rust
seeds = [b"favorites", user.key().as_ref()]
bump
```

pda stands for:

```text
program derived address
```

the pda is derived from the seeds and the program id.

conceptually:

```text
"favorites"
     +
user public key
     +
program id
     |
     v
    pda
```

the important part is that the address is deterministic.

given the same:

```text
program id
+
"favorites"
+
user public key
```

we can derive the same pda again.

## why use a pda?

we want every user to have their own favorites account.

for example:

```text
alice
  |
  `-- favorites pda for alice

bob
  |
  `-- favorites pda for bob

charlie
  |
  `-- favorites pda for charlie
```

the user's public key is included in the seeds:

```rust
seeds = [b"favorites", user.key().as_ref()]
```

so different users get different addresses.

this gives us a simple relationship:

```text
user public key
       |
       v
favorites pda
       |
       v
user's favorites
```

## what is the `bump`?

a pda needs a bump seed.

the bump allows solana to find an address that is guaranteed not to correspond to a normal private key.

you don't have to manually calculate it in this code.

anchor handles the pda validation using:

```rust
bump
```

conceptually:

```text
seeds
  +
program id
  +
bump
  |
  v
valid pda
```

## `init_if_needed`

the favorites account uses:

```rust
init_if_needed,
```

this means:

```text
if the account doesn't exist:
    create it

if the account already exists:
    use the existing account
```

this is useful because the same instruction can be used both when the user is setting favorites for the first time and when they are updating their existing favorites.

the flow is:

```text
set_favorites()
       |
       v
does favorites pda exist?
       |
       +-------- no --------+
       |                    |
      yes                   v
       |               create account
       |                    |
       +---------+----------+
                 |
                 v
          write new data
```

## `payer = user`

creating a solana account requires lamports.

the program specifies:

```rust
payer = user,
```

this means the `user` account pays for creating the favorites account.

conceptually:

```text
user
  |
  | pays lamports
  v
new favorites account
```

the user therefore needs enough sol to pay for the account creation.

## account space

the account contains:

```rust
space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
```

this tells anchor how much storage to allocate.

the idea is:

```text
account space
    =
discriminator space
    +
favorites data space
```

the discriminator takes 8 bytes:

```rust
ANCHOR_DISCRIMINATOR_SIZE
```

and `Favorites::INIT_SPACE` is generated by:

```rust
#[derive(InitSpace)]
```

based on the fields and their maximum sizes.

## the system program

the accounts structure also contains:

```rust
pub system_program: Program<'info, System>,
```

the system program is one of the built-in solana programs.

it handles basic operations such as creating accounts.

when we use:

```rust
init_if_needed
```

anchor needs the system program to create the account when it doesn't already exist.

conceptually:

```text
favorites program
       |
       | needs to create account
       v
system program
       |
       v
favorites pda
```

this is an example of a cross-program invocation, commonly called a cpi.

anchor handles most of this for us.

## writing data into the account

after anchor validates the accounts, we write the user's data using:

```rust
context.accounts.favorites.set_inner(Favorites {
    number,
    color,
    hobbies,
});
```

this creates a `Favorites` value:

```rust
Favorites {
    number,
    color,
    hobbies,
}
```

and stores it inside the favorites account.

for example, if the user provides:

```text
number = 42
color = "blue"
hobbies = ["coding", "gaming", "music"]
```

the account will contain:

```text
Favorites
|
|-- number: 42
|
|-- color: "blue"
|
`-- hobbies:
      |-- "coding"
      |-- "gaming"
      `-- "music"
```

## why `set_inner`?

`set_inner` replaces the data inside the anchor account with the new value.

so:

```rust
context.accounts.favorites.set_inner(...)
```

is essentially saying:

```text
take the favorites account
        |
        v
replace its stored data
        |
        v
with the new Favorites struct
```

this is useful here because we want `set_favorites` to overwrite the user's previous favorites with the new values.

## the complete execution flow

when a user calls `set_favorites`, the process looks roughly like this:

```text
1. user creates a transaction

        |
        v

2. transaction calls set_favorites()

        |
        v

3. user signs the transaction

        |
        v

4. solana sends the transaction to the program

        |
        v

5. anchor validates the accounts

        |
        +-- user must be a signer
        |
        +-- user must be mutable
        |
        +-- favorites must be the correct pda
        |
        +-- favorites must be a Favorites account
        |
        `-- system program must be provided

        |
        v

6. favorites account is created if necessary

        |
        v

7. number, color and hobbies are written

        |
        v

8. program returns Ok(())

        |
        v

9. transaction is confirmed
```

## example

suppose a user calls:

```text
set_favorites(
    number = 42,
    color = "blue",
    hobbies = [
        "programming",
        "gaming",
        "music"
    ]
)
```

the program receives:

```text
number
    42

color
    "blue"

hobbies
    ["programming", "gaming", "music"]
```

anchor finds or creates the user's favorites pda.

then the program stores:

```text
favorites pda
|
|-- number: 42
|
|-- color: "blue"
|
`-- hobbies:
      |-- "programming"
      |-- "gaming"
      `-- "music"
```

## what happens if the user calls it again?

because we use:

```rust
init_if_needed
```

the account does not need to be created again.

the pda is deterministic, so the same user will resolve to the same favorites account.

for example:

```text
first call

user
  |
  v
favorites pda
  |
  `-- number: 7
      color: "red"


second call

user
  |
  v
same favorites pda
  |
  `-- number: 42
      color: "blue"
```

the second call updates the existing account.

## why the pda is useful here

without the pda, the client would have to keep track of some separate account address for each user's favorites.

with a pda, we can deterministically derive the address from the user.

the relationship becomes:

```text
user public key
       |
       | deterministic derivation
       v
favorites pda
       |
       | stores
       v
user's favorites
```

this pattern is used everywhere in larger solana applications.

for example:

```text
user -> profile pda
user -> balance pda
user -> staking position pda
user -> order pda
user -> game state pda
```

## what this project teaches

although the application itself is simple, it introduces several core solana concepts.

### solana concepts

- programs
- accounts
- instructions
- transactions
- program ids
- signers
- pdas
- seeds
- bump seeds
- system program
- lamports
- persistent on-chain state

### anchor concepts

- `#[program]`
- `#[account]`
- `#[derive(Accounts)]`
- `#[derive(InitSpace)]`
- `Context<T>`
- `Signer<'info>`
- `Account<'info, T>`
- `#[account(mut)]`
- `init_if_needed`
- `payer`
- `space`
- `seeds`
- `bump`
- `msg!`

### rust concepts

- structs
- strings
- vectors
- generics
- `Result`
- `Ok`
- attributes
- derive macros
- references
- lifetimes

## what this project does not implement

this is intentionally a small learning project.

it does not currently implement:

- a frontend
- authentication outside transaction signing
- multiple favorite profiles
- spl tokens
- token-2022
- nfts
- transfer hooks
- staking
- payments
- advanced error handling
- custom events
- account deletion
- pagination
- complex cpis
- production-grade security checks
- mainnet deployment

the goal is to understand the basic pattern of storing application state on solana.

## the most important mental model

the biggest thing to take away from this project is that solana programs and solana accounts are separate things.

the program contains the logic.

the accounts contain the state.

```text
program
  |
  | contains logic
  |
  v
instructions
  |
  | read/write
  v
accounts
  |
  | contain
  v
persistent state
```

in this project:

```text
favorites program
       |
       | executes
       v
set_favorites()
       |
       | reads/writes
       v
favorites pda
       |
       | contains
       v
number + color + hobbies
```

this distinction is extremely important when moving from simple anchor projects to production solana applications.

## complete code

```rust
use anchor_lang::prelude::*;

declare_id!("2DCpScwsHXC4v6sJtpUopkd5fTMzuUQv156JE3zS4L2H");

pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

#[program]
pub mod favorites {
    use super::*;

    pub fn set_favorites(
        context: Context<SetFavorites>,
        number: u64,
        color: String,
        hobbies: Vec<String>,
    ) -> Result<()> {
        msg!("Greetings from {}", context.program_id);

        let user_public_key = context.accounts.user.key();

        msg!(
            "User: {} favorite number is {}, favorite color is {} and favorite hobbies are {:?}",
            user_public_key,
            number,
            color,
            hobbies
        );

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
    pub number: u64,

    #[max_len(50)]
    pub color: String,

    #[max_len(5, 50)]
    pub hobbies: Vec<String>,
}

#[derive(Accounts)]
pub struct SetFavorites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
        seeds = [b"favorites", user.key().as_ref()],
        bump
    )]
    pub favorites: Account<'info, Favorites>,

    pub system_program: Program<'info, System>,
}
```

## overall architecture

the entire project can be reduced to this:

```text
                         user
                           |
                           | signs transaction
                           v
                  set_favorites()
                           |
                           v
                  anchor validation
                           |
             +-------------+-------------+
             |             |             |
             v             v             v
           signer        pda          payer
             |             |             |
             |             v             |
             |       favorites account   |
             |             |             |
             |             v             |
             |     number/color/hobbies  |
             |                           |
             +-------------+-------------+
                           |
                           v
                     solana runtime
                           |
                           v
                    transaction result
```

## where to go next

after understanding this project, the natural next concepts to learn are:

```text
1. solana accounts in depth
        |
        v
2. pdas and bump seeds
        |
        v
3. account constraints
        |
        v
4. serialization and account data
        |
        v
5. custom errors
        |
        v
6. events
        |
        v
7. cross-program invocations
        |
        v
8. token programs
        |
        v
9. token-2022
        |
        v
10. program security
        |
        v
11. testing
        |
        v
12. deployment
        |
        v
13. building a production-grade solana application
```

the main pattern to remember is:

```text
instruction
    |
    v
validate accounts
    |
    v
read state
    |
    v
modify state
    |
    v
write state
    |
    v
return result
```

that basic pattern is at the heart of much larger solana programs.
