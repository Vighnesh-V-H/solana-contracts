use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    pubkey::Pubkey,
    msg,
};

#[derive(BorshSerialize, BorshDeserialize)]
struct Message {
    text: String,
}

entrypoint!(hello_contract);

pub fn hello_contract(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    _instructions: &[u8], // not needed for this task
) -> ProgramResult {
    let account_info = next_account_info(&mut accounts.iter())?;
    
    // Deserialize current account data
    let mut message = Message::try_from_slice(&account_info.data.borrow())?;

    // Update the text
    message.text = "Hello, Solana!".to_string();

    // Serialize updated struct back into account
    message.serialize(&mut *account_info.data.borrow_mut())?;

    // Log it
    msg!("Message updated: {}", message.text);

    Ok(())
}
