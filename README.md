# pqc-model-provenance

Post-quantum, shard-aware provenance and integrity for AI model weights.

> **Status: early work in progress.** The design and threat model are complete; the Rust implementation is underway. This is my M3 Fellowship project.

## Why

Today, trusting a downloaded model means a SHA256 checksum in a text file plus HTTPS. That proves nothing about *who* published the weights; it is not quantum-resilient (every signature in use today is classical, yet model weights are loaded and trusted for years); and it does not scale to models that ship as a hundred-plus shards over hundreds of gigabytes. There is no equivalent of Certificate Transparency for AI model weights.

## What it does (target)

A command-line tool that makes model provenance and integrity **verifiable, quantum-resilient and scale-correct**:

- Hashes each shard (SHA3) into a **Merkle tree** and signs the **manifest**, not the multi-hundred-gigabyte blob.
- Signs with **ML-DSA** plus a hash-based backup (**SLH-DSA**), so no single scheme is load-bearing (**crypto-agility**).
- **M-of-N quorum signing**, so no single key and no single insider can release a model.
- Verifies integrity, signature, quorum and lineage before weights are trusted, and **localizes tampering to the exact shard**.
- A **tiered-trust lineage verifier** for derived models: `proven` (LoRA or delta recomputed under a canonical procedure and the hash matches), `attested` (a valid signed derivation claim), `evidenced` (statistical fingerprint only).
- Optional: bind verification to a **TPM** measurement of the machine the model loaded on.

See `DESIGN.md` for the design and threat model, `ROADMAP.md` for phased scope, and `docs/` for the verification state chart.

## Honest scope and limits

Out of scope by design: zero-knowledge proof-of-inference, bit-exact reproducibility across every framework (one canonical reference procedure is pinned instead), and true post-quantum threshold signatures (simple M-of-N independent signatures are used). None of the primitives here are novel; the contribution is assembling trustworthy building blocks into a working, honest system for a gap nobody has filled, and being precise about its guarantees.

## Build

```
cargo run -- --help
```

## Licence

MIT. See `LICENSE`.
