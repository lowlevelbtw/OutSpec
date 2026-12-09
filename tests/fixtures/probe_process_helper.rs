use std::io::{self, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;

fn executable_name() -> String {
    std::env::args_os()
        .next()
        .and_then(|arg| Path::new(&arg).file_stem().map(|name| name.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

fn main() {
    if std::env::args_os().any(|arg| arg == "--outspec-preflight") {
        return;
    }

    let name = executable_name();

    if name.contains("fail_probe") {
        let mut stderr = io::stderr().lock();
        let chunk = [b'e'; 100];
        for _ in 0..60 {
            stderr.write_all(&chunk).expect("write fixture stderr");
        }
        std::process::exit(7);
    }

    if name.contains("big_stdout") {
        let mut stdout = io::stdout().lock();
        let chunk = [b'a'; 8192];
        let mut remaining = 4_260_000;
        while remaining > 0 {
            let length = remaining.min(chunk.len());
            stdout.write_all(&chunk[..length]).expect("write fixture stdout");
            remaining -= length;
        }
        return;
    }

    if name.contains("hang_probe") {
        loop {
            thread::sleep(Duration::from_secs(60));
        }
    }

    println!(r#"{{"format":{{"format_name":"mp4","duration":"2"}},"streams":[]}}"#);
}
