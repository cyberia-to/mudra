---
tags: mudra, spec, secp256k1, wallet
crystal-type: spec
crystal-domain: cyber
alias: wallet evidence, eip-191 evidence, personal_sign evidence
status: accepted
---
# wallet evidence (EIP-191)

A browser wallet signs text with `personal_sign` (EIP-191, version `0x45`). This page is the profile by which such a signature is evidence of a neuron: the wallet's secp256k1 key is the neuron's key, and the neuron is the native id of the same key, `Hemera(compressed SEC1 public key)` ([[neuron-auth]], `claim::neuron_of`). One key, one neuron; the Ethereum address is a second name of it.

It is the piece s1 of the apparatus's move onto soft3 (`apparatus/projects/soft3-apparatus.md`), where every command, confirm and book of the apparatus is signed this way and was verified in Python (`apparatus/scripts/sign.py`). The Rust here is the reference that the apparatus's gate, executor and CI call.

## the hash

```
digest = keccak256( 0x19 ‖ "Ethereum Signed Message:\n" ‖ decimal(len(message)) ‖ message )
```

`message` is the exact bytes the wallet was given, UTF-8 for text; `len` counts bytes, written in decimal ASCII with no padding. keccak256 is the original Keccak (pad `0x01`), as Ethereum uses it, never FIPS SHA3-256.

## the signature

65 bytes: `r ‖ s ‖ v`, `r` and `s` big-endian 32 bytes each.

- `v` is 27 or 28, or 0 or 1; the recovery id is `v − 27` or `v`. Any other `v` is refused.
- `r` and `s` lie in `[1, n − 1]`, `n` the order of secp256k1; otherwise refused.
- `s` in the upper half of the order is accepted: it is folded to `n − s` with the recovery id flipped, which names the same key. The apparatus's Python accepted it, and an old act must keep verifying.
- a signature written as hex may carry `0x`; it decodes to exactly 65 bytes or is refused.

## recovery

The public key is recovered from `(digest, r, s, recovery id)` by standard ECDSA public-key recovery and must verify the signature. The result is three names of one key:

| name | bytes |
|---|---|
| the public key | compressed SEC1, 33 bytes |
| the address | `keccak256(uncompressed key without its 0x04 prefix)[12..32]`, written in EIP-55 mixed case |
| the neuron | `Hemera(compressed key)`, 32 bytes |

`verify(message, signature, address)` is true when the recovered address equals the given one, compared without regard to case; a malformed signature is false, never a panic.

## the command

```
mudra eip191 <message-file> <signature>
```

prints `address 0x…` (EIP-55) and `neuron <64 hex>` and exits 0; a signature that does not recover prints the reason on stderr and exits 1. The message is the file's exact bytes: a caller never re-encodes it.

## vectors

Signatures made by Foundry's `cast wallet sign` with anvil's first test key (used for nothing else), address `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` — the vectors of `apparatus/scripts/sign_test.py`, carried unchanged into `tests/eip191.rs`: the message `hello`, a command of the apparatus with Cyrillic text, and the empty message. keccak256 of the empty string and of `abc` are checked against their published values.

## what it is not

It grants nothing: verification names the key; what that key may do is the host's grant. It holds no key and signs nothing — signing stays in the wallet.
