mod file;
mod util;

use clap::{Parser, Subcommand};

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

    /// Init a tasks folder
    Init {},

    /// List the tasks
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
                let hash = util::hash_gen::<6>();
                println!("Adding {ele}:{hash}");
            }
        }
        Commands::List { active } => {
            println!("List : {active}");
        }
        Commands::Init {} => {
            file::tasks_init();
        }
    }
}
