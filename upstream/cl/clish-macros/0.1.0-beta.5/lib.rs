use clish::command;

#[command(name = "list", help = "List entries")]
pub fn list_entries(verbose: bool, color: bool) {
    let _ = (verbose, color);
}

#[command]
pub fn status() {}
