use std::fs;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

const ANSI_GREEN: &str = "\x1B[0;32m";
const ANSI_RESET: &str = "\x1B[0;0m";

#[derive(Default, Debug)]
pub enum FindStatus {
    Ambiguos,
    Found,
    #[default]
    NotFound,
}

#[derive(Default, Debug)]
pub struct FindResult {
    status: FindStatus,
    idx: Option<String>,
    idx_possibles: Vec<String>,
    common_chars_count: usize,
}

/// Init tasks folder
pub fn tasks_init() {
    match fs::create_dir_all("./tasks") {
        Ok(()) => println!("Tasks folder created succesfully."),
        Err(e) => println!("Failed: {e}"),
    };
}

/// Add tasks folder
pub fn tasks_add(hex: &String, task: &String) {
    match fs::create_dir_all(format!("./tasks/{hex}")) {
        Ok(()) => {}
        Err(e) => println!("\nERROR: In creating task with error {e}"),
    };
    let mut file =
        File::create(format!("./tasks/{hex}/main.md")).expect("Unable to create a file.");
    file.write_all(task.to_string().as_bytes())
        .expect(&format!("Unable to write to file [./tasks/{hex}/main.md]."));
}

/// List Tasks
pub fn tasks_list() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for entry in fs::read_dir("./tasks/")? {
        let entry = entry?;
        let Ok(contents) = fs::read_to_string(entry.path().join("main.md")) else {
            continue;
        };
        writeln!(out, "[{}] {}", entry.file_name().display(), contents)?;
    }
    out.flush()
}
fn task_list_internal(ft: FindResult) {
    let mut out = BufWriter::new(io::stdout().lock());
    for i in &ft.idx_possibles {
        let Ok(contents) = fs::read_to_string(format!("./tasks/{i}/main.md")) else {
            continue;
        };
        let colored_part = format!(
            "{}{}{}",
            ANSI_GREEN,
            &i[0..ft.common_chars_count],
            ANSI_RESET
        );
        let discolored_part = &i[ft.common_chars_count..i.len()];
        writeln!(out, "[{}{}] {}", colored_part, discolored_part, contents).unwrap();
    }
    out.flush().unwrap();
}

/// Internal task finder
fn task_find_internal(input_id: &String) -> io::Result<FindResult> {
    let mut ft = FindResult::default();
    if input_id.len() == 0 {
        return Ok(ft);
    }
    for entry in fs::read_dir("./tasks/")? {
        let entry_name = entry?.file_name().display().to_string();
        if entry_name.starts_with(input_id) {
            ft.idx_possibles.push(entry_name);
        }
    }

    if ft.idx_possibles.len() == 1 {
        ft.idx = Some(ft.idx_possibles[0].clone());
        ft.status = FindStatus::Found;
        ft.common_chars_count = 6;
    } else if ft.idx_possibles.len() > 1 {
        ft.status = FindStatus::Ambiguos;
        ft.common_chars_count = input_id.len();
    } else {
        // Default case so skippable
    }
    Ok(ft)
}

/// Delete a task
pub fn task_delete(input_id: &String) {
    let ft: FindResult = task_find_internal(input_id).unwrap();
    match ft.status {
        FindStatus::Found => {
            let file_path = format!("./tasks/{}", ft.idx.unwrap());
            match fs::remove_dir_all(Path::new(&file_path)) {
                Ok(()) => {
                    println!("[{}] Succesfully deleted the task.", file_path);
                }
                Err(e) => {
                    eprintln!("ERROR: Failed deleting the task. [{e}]");
                }
            }
        }
        FindStatus::Ambiguos => {
            task_list_internal(ft);
            eprintln!("\nERROR: Need more precise prefix to find the id.");
        }
        FindStatus::NotFound => {
            eprintln!("\nERROR: The task with this id(prefix) not found.");
        }
    }
}

/// Find a task
pub fn task_find(input_id: &String) {
    let ft: FindResult = task_find_internal(input_id).unwrap();
    match ft.status {
        FindStatus::Found => {
            task_list_internal(ft);
        }
        FindStatus::Ambiguos => {
            task_list_internal(ft);
            eprintln!("\nERROR: Need more precise prefix to find the id.");
        }
        FindStatus::NotFound => {
            eprintln!("\nERROR: The task with this id(prefix) not found.");
        }
    }
}

/// Edit  a task
pub fn task_edit(input_id: &String) {
    let ft: FindResult = task_find_internal(input_id).unwrap();
    match ft.status {
        FindStatus::Found => {
            print!("> ");
            io::stdout().flush().unwrap();
            let mut new_content = String::new();
            io::stdin()
                .read_line(&mut new_content)
                .expect("failed to readline");
            let new_content = new_content.trim();
            print!("Task succesfully edited.\n");
            io::stdout().flush().unwrap();

            tasks_add(&ft.idx.unwrap(), &new_content.to_string());
        }
        FindStatus::Ambiguos => {
            task_list_internal(ft);
            eprintln!("\nERROR: Need more precise prefix to find the id.");
        }
        FindStatus::NotFound => {
            eprintln!("\nERROR: The task with this id(prefix) not found.");
        }
    }
}
