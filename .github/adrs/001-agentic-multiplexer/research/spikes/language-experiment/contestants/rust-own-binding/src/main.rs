// ph: the phactory daemon for the language experiment (Rust contestant).
//
//   ph daemon SOCK STATE [LOG] [restore]   run in the foreground until SIGTERM
//   ph do SOCK '<json request>'            send one request, print the reply
mod copy;
mod core;
mod input;
mod layout;
mod proto;
mod pty;
mod screen;
mod server;
mod stream;
mod vt;

use std::io::{Read, Write};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| a.get(i).cloned().unwrap_or_default();
    match arg(0).as_str() {
        "daemon" => {
            let restore = a.iter().skip(3).any(|x| x == "restore");
            std::process::exit(server::run(server::Args { sock: arg(1), state: arg(2), restore }))
        }
        "do" => {
            let mut s = match std::os::unix::net::UnixStream::connect(arg(1)) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("connect: {e}");
                    std::process::exit(1)
                }
            };
            let _ = s.write_all(&proto::frame(b'J', arg(2).as_bytes()));
            let mut out = Vec::new();
            let _ = s.read_to_end(&mut out);
            if out.len() >= 5 {
                println!("{}", String::from_utf8_lossy(&out[5..]));
            }
        }
        _ => {
            eprintln!("usage: ph daemon SOCK STATE [LOG] [restore] | ph do SOCK JSON");
            std::process::exit(2)
        }
    }
}
