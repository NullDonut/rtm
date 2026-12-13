mod task;
mod util;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand};

/// A simple todo app
#[derive(Parser)]
#[command(version, about,long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Init a tasks folder in current directory.
    Init {},

    /// Add a task
    Add { name: Vec<String> },

    /// Find a task either with exact id/prefix matching.
    Find { name: String },

    /// Delete a task either with exact id/prefix matching.
    Delete { id: String },

    /// List the tasks
    List {
        #[arg(short, long)]
        active: bool,
    },

    /// Edit a task either with exact id/prefix matching.
    Edit { id: String },
}

fn main() {
    let args = Cli::parse();
    let requires_tasks_dir = match args.command {
        Commands::Init {} => false,
        _ => true,
    };

    if requires_tasks_dir && !std::path::Path::new("./tasks").is_dir() {
        let mut cmd = Cli::command();
        cmd.error(
            ErrorKind::Io,
            "No `tasks` folder found in the current dir. Run `tm init` to make one.",
        )
        .exit();
    }

    match args.command {
        Commands::Add { name } => {
            if name.len() == 0 {
                let mut cmd = Cli::command();
                cmd.error(ErrorKind::Io, "No `<TASK>` specified.").exit();
            }
            for ele in &name {
                // Add ele.len check to check for empty strings with trim().
                let hash = util::hash_gen::<6>();
                task::tasks_add(&hash, ele);
                println!("Adding {ele}:{hash}");
            }
        }
        Commands::List { active: _ } => {
            // println!("List : {active}");
            if let Err(e) = task::tasks_list() {
                eprintln!("Failed to list tasks: {e}");
            }
        }
        Commands::Find { name } => {
            task::task_find(&name);
        }
        Commands::Delete { id } => {
            task::task_delete(&id);
        }
        Commands::Edit { id } => {
            task::task_edit(&id);
        }
        Commands::Init {} => {
            task::tasks_init();
        }
    }
}
