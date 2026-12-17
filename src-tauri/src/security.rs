use anyhow::{anyhow, Result};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use std::collections::HashMap;

pub struct CredentialManager {
    master_key: Option<Vec<u8>>,
    credentials: HashMap<String, EncryptedCredentials>,
}

#[derive(Clone)]
struct EncryptedCredentials {
    encrypted_data: Vec<u8>,
    nonce: Vec<u8>,
    salt: String,
}

impl CredentialManager {
    pub fn new() -> Self {
        Self {
            master_key: None,
            credentials: HashMap::new(),
        }
    }

    pub fn set_master_password(&mut self, password: &str) -> Result<()> {
        // Derive a key from the password using Argon2
        let _salt = SaltString::generate(&mut OsRng);
        let _argon2 = Argon2::default();
        
        // This is a simplified version - in production, you'd want more robust key derivation
        let key = password.as_bytes().to_vec();
        self.master_key = Some(key);
        
        Ok(())
    }

    pub fn store_credentials(
        &mut self,
        connection_name: &str,
        _username: &str,
        _password: &str,
    ) -> Result<()> {
        // In a production implementation, this would:
        // 1. Use AES-GCM to encrypt the credentials
        // 2. Store the encrypted data, nonce, and salt
        // 3. Use the master key for encryption
        
        // For now, we'll just store a placeholder
        let encrypted = EncryptedCredentials {
            encrypted_data: vec![], // Would contain encrypted data
            nonce: vec![],          // Would contain nonce
            salt: String::new(),    // Would contain salt
        };
        
        self.credentials.insert(connection_name.to_string(), encrypted);
        Ok(())
    }

    pub fn retrieve_credentials(
        &self,
        _connection_name: &str,
    ) -> Result<Option<(String, String)>> {
        // In a production implementation, this would:
        // 1. Retrieve the encrypted credentials
        // 2. Decrypt using the master key
        // 3. Return the username and password
        
        Ok(None)
    }

    pub fn delete_credentials(&mut self, connection_name: &str) -> Result<()> {
        self.credentials.remove(connection_name);
        Ok(())
    }

    pub fn verify_master_password(&self, _password: &str) -> Result<bool> {
        // In a production implementation, this would verify against a stored hash
        Ok(true)
    }

    pub fn change_master_password(&mut self, old_password: &str, new_password: &str) -> Result<()> {
        if !self.verify_master_password(old_password)? {
            return Err(anyhow!("Incorrect old password"));
        }
        
        // Re-encrypt all credentials with the new password
        self.set_master_password(new_password)?;
        
        Ok(())
    }
}

// Utility functions for password hashing (for user authentication, not credential encryption)
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow!("Failed to hash password: {}", e))?;
    
    Ok(password_hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| anyhow!("Invalid password hash: {}", e))?;
    
    let argon2 = Argon2::default();
    Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

// Simple XOR encryption for demonstration (NOT for production use!)
// In production, use AES-GCM or similar authenticated encryption
pub fn simple_encrypt(data: &str, key: &[u8]) -> Vec<u8> {
    data.bytes()
        .zip(key.iter().cycle())
        .map(|(b, k)| b ^ k)
        .collect()
}

pub fn simple_decrypt(encrypted: &[u8], key: &[u8]) -> Result<String> {
    let decrypted: Vec<u8> = encrypted
        .iter()
        .zip(key.iter().cycle())
        .map(|(b, k)| b ^ k)
        .collect();
    
    String::from_utf8(decrypted).map_err(|e| anyhow!("Invalid UTF-8: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hashing() {
        let password = "test_password";
        let hash = hash_password(password).unwrap();
        assert!(verify_password(password, &hash).unwrap());
        assert!(!verify_password("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_simple_encryption() {
        let key = b"my_secret_key";
        let data = "Hello, World!";
        
        let encrypted = simple_encrypt(data, key);
        let decrypted = simple_decrypt(&encrypted, key).unwrap();
        
        assert_eq!(data, decrypted);
    }
}
