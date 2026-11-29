//! `polytabletop-bridge <port>`: GET /c?f=<fn>&a=<arg>&a=<arg>... -> text. Handles for `Match` are integers.
use polytabletop_web as w;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;

fn dec(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => o.push(b' '),
            b'%' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("20");
                o.push(u8::from_str_radix(h, 16).unwrap_or(b' '));
                i += 2;
            }
            c => o.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

fn f64a(a: &[String], i: usize) -> f64 {
    a.get(i).and_then(|s| s.parse().ok()).unwrap_or(0.0)
}
fn f32a(a: &[String], i: usize) -> f32 {
    f64a(a, i) as f32
}

fn call(
    ms: &mut HashMap<u32, w::Match>,
    next: &mut u32,
    f: &str,
    a: &[String],
) -> Result<String, String> {
    let s = |i: usize| a.get(i).cloned().unwrap_or_default();
    Ok(match f {
        "games_json" => w::games_json(&s(0)),
        "rules_text" => w::rules_text(&s(0), &s(1)),
        "set_ai" => {
            w::set_ai(f32a(a, 0) as u8, f32a(a, 1) as u32);
            String::new()
        }
        "new" => {
            let m = w::Match::new(&s(0), f32a(a, 1) as u8, f64a(a, 2))
                .map_err(|_| "unknown game".to_string())?;
            *next += 1;
            ms.insert(*next, m);
            next.to_string()
        }
        "free" => {
            ms.remove(&(f32a(a, 0) as u32));
            String::new()
        }
        _ => {
            let h = f32a(a, 0) as u32;
            let m = ms.get_mut(&h).ok_or("bad handle")?;
            match f {
                "render" => m.render(),
                "moves" => m.moves(),
                "play" => m.play(&s(1)),
                "ai_turn" => m.ai_turn().to_string(),
                "ai_step" => m.ai_step(),
                "scene_json" => m.scene_json(f32a(a, 1), s(2) == "true", &s(3)),
                "scene3d_json" => m.scene3d_json(
                    f32a(a, 1),
                    f32a(a, 2),
                    f32a(a, 3),
                    f32a(a, 4),
                    f32a(a, 5),
                    f32a(a, 6),
                    s(7) == "true",
                ),
                "scene3d_click" => m.scene3d_click(
                    f32a(a, 1),
                    f32a(a, 2),
                    f32a(a, 3),
                    f32a(a, 4),
                    f32a(a, 5),
                    f32a(a, 6),
                    f32a(a, 7),
                ),
                "cam3_orbit" => m.cam3_orbit(f32a(a, 1), f32a(a, 2)),
                "cam3_zoom" => m.cam3_zoom(f32a(a, 1)),
                "cam3_pan" => m.cam3_pan(f32a(a, 1), f32a(a, 2), f32a(a, 3), f32a(a, 4)),
                "cam3_reset" => m.cam3_reset(),
                "cam3_preset" => m.cam3_preset(s(1) == "true"),
                "cam3_json" => m.cam3_json(),
                "scene_click" => m.scene_click(f32a(a, 1) as u32),
                "scene_reset" => {
                    m.scene_reset();
                    String::new()
                }
                "to_move" => m.to_move().to_string(),
                "outcome" => m.outcome(),
                "show_mover" => {
                    m.show_mover();
                    String::new()
                }
                _ => return Err("unknown fn".into()),
            }
        }
    })
}

fn main() {
    let port = std::env::args().nth(1).unwrap_or_else(|| "0".into());
    let l = TcpListener::bind(format!("127.0.0.1:{port}")).expect("bind");
    println!("PORT {}", l.local_addr().unwrap().port());
    std::io::stdout().flush().ok();
    let mut ms: HashMap<u32, w::Match> = HashMap::new();
    let mut next = 0u32;
    for st in l.incoming() {
        let Ok(mut st) = st else { continue };
        let mut buf = [0u8; 16384];
        let n = st.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).into_owned();
        let line = req.lines().next().unwrap_or("");
        let target = line.split(' ').nth(1).unwrap_or("");
        let q = target.split_once('?').map(|x| x.1).unwrap_or("");
        let mut f = String::new();
        let mut a = Vec::new();
        for kv in q.split('&') {
            if let Some((k, v)) = kv.split_once('=') {
                match k {
                    "f" => f = dec(v),
                    "a" => a.push(dec(v)),
                    _ => {}
                }
            }
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            call(&mut ms, &mut next, &f, &a)
        }));
        let (code, body) = match r {
            Ok(Ok(t)) => (200, t),
            Ok(Err(e)) => (400, e),
            Err(_) => (500, "panic".to_string()),
        };
        let resp = format!("HTTP/1.1 {code} X\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        st.write_all(resp.as_bytes()).ok();
    }
}
