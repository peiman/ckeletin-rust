//! The executable supplies the application identity and returns the command status.

fn main() {
    std::process::exit(commands::run(env!("CARGO_BIN_NAME"), "CKELETIN_"));
}
