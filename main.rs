//! pqc-model-provenance
//!
//! Post-quantum, shard-aware provenance and integrity for AI model weights.
//! Early scaffold: the CLI shape is in place; the sign/verify logic is being
//! implemented per ROADMAP.md (Phase 1).

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "pqc-model-provenance",
    version,
    about = "Post-quantum, shard-aware provenance and integrity for AI model weights"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Publisher side: hash shards, build the Merkle manifest, sign it (ML-DSA + SLH-DSA, M-of-N).
    Sign {
        /// Directory containing the model shards.
        #[arg(long)]
        model_dir: String,
        /// Where to write the signed manifest.
        #[arg(long, default_value = "model.manifest")]
        manifest: String,
    },
    /// Consumer side: verify integrity, signature, quorum and lineage before the weights are trusted.
    Verify {
        /// Directory containing the model shards.
        #[arg(long)]
        model_dir: String,
        /// Path to the signed manifest to check against.
        #[arg(long, default_value = "model.manifest")]
        manifest: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Sign { model_dir, manifest } => {
            println!("sign: not yet implemented (ROADMAP.md, Phase 1)");
            println!("  model_dir = {model_dir}");
            println!("  manifest  = {manifest}");
        }
        Commands::Verify { model_dir, manifest } => {
            println!("verify: not yet implemented (ROADMAP.md, Phase 1)");
            println!("  model_dir = {model_dir}");
            println!("  manifest  = {manifest}");
        }
    }
}
