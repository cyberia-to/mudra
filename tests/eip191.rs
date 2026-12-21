//! Wallet evidence (specs/wallet-evidence.md): the vectors of apparatus/scripts/sign_test.py, carried unchanged.

use mudra::eip191::{self, Error};

// anvil's first well-known test account; its key signs nothing else
const ADDR: &str = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";
// cast wallet sign --private-key 0xac09…ff80 "<message>"
const VECTORS: [(&str, &str); 3] = [
    ("hello", "0xf16ea9a3478698f695fd1401bfe27e9e4a7e8e3da94aa72b021125e31fa899cc573c48ea3fe1d4ab61a9db10c19032026e3ed2dbccba5a178235ac27f94504311c"),
    ("apparatus command\nid: 0b6f\nat: 2026-11-17T10:00:00Z\nto: apparatus\n\nсделай кнопку",
     "0x061618710a87fb940f7e3ddc8d781aaa71e2effbe944e628269bd8cd832acce7668cfc262ed0474fc3092d9025122dfb34d013dbc1c7ae5369204cbf77973b831c"),
    ("", "0xc1977b761f1dd36c29795783460d241885c8e7f9d962dbe7bba2753fd94e89b444a1cd9ed855dd09afa3b73f7c2bd097ec9abc2d2775d737505a02d3f0cafa591b"),
];

const N: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn keccak256_published_vectors() {
    assert_eq!(hex(&eip191::keccak256(b"")), "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470");
    assert_eq!(hex(&eip191::keccak256(b"abc")), "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45");
}

#[test]
fn the_cast_signatures_recover_their_signer() {
    for (msg, sig) in VECTORS {
        let s = eip191::recover(msg.as_bytes(), &eip191::parse_hex(sig).unwrap()).unwrap();
        assert_eq!(s.address_checksum(), ADDR, "{msg:?}");
        assert!(eip191::verify(msg.as_bytes(), &eip191::parse_hex(sig).unwrap(), &ADDR.to_lowercase()));
    }
}

#[test]
fn one_key_one_neuron() {
    let a = eip191::recover(b"hello", &eip191::parse_hex(VECTORS[0].1).unwrap()).unwrap();
    let b = eip191::recover(b"", &eip191::parse_hex(VECTORS[2].1).unwrap()).unwrap();
    assert_eq!(a.public, b.public);
    assert_eq!(a.neuron, b.neuron);
    assert_eq!(a.neuron, mudra::claim::neuron_of(&a.public));
}

#[test]
fn a_changed_message_recovers_someone_else() {
    let sig = eip191::parse_hex(VECTORS[0].1).unwrap();
    let s = eip191::recover(b"hello.", &sig).unwrap();
    assert_ne!(s.address_checksum(), ADDR);
    assert!(!eip191::verify(b"hello.", &sig, ADDR));
}

#[test]
fn a_changed_signature_byte_recovers_someone_else_or_fails() {
    let mut sig = eip191::parse_hex(VECTORS[0].1).unwrap();
    sig[5] ^= 1;
    if let Ok(s) = eip191::recover(b"hello", &sig) {
        assert_ne!(s.address_checksum(), ADDR);
    }
    assert!(!eip191::verify(b"hello", &sig, ADDR));
}

#[test]
fn malformed_signatures_are_refused() {
    assert_eq!(eip191::parse_hex("0x"), Err(Error::Length));
    assert_eq!(eip191::parse_hex(&"zz".repeat(65)), Err(Error::Length));
    assert_eq!(eip191::recover(b"hello", &[0u8; 65]), Err(Error::Range));
    assert_eq!(eip191::parse_hex(&format!("0x{}", "11".repeat(64))), Err(Error::Length));
    let mut v = eip191::parse_hex(VECTORS[0].1).unwrap();
    v[64] = 0x1f;
    assert_eq!(eip191::recover(b"hello", &v), Err(Error::RecoveryId));
    let mut r_n = eip191::parse_hex(VECTORS[0].1).unwrap();
    r_n[..32].copy_from_slice(&N);
    assert_eq!(eip191::recover(b"hello", &r_n), Err(Error::Range));
    assert!(!eip191::verify(b"hello", &[0u8; 65], ADDR));
}

#[test]
fn a_plus_spelled_byte_is_not_hex() {
    // `u8::from_str_radix` takes a leading `+`, so a slicing parser read "+f"
    // as 0x0f and one 65-byte signature had many spellings. claim.rs was
    // repaired for this (its `from_hex("+f") == None`); parse_hex now shares
    // that decoder, so a plus-spelled byte is refused at either end.
    let digits = &VECTORS[0].1[2..];
    assert_eq!(digits.len(), 130);
    assert_eq!(eip191::parse_hex(&format!("0x+f{}", &digits[2..])), Err(Error::Length));
    assert_eq!(eip191::parse_hex(&format!("0x{}+f", &digits[..128])), Err(Error::Length));
}

#[test]
fn an_upper_half_s_names_the_same_key() {
    // s' = n − s with v flipped is the same signature in the other half
    let sig = eip191::parse_hex(VECTORS[0].1).unwrap();
    let mut high = sig;
    let (mut borrow, s) = (0i16, &sig[32..64]);
    for i in (0..32).rev() {
        let d = N[i] as i16 - s[i] as i16 - borrow;
        high[32 + i] = d.rem_euclid(256) as u8;
        borrow = (d < 0) as i16;
    }
    high[64] = if sig[64] == 27 { 28 } else { 27 };
    assert_eq!(eip191::recover(b"hello", &high).unwrap().address_checksum(), ADDR);
}

#[test]
fn the_digest_counts_bytes_not_characters() {
    let m = "сделай".as_bytes();
    let mut pre = b"\x19Ethereum Signed Message:\n12".to_vec();
    pre.extend_from_slice(m);
    assert_eq!(eip191::hash(m), eip191::keccak256(&pre));
}
