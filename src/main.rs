use clap::{Parser, Subcommand};

/// A simple todo app
#[derive(Parser)]
#[command(version, about,long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Add a task
    Add { name: String },
    List {
        #[arg(short, long)]
        active: bool,
    },
}

fn main() {
    let args = Cli::parse();
    match args.command {
        Commands::Add { name } => {
            println!("Add element: {name}");
        }
        Commands::List { active } => {
            todo!();
        }
    }
}
