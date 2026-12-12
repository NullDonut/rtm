use std::fs;

/// Init tasks folder
pub fn tasks_init() {
    match fs::create_dir_all("./tasks") {
        Ok(()) => println!("Tasks folder created succesfully."),
        Err(e) => println!("Failed: {e}"),
    }
}
