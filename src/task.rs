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
