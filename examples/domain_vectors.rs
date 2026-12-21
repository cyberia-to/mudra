//! Prints `tests/fixtures/domain-v1.json` from this build: the domain keys of seed [7; 32] for the fixture's rows,
//! their native ids, ADR-036 documents and signatures. Re-pin with
//! `cargo run --example domain_vectors -- tests/fixtures/domain-v1.json > /tmp/d.json`, then move it over the fixture.
use mudra::{claim, domain::DomainKey};

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let path = std::env::args().nth(1).expect("the fixture to re-pin");
    let rows: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("read")).expect("json");
    let mut out = Vec::new();
    for row in rows.as_array().expect("rows") {
        let (domain, hrp, body) = (row["domain"].as_str().unwrap(), row["hrp"].as_str().unwrap(), row["body"].as_str().unwrap());
        let key = DomainKey::derive(&[7; 32], domain, hrp).expect("derive");
        let mut r = row.clone();
        r["address"] = key.bech32.clone().into();
        r["pubkey_hex"] = hex(&key.pubkey).into();
        r["native_hex"] = hex(&key.native).into();
        r["adr036_doc"] = claim::adr036_doc(&key.bech32, body.as_bytes()).into();
        r["signature_hex"] = hex(&claim::sign_arbitrary(key.signing_key(), &key.bech32, body.as_bytes())).into();
        out.push(r);
    }
    println!("{}", serde_json::to_string_pretty(&out).expect("json"));
}
