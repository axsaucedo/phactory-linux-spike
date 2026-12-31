mod attach;
mod compose;
mod daemon;
mod proto;
mod pty;
mod screen;

use serde_json::{json, Value};
use std::io::Write;

const USAGE: &str = "usage: core-rust daemon [--scrollback N]
       core-rust attach <pane> [--no-filter]      pass-through, detach with Ctrl-\\ d
       core-rust compose <pane> <pane>            tab bar + two panes; Ctrl-\\ o switches focus, Ctrl-\\ d detaches
       core-rust list | events | ping
       core-rust new [--cwd DIR] [--env K=V]... [-- argv...]
       core-rust send <pane> <text>               (\\r for Enter)
       core-rust kill|dump|verify|redraw <pane>
       core-rust resize <pane> <cols> <rows>
       core-rust ctl '<json>'";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| a.get(i).cloned().unwrap_or_default();
    let pane = |i: usize| a.get(i).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
    let req = |v: Value| {
        let r = proto::request(v).unwrap_or_else(|e| json!({"ok":false,"error":e.to_string()}));
        println!("{}", serde_json::to_string_pretty(&r).unwrap());
    };
    match arg(0).as_str() {
        "daemon" => {
            let sb = a.iter().position(|x| x == "--scrollback").map(|i| pane(i + 1) as usize).unwrap_or(10_000);
            daemon::run(daemon::Opts { scrollback: sb })
        }
        "attach" => attach::run(pane(1), !a.contains(&"--no-filter".to_string())),
        "compose" => compose::run(pane(1), pane(2)),
        "list" => req(json!({"op":"list"})),
        "ping" => req(json!({"op":"ping"})),
        "kill" | "dump" | "verify" => req(json!({"op":arg(0),"pane":pane(1)})),
        "redraw" => {
            let r = proto::request(json!({"op":"redraw","pane":pane(1)})).unwrap();
            use base64::Engine;
            let b = base64::engine::general_purpose::STANDARD.decode(r["b64"].as_str().unwrap_or("")).unwrap_or_default();
            std::io::stdout().write_all(&b).unwrap();
        }
        "resize" => req(json!({"op":"resize","pane":pane(1),"cols":pane(2),"rows":pane(3)})),
        "send" => req(json!({"op":"send","pane":pane(1),"text":arg(2).replace("\\r", "\r").replace("\\e", "\x1b")})),
        "ctl" => req(serde_json::from_str(&arg(1)).expect("json")),
        "new" => {
            let mut v = json!({"op":"new","env":{}});
            let mut i = 1;
            while i < a.len() {
                match a[i].as_str() {
                    "--cwd" => { v["cwd"] = json!(arg(i + 1)); i += 2 }
                    "--env" => { let kv = arg(i + 1); let (k, x) = kv.split_once('=').unwrap_or((&kv, "")); v["env"][k] = json!(x); i += 2 }
                    "--size" => { let s = arg(i + 1); let (c, r) = s.split_once('x').unwrap(); v["cols"] = json!(c.parse::<u16>().unwrap()); v["rows"] = json!(r.parse::<u16>().unwrap()); i += 2 }
                    "--" => { v["argv"] = json!(a[i + 1..]); break }
                    _ => { i += 1 }
                }
            }
            req(v)
        }
        "events" => {
            let mut s = std::os::unix::net::UnixStream::connect(proto::sock_path()).unwrap();
            s.write_all(&proto::json_frame(&json!({"op":"events"}))).unwrap();
            while let Ok((k, p)) = proto::read_frame(&mut s) {
                if k == b'J' {
                    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
                    println!("{t:.3} {}", String::from_utf8_lossy(&p));
                    let _ = std::io::stdout().flush();
                }
            }
        }
        _ => eprintln!("{USAGE}"),
    }
}
