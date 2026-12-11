# Design and threat model

## The gap

The only trust a model consumer gets today is a SHA256 checksum plus HTTPS. Three weaknesses matter for frontier AI:

1. **No identity.** A checksum proves nothing about who published the weights; a tampered model with a recomputed checksum passes cleanly. Malicious models have already appeared on public hubs.
2. **Not quantum-resilient.** Signatures in use today are classical, yet weights are trusted for years, so "secure today, forgeable later" is a real exposure. (Underlined by December 2026 research showing an AI-found theoretical attack on the lattice assumptions behind the current standards.)
3. **Does not scale.** A frontier model ships as a hundred-plus shards over hundreds of gigabytes. A single monolithic hash cannot be checked until everything lands, cannot say which shard was poisoned, and cannot verify a single lazily-loaded shard.

## Publish side (producer, once, offline)

1. Hash each shard with SHA3.
2. Build a Merkle tree over the shard hashes and derive the root.
3. Write a manifest: model name and version, per-shard hashes, Merkle root, algorithm identifiers, publisher identity, timestamp, and (if derived) a lineage pointer to the parent manifest.
4. Collect **M-of-N** signatures over the manifest, each signer producing an **ML-DSA** signature and a hash-based **SLH-DSA** signature (crypto-agility: a lattice break does not break the whole scheme).

## Verify side (consumer, at load time)

The model moves through a trust state machine (see `docs/state_chart_verification.mermaid`):

`Downloaded -> Hashing -> MerkleBuilt -> IntegrityCheck -> SignatureCheck -> QuorumCheck -> LineageCheck -> Trusted`

- **Integrity:** recompute each shard hash and the root; on mismatch, reject and name the bad shard.
- **Signature and quorum:** verify at least M of N valid, distinct signatures over the manifest. Verifying a handful of ML-DSA signatures is milliseconds; the cost is in hashing the shards, so quorum adds no meaningful latency to the hot path.
- **Lineage (tiered trust):** see below.
- **Optional runtime attestation:** fold the Merkle root into a TPM measurement so verification also proves the attested machine the model loaded on.

## Lineage: proven, attested, evidenced

Model supply chains are where backdoors hide, in fine-tunes and derivatives. The verdict is tiered and honest rather than a fake yes/no:

- **Proven** (high assurance): for LoRA or an explicit weight delta, the derivation is deterministic. Given the signed base and the signed adapter, the tool recomputes the merge under a **canonical reference procedure** (fixed precision, fixed scaling, fixed operation order, fixed serialization) and checks the hash matches. This is mathematical certainty; nobody has to be trusted.
- **Attested** (medium assurance): for full fine-tuning or distillation, the child weights cannot be recomputed from the parent (training is stochastic). The best cryptography offers is a valid signed claim from an identified party. Trust rests on that party.
- **Evidenced** (low assurance): statistical fingerprinting supports the claim to a stated confidence, but it is not proof.

The canonical procedure matters because the same merge in fp32-then-bf16 versus bf16-throughout produces different bytes, so an honest derivation would otherwise fail a naive hash check. The tool pins one reference procedure; anything that does not follow it degrades from `proven` to `attested` rather than failing.

What cryptography **cannot** do here: prove that a model was genuinely distilled or fully fine-tuned from a parent. That is the open "proof of learning" problem, and the tool is explicit about the boundary.

## Threat model (summary)

- Tampered or poisoned weights, including a single poisoned shard. -> Merkle integrity with per-shard localization.
- A forged or impostor publisher. -> ML-DSA signature bound to publisher identity.
- A single stolen signing key or a single malicious insider releasing a model. -> M-of-N quorum.
- A future break of one signature family. -> crypto-agility (lattice plus hash-based).
- A backdoor hidden in a derivative. -> tiered lineage, with honest limits on what is provable.

## Out of scope (by design)

Zero-knowledge proof-of-inference; bit-exact reproducibility across every framework (one canonical procedure is pinned instead); true post-quantum threshold signatures (simple M-of-N independent signatures are used); and solving training-history proof in general.
