# Sagnir Signature Policy

## What Works Today

`sagnir-crypto` checks signature metadata and length only. It has **no live
key generation, signing, verification, key establishment or encryption**.
An envelope, supported tag or correctly sized byte string grants no authority.

The unreleased parser uses these parameter tags and exact byte lengths from
[FIPS 204, Table 2](https://csrc.nist.gov/pubs/fips/204/final):

| Tag | Parameter set | Signature bytes | Verification key bytes (planned) |
| --- | --- | ---: | ---: |
| 4 | ML-DSA-44 | 2,420 | 1,312 |
| 5 | ML-DSA-65 | 3,309 | 1,952 |
| 6 | ML-DSA-87 | 4,627 | 2,592 |

Tags 1 (Ed25519), 2 (unspecified ML-DSA) and 3 (classical/PQ hybrid) from
the pre-provider scaffold are permanently reserved and rejected. Do not
reinterpret tag 2 by length. No released store persists native signatures.
Callers must select an exact parameter set and handle `UnknownAlgorithm`.
The hybrid parser is removed. `OwnedSignature::algorithm()` returns `None`
after clearing. Borrowed envelopes avoid the 4,627-byte owned payload on
small stacks. `subtle` compares bytes; `sanitization` clears the owned array
on explicit clearing and drop, not caller copies or prior stack locations.

## Native Authority

From the first live operation, only explicitly admitted **post-quantum
public-key** suites can establish Sagnir authority or protect key exchange.
This applies to genesis, invitations, device enrollment, approvals, witnesses,
automation, recovery, provider receipts, sync and release provenance. No
classical or hybrid mode, compatibility flag, profile or unavailable backend
can relax it. Unknown or retired suites never authorize new transitions.

External Git, operating-system, hardware, package or transport credentials may
be recorded as separately labelled evidence. They cannot replace an admitted
signature, key exchange, checkpoint, endpoint identity or approval. A policy
may require additional external evidence, never count it as a native signer.

Encryption remains optional. Public-key policy does not eliminate hashes,
symmetric authenticated encryption, MACs, password hardening or key
derivation. They need separate reviews and security budgets. An unsigned
local draft is visibly unsigned; it has no signer assurance. An unencrypted
store has no confidentiality claim. Never claim the whole product is
quantum-proof, certified or protected merely because a parser recognizes a tag.

## First Provider

- Target pure ML-DSA-65 with hedged signing and fresh OS randomness. Do not
  fall back to deterministic signing when entropy fails. Hedging is a provider
  requirement; verification cannot attest how a signature was randomized.
- Only a fully specified suite can sign. Pin revision, reviewed errata, exact
  parameter, encoding, mode and a bounded nonempty context per purpose
  (at most 255 bytes). HashML-DSA, pre-standard encodings and sibling
  parameter sets are not aliases. Separate keys by role and purpose.
- Sign canonical, length-delimited statement bytes binding the realm/genesis,
  domain and action, semantic target and parents, scope, result, policy and
  crypto epochs, suite, key ID/epoch and sequence. A human message, bare
  digest or storage locator is insufficient. Verify exact bytes before
  interpreting policy. A release manifest uses its own project trust root and
  statement domain, never a repository key.
- Count distinct authorized principals over one statement. Use sets of
  independently verified signatures, not a bespoke threshold or aggregate
  primitive. Limit key, signature, chain and total verification work before
  provider invocation. No implicit success from a partial set.
- Require official vectors, independent interoperability, malformed-input and
  cross-domain rejection, supported-platform resource measurements, entropy
  failure tests, opaque private handles and the
  [supply-chain policy](supply-chain-security.md). Missing evidence blocks
  the provider. Never implement a primitive locally to get around a gate.

## Rotation And Recovery

Keep suite semantics, provider assurance and per-realm admission separate.
A new provider for the same suite must verify old bytes unchanged. A new suite
requires an explicit, governed, anti-rollback epoch transition. Preserve the
original canonical history. Distinguish historical validity at an anchored
frontier from current authorization. If a compromised signer is the only
remaining root, stop and use an independently established recovery root or
an explicit new trust bootstrap. A replacement signature cannot retroactively
restore uncertain history or previously exposed confidentiality.

[SLH-DSA (FIPS 205)](https://csrc.nist.gov/pubs/fips/205/final) is a possible
independent recovery or release-signing candidate, not an automatic fallback.
It needs separate admission, key custody, size limits and tests before use.
The current ML-DSA buffer must never be reused by truncating a larger signature.

See [recipient protection](vault-encryption.md), [sync](protocol.md) and
[versioned admission gates](VERSION_PLAN.md).
