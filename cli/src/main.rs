use clap::{Parser, Subcommand};
use sha2::{Sha256, Digest};
use std::io::{self, Read};

#[derive(Parser)]
#[command(name = "sulk")]
#[command(about = "A CLI tool for various utilities", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compute SHA256 hash of stdin input
    Hash,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Hash => {
            // Read all input from stdin
            let mut input = Vec::new();
            io::stdin().read_to_end(&mut input)?;

            // Compute SHA256 hash
            let mut hasher = Sha256::new();
            hasher.update(&input);
            let result = hasher.finalize();

            // Output as hex
            println!("{}", hex::encode(result));
        }
    }

    Ok(())
}
