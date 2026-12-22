//! Offline test accounts. Microsoft sign-in is handled separately.
use md5::{Digest, Md5};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AccountError {
    #[error("Use 3 to 16 characters: letters, numbers or underscore")]
    InvalidName,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Account {
    pub name: String,
    pub uuid: String,
}

/// Builds the same UUID an offline-mode server derives for this name.
pub fn offline_account(name: &str) -> Result<Account, AccountError> {
    let valid = (3..=16).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !valid {
        return Err(AccountError::InvalidName);
    }
    let mut hash: [u8; 16] = Md5::digest(format!("OfflinePlayer:{name}")).into();
    hash[6] = (hash[6] & 0x0f) | 0x30;
    hash[8] = (hash[8] & 0x3f) | 0x80;
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    let uuid = format!(
        "{}-{}-{}-{}-{}",
        &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]
    );
    Ok(Account { name: name.to_owned(), uuid })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_matches_the_offline_mode_algorithm() {
        // Java: UUID.nameUUIDFromBytes("OfflinePlayer:Notch".getBytes(UTF_8))
        assert_eq!(offline_account("Notch").unwrap().uuid, "b50ad385-829d-3141-a216-7e7d7539ba7f");
    }

    #[test]
    fn rejects_bad_names() {
        for name in ["", "ab", "seventeen_chars_x", "has space", "semi;colon", "åäö"] {
            assert_eq!(offline_account(name), Err(AccountError::InvalidName), "{name}");
        }
    }

    #[test]
    fn accepts_letters_digits_underscore() {
        assert!(offline_account("Yazan_99").is_ok());
    }
}
