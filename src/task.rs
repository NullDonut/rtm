use std::fs;
use std::fs::File;
use std::io::{self, BufWriter, Write};

/// Init tasks folder
pub fn tasks_init() {
    match fs::create_dir_all("./tasks") {
        Ok(()) => println!("Tasks folder created succesfully."),
        Err(e) => println!("Failed: {e}"),
    };
}
pub fn tasks_add(hex: &String, task: &String) {
    match fs::create_dir(format!("./tasks/{hex}")) {
        Ok(()) => {}
        Err(e) => println!("ERROR: In creating task with error {e}"),
    };
    let mut file =
        File::create(format!("./tasks/{hex}/main.md")).expect("Unable to create a file.");
    file.write_all(task.to_string().as_bytes())
        .expect(&format!("Unable to write to file [./tasks/{hex}/main.md]."));
}
pub fn tasks_list() {
    let mut out = BufWriter::new(io::stdout().lock());
    for entry in fs::read_dir("./tasks/").unwrap() {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_dir() {
            continue;
        }
        let file_path = format!("{}/main.md", entry.path().display());
        let contents = fs::read_to_string(file_path).unwrap();
        writeln!(out, "[{}] {}", entry.file_name().display(), contents).unwrap();
    }
    out.flush().unwrap();
}
