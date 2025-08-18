use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    pubkey::Pubkey,
    msg,
};

#[derive(BorshDeserialize, BorshSerialize)]
struct  Switch {
    is_on :bool
}

entrypoint!(toggle_switch);


pub fn toggle_switch(
    _program_id:&Pubkey ,
    accounts :&[AccountInfo],
    _instructions : &[u8]
)->ProgramResult{
let  account = next_account_info(&mut accounts.iter())?;
let mut state = Switch::try_from_slice(&account.data.borrow())?;

// if state.is_on{
//     state.is_on =false;
// }else {
//     state.is_on = true;
// }

state.is_on = !state.is_on;

state.serialize(&mut *account.data.borrow_mut())?;

if state.is_on {
    msg!("Switch is now ON");
} else {
    msg!("Switch is now OFF");
}

Ok(())
}
