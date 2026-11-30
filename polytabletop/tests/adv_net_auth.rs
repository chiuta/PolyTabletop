//! Token authentication and safe-by-default binding of the network server.

use polytabletop_net::net::{run_client_with, serve, valid_token, GameResult, ServerCfg};
use polytabletop_net::proto::*;
use std::io::{BufReader, Cursor};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;
use std::time::Duration;

fn start(token: Option<&str>) -> (String, JoinHandle<GameResult>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let cfg = ServerCfg {
        token: token.map(str::to_string),
        wait_timeout: Some(Duration::from_secs(3)),
        hello_timeout: Duration::from_secs(2),
        ..ServerCfg::default()
    };
    (
        addr,
        std::thread::spawn(move || serve(l, "connect4", 1, cfg).unwrap()),
    )
}

fn hello(addr: &str, line: &str) -> Option<ServerMsg> {
    let s = TcpStream::connect(addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut w = s.try_clone().unwrap();
    write_client(&mut w, line).unwrap();
    read_server(&mut BufReader::new(s)).ok().flatten()
}

#[test]
fn wrong_missing_and_prefix_tokens_are_refused() {
    let (addr, h) = start(Some("s3cret"));
    for bad in [
        format!("HELLO {VERSION}"),
        format!("HELLO {VERSION} nope"),
        format!("HELLO {VERSION} s3cre"),
        format!("HELLO {VERSION} s3cretX"),
        format!("HELLO {VERSION} S3CRET"),
        format!("HELLO {VERSION} {}", "a".repeat(900)),
    ] {
        assert!(
            matches!(hello(&addr, &bad), Some(ServerMsg::Err(_))),
            "{bad:.40}"
        );
    }
    assert_eq!(
        hello(&addr, &format!("HELLO {VERSION} s3cret")),
        Some(ServerMsg::Hello)
    );
    drop(h); // server ends by wait_timeout
}

#[test]
fn no_token_configured_keeps_old_behaviour() {
    let (addr, _h) = start(None);
    assert_eq!(
        hello(&addr, &format!("HELLO {VERSION}")),
        Some(ServerMsg::Hello)
    );
    let (addr, _h) = start(None);
    assert_eq!(
        hello(&addr, &format!("HELLO {VERSION} anything")),
        Some(ServerMsg::Hello)
    );
}

#[test]
fn authenticated_clients_play_to_the_end() {
    let (addr, h) = start(Some("tok-1"));
    let a2 = addr.clone();
    let t = std::thread::spawn(move || {
        run_client_with(
            &a2,
            Some("tok-1"),
            Cursor::new(b"q\n".to_vec()),
            &mut Vec::new(),
        )
    });
    let r = run_client_with(
        &addr,
        Some("tok-1"),
        Cursor::new(Vec::new()),
        &mut Vec::new(),
    );
    assert!(r.is_ok());
    let _ = t.join();
    let _ = h.join();
    // client without token gets a clean error, not a hang
    let (addr, _h) = start(Some("x"));
    let e = run_client_with(&addr, None, Cursor::new(Vec::new()), &mut Vec::new()).unwrap_err();
    assert!(e.to_string().contains("token"), "{e}");
    assert!(run_client_with(&addr, Some("a b"), Cursor::new(Vec::new()), &mut Vec::new()).is_err());
}

#[test]
fn token_validation() {
    assert!(valid_token("abc-123_é"));
    for bad in ["", "a b", "a\tb", "a\nb", "\u{1b}[31m", &"x".repeat(129)] {
        assert!(!valid_token(bad), "{bad:?}");
    }
}

#[test]
fn cli_rejects_bad_bind_and_token() {
    let exe = env!("CARGO_BIN_EXE_polytabletop");
    for args in [
        vec!["host", "connect4", "--bind", "not-an-ip"],
        vec!["host", "connect4", "--bind", "999.1.1.1"],
        vec!["host", "connect4", "--token", "a b"],
        vec!["host", "connect4", "--token", ""],
    ] {
        let st = Command::new(exe)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert_eq!(st.code(), Some(2), "{args:?}");
    }
}

#[test]
fn host_listens_on_loopback_only_by_default() {
    let exe = env!("CARGO_BIN_EXE_polytabletop");
    // find a free port
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut c = Command::new(exe)
        .args(["host", "connect4", "--port", &port.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(800));
    let tcp = std::fs::read_to_string("/proc/net/tcp").unwrap_or_default();
    let hexport = format!("{:04X}", port);
    let mut found = false;
    for l in tcp.lines().skip(1) {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() > 3 && f[3] == "0A" && f[1].ends_with(&format!(":{hexport}")) {
            found = true;
            assert!(f[1].starts_with("0100007F"), "listening on {}", f[1]);
        }
    }
    let _ = c.kill();
    let _ = c.wait();
    if std::path::Path::new("/proc/net/tcp").exists() {
        assert!(found, "no listener found");
    }
}
