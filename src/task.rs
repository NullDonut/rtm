use std::fs;
use std::fs::File;
use std::io::Write;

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
