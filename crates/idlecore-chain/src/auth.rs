use alloy::primitives::{Address, B256};
use alloy::signers::Signature;
use anyhow::{Context, Result};
use std::str::FromStr;

pub fn verify_signature(
    address: &str,
    signature_hex: &str,
    message_hash: &str,
) -> Result<bool> {
    let expected_addr = Address::from_str(address)
        .context("Invalid wallet address")?;

    let sig_bytes =
        hex::decode(signature_hex.trim_start_matches("0x"))
            .context("Invalid signature hex")?;

    if sig_bytes.len() != 65 {
        return Ok(false);
    }

    let sig = Signature::try_from(&sig_bytes[..65])
        .context("Invalid signature")?;

    let msg_b256 = B256::from_str(message_hash)
        .context("Invalid message hash")?;

    let recovered = sig
        .recover_address_from_msg(&msg_b256)
        .context("Failed to recover address")?;

    Ok(recovered == expected_addr)
}
