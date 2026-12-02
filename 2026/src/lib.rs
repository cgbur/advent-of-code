use std::path::PathBuf;
use std::{env, fs, io};

pub fn input(day: u8) -> io::Result<String> {
    let day_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("{day:02}"));
    let path = match env::args_os().nth(1) {
        None => day_dir.join("input"),
        Some(arg) if arg == "example" => day_dir.join("example"),
        Some(path) => PathBuf::from(path),
    };
    fs::read_to_string(&path)
        .map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))
}
