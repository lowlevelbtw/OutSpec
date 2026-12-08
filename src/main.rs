use std::io;
use std::process;

fn main() {
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    let exit_code = outspec::cli::run(std::env::args_os(), &mut stdout, &mut stderr);
    process::exit(exit_code.as_i32());
}
