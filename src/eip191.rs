// ---
// tags: mudra, rust
// crystal-type: source
// crystal-domain: comp
// ---
//! Wallet evidence: an EIP-191 `personal_sign` signature as evidence of a neuron
//! (`specs/wallet-evidence.md`).
//!
//! A browser wallet's secp256k1 key is the neuron's key. Recovery names that one
//! key three ways: its compressed public key, its Ethereum address (EIP-55) and
//! its native neuron id, `Hemera(compressed key)` ([`crate::claim::neuron_of`]).

use k256::ecdsa::{RecoveryId, Signature, VerifyingKey};
use sha3::{Digest, Keccak256};

/// What went wrong with a signature. Every malformed input ends here; nothing panics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The signature is not 65 bytes (or its hex is not hex).
    Length,
    /// `v` is none of 0, 1, 27, 28.
    RecoveryId,
    /// `r` or `s` is zero or not below the order of the curve.
    Range,
    /// No public key recovers from this signature and digest.
    Recover,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Error::Length => "a signature is 65 bytes",
            Error::RecoveryId => "v is none of 0, 1, 27, 28",
            Error::Range => "r or s is out of range",
            Error::Recover => "no key recovers from this signature",
        })
    }
}

impl std::error::Error for Error {}

/// The signer of a message: one key, three names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signer {
    /// The compressed SEC1 public key.
    pub public: [u8; 33],
    /// The 20-byte Ethereum address.
    pub address: [u8; 20],
    /// The native neuron id, `Hemera(compressed key)`.
    pub neuron: neuron_id::NeuronId,
}

impl Signer {
    /// The address in EIP-55 mixed case, with `0x`.
    pub fn address_checksum(&self) -> String {
        checksum(&self.address)
    }
}

/// Ethereum's keccak-256 (Keccak padding `0x01`, never FIPS SHA3-256).
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    Keccak256::digest(data).into()
}

/// The EIP-191 version `0x45` digest of `message`'s exact bytes.
pub fn hash(message: &[u8]) -> [u8; 32] {
    let mut h = Keccak256::new();
    h.update(b"\x19Ethereum Signed Message:\n");
    h.update(message.len().to_string().as_bytes());
    h.update(message);
    h.finalize().into()
}

/// EIP-55 mixed-case hex of a 20-byte address, with `0x`.
pub fn checksum(address: &[u8; 20]) -> String {
    let lower = crate::claim::to_hex(address);
    let mask = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");
    for (i, c) in lower.chars().enumerate() {
        let nibble = (mask[i / 2] >> if i % 2 == 0 { 4 } else { 0 }) & 0x0f;
        out.push(if c.is_ascii_alphabetic() && nibble >= 8 { c.to_ascii_uppercase() } else { c });
    }
    out
}

/// Decode a signature written as hex, with or without `0x`.
pub fn parse_hex(signature: &str) -> Result<[u8; 65], Error> {
    let s = signature.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    if s.len() != 130 {
        return Err(Error::Length);
    }
    // one hex decoder for the crate: claim.rs owns it and takes only ASCII hex
    // digit pairs. `u8::from_str_radix` reads a leading `+` ("+f" as 0x0f), so
    // it would give one 65-byte signature many spellings on the wire
    // (mudra/audit/mudra-identity-readiness.md, repaired there in claim.rs).
    crate::claim::from_hex(s).and_then(|v| v.try_into().ok()).ok_or(Error::Length)
}

/// The key that signed `message` with `personal_sign`.
pub fn recover(message: &[u8], signature: &[u8; 65]) -> Result<Signer, Error> {
    let v = signature[64];
    let id = match v {
        0 | 1 => v,
        27 | 28 => v - 27,
        _ => return Err(Error::RecoveryId),
    };
    // from_slice refuses r or s equal to zero or not below the order
    let sig = Signature::from_slice(&signature[..64]).map_err(|_| Error::Range)?;
    // an upper-half s names the same key as n − s with the recovery id flipped
    let (sig, id) = match sig.normalize_s() {
        Some(low) => (low, id ^ 1),
        None => (sig, id),
    };
    let rid = RecoveryId::from_byte(id).ok_or(Error::RecoveryId)?;
    let key = VerifyingKey::recover_from_prehash(&hash(message), &sig, rid).map_err(|_| Error::Recover)?;
    let point = key.to_encoded_point(false);
    let digest = keccak256(&point.as_bytes()[1..]);
    let mut address = [0u8; 20];
    address.copy_from_slice(&digest[12..]);
    let mut public = [0u8; 33];
    public.copy_from_slice(key.to_encoded_point(true).as_bytes());
    Ok(Signer { public, address, neuron: crate::claim::neuron_of(&public) })
}

/// Whether `signature` over `message` was made by the key of `address`
/// (`0x`-prefixed hex, compared without regard to case). Malformed input is false.
pub fn verify(message: &[u8], signature: &[u8; 65], address: &str) -> bool {
    let want = address.trim().trim_start_matches("0x").to_ascii_lowercase();
    match recover(message, signature) {
        Ok(s) => checksum(&s.address)[2..].to_ascii_lowercase() == want,
        Err(_) => false,
    }
}
