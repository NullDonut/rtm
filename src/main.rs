use clap::{Parser, Subcommand};
use rand::RngCore;

/// A simple todo app
#[derive(Parser)]
#[command(version, about,long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a task
    Add { name: Vec<String> },
    List {
        #[arg(short, long)]
        active: bool,
    },
}

fn main() {
    let args = Cli::parse();
    match args.command {
        Commands::Add { name } => {
            for ele in &name {
                let hash = hash_gen::<6>();
                println!("Adding {ele}:{hash}");
            }
        }
        Commands::List { active } => {
            println!("List : {active}");
        }
    }
}
fn hash_gen<const N: usize>() -> String {
    let mut bytes = vec![0u8; N / 2];
    rand::thread_rng().fill_bytes(&mut bytes);
    let s: String = hex::encode(bytes);
    return s;
}
