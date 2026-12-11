# Roadmap

## Phase 1 — core (committed)

- SHA3 hashing of shards and Merkle tree construction.
- Manifest format (model metadata, per-shard hashes, root, algorithm, identity, timestamp).
- ML-DSA signing and verification, with a hash-based (SLH-DSA) backup signature for crypto-agility.
- M-of-N quorum signing and quorum verification.
- `verify` with tamper localization to the individual shard.
- A small adversarial test suite: tamper a shard (caught and named), forge a signature (rejected), fall below quorum (rejected).

## Phase 2 — tiered-trust lineage

- Lineage pointers between manifests.
- `proven` tier: canonical LoRA/delta re-merge and hash match.
- `attested` tier: signed derivation claims walked as a chain.
- `evidenced` tier: a simple statistical fingerprint experiment.

## Phase 3 — optional stretches

- Transparency log for publisher-key identity and public accountability (the Certificate Transparency pattern, adapted to model weights).
- TPM attestation binding (software TPM): fold the Merkle root into a measurement so verification proves the machine the model loaded on.

## Deliberately out of scope

Zero-knowledge proof-of-inference; cross-framework bit-exact reproducibility; post-quantum threshold signatures; general proof of training history.
