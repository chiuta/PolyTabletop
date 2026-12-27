//! "Check for a new version": the one thing in the native programs that contacts a server of ours,
//! and only on request (`polytabletop check-update`, the RPG command, the window's button). It asks
//! GitHub for the list of releases (the tags if there is no release), compares version numbers and
//! says what it found. It never downloads or installs anything. The request is made by the system
//! `curl`, so there is no new dependency.

use crate::i18n::{fmt, tr_in, Lang};
use std::cmp::Ordering;
use std::process::Command;

pub const HOST: &str = "api.github.com";
pub const RELEASES_PAGE: &str = "https://github.com/chiuta/PolyTabletop/releases";
const RELEASES_URL: &str = "https://api.github.com/repos/chiuta/PolyTabletop/releases?per_page=20";
const TAGS_URL: &str = "https://api.github.com/repos/chiuta/PolyTabletop/tags?per_page=30";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing newer is published.
    Latest,
    /// A newer version, without the leading `v`.
    Newer(String),
    /// The server was not reached; `curl`'s own message.
    Offline(String),
    /// Anything else that stopped the check: no `curl`, an HTTP error, an unreadable answer.
    Failed(String),
}

impl Outcome {
    /// Whether the address of the releases page belongs next to the message.
    pub fn wants_link(&self) -> bool {
        matches!(self, Outcome::Newer(_) | Outcome::Failed(_))
    }

    /// Whether the question was answered.
    pub fn answered(&self) -> bool {
        matches!(self, Outcome::Latest | Outcome::Newer(_))
    }
}

/// Why a request gave no answer: `None` = no `curl`, `Some(message)` = it failed.
type FetchError = Option<String>;

/// HTTP status and body of a request.
type Answer = Result<(u16, String), FetchError>;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    // the order of the variants is the semver order: numbers sort before words
    Num(u64),
    Text(String),
}

/// `1.2`, `v1.3.0-alpha.10`; build metadata (`+...`) is ignored.
#[derive(Debug)]
struct Version {
    core: [u64; 4],
    pre: Vec<Part>,
}

impl Version {
    fn parse(s: &str) -> Option<Version> {
        let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let s = s.split('+').next()?;
        let (numbers, pre) = match s.split_once('-') {
            Some((a, b)) => (a, Some(b)),
            None => (s, None),
        };
        let digits =
            |p: &str| (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).then_some(());
        let mut core = [0; 4];
        for (i, p) in numbers.split('.').enumerate() {
            digits(p)?;
            *core.get_mut(i)? = p.parse().ok()?;
        }
        let mut parts = Vec::new();
        for p in pre.into_iter().flat_map(|p| p.split('.')) {
            if p.is_empty() {
                return None;
            }
            parts.push(match digits(p).and_then(|()| p.parse().ok()) {
                Some(n) => Part::Num(n),
                None => Part::Text(p.to_string()),
            });
        }
        Some(Version { core, pre: parts })
    }

    fn order(&self, other: &Version) -> Ordering {
        self.core.cmp(&other.core).then_with(|| {
            // a release is newer than its pre-releases
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            }
        })
    }
}

// ---------------------------------------------------------------- a small JSON reader

#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Number,
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

struct Reader<'a> {
    s: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        let b = self.s.as_bytes();
        while b.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
        b.get(self.at).copied()
    }

    fn eat(&mut self, c: u8) -> Option<()> {
        (self.peek()? == c).then(|| self.at += 1)
    }

    fn value(&mut self, depth: u8) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        match self.peek()? {
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.at += 1;
                let mut v = Vec::new();
                while self.peek()? != b']' {
                    if !v.is_empty() {
                        self.eat(b',')?;
                    }
                    v.push(self.value(depth + 1)?);
                }
                self.at += 1;
                Some(Json::Arr(v))
            }
            b'{' => {
                self.at += 1;
                let mut o = Vec::new();
                while self.peek()? != b'}' {
                    if !o.is_empty() {
                        self.eat(b',')?;
                    }
                    self.peek()?;
                    let k = self.string()?;
                    self.eat(b':')?;
                    o.push((k, self.value(depth + 1)?));
                }
                self.at += 1;
                Some(Json::Obj(o))
            }
            _ => {
                let rest = &self.s[self.at..];
                let n = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || "+-.".contains(c)))
                    .unwrap_or(rest.len());
                self.at += n;
                match &rest[..n] {
                    "null" => Some(Json::Null),
                    "true" => Some(Json::Bool(true)),
                    "false" => Some(Json::Bool(false)),
                    w => w.parse::<f64>().ok().map(|_| Json::Number),
                }
            }
        }
    }

    fn string(&mut self) -> Option<String> {
        if self.s.as_bytes().get(self.at) != Some(&b'"') {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        let mut chars = self.s[self.at..].char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    self.at += i + 1;
                    return Some(out);
                }
                '\\' => out.push(match chars.next()?.1 {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'u' => {
                        let mut code = 0;
                        for _ in 0..4 {
                            code = code * 16 + chars.next()?.1.to_digit(16)?;
                        }
                        // surrogate halves only matter inside release notes, which are not used
                        char::from_u32(code).unwrap_or('\u{fffd}')
                    }
                    other => other,
                }),
                c => out.push(c),
            }
        }
        None
    }
}

fn json(s: &str) -> Option<Json> {
    let mut r = Reader { s, at: 0 };
    let v = r.value(0)?;
    r.peek().is_none().then_some(v)
}

// ---------------------------------------------------------------- the check

/// The newest version named by `key` in a releases or tags answer; drafts and names that are not
/// versions (`engine-v1`) are skipped. `Err` = not the expected JSON.
fn newest(body: &str, key: &str) -> Result<Option<(Version, String)>, ()> {
    let Some(Json::Arr(items)) = json(body) else {
        return Err(());
    };
    let mut best: Option<(Version, String)> = None;
    for it in &items {
        if matches!(it.get("draft"), Some(Json::Bool(true))) {
            continue;
        }
        let Some(Json::Str(name)) = it.get(key) else {
            return Err(());
        };
        let Some(v) = Version::parse(name) else {
            continue;
        };
        if best.as_ref().is_none_or(|(b, _)| v.order(b).is_gt()) {
            let shown = name.strip_prefix(['v', 'V']).unwrap_or(name);
            // the name comes from outside and is printed: version characters only
            if shown
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
            {
                best = Some((v, shown.to_string()));
            }
        }
    }
    Ok(best)
}

/// `current` against what GitHub lists; `fetch` returns (HTTP status, body).
fn check_with(current: &str, fetch: &mut dyn FnMut(&str) -> Answer) -> Outcome {
    let unreadable = || Outcome::Failed("JSON".to_string());
    let Some(current) = Version::parse(current) else {
        return unreadable();
    };
    for (url, key) in [(RELEASES_URL, "tag_name"), (TAGS_URL, "name")] {
        let (status, body) = match fetch(url) {
            Ok(answer) => answer,
            Err(None) => return Outcome::Failed("curl?".to_string()),
            Err(Some(e)) => return Outcome::Offline(e),
        };
        if status != 200 {
            return Outcome::Failed(format!("HTTP {status}"));
        }
        match newest(&body, key) {
            Err(()) => return unreadable(),
            Ok(None) => {} // no release: look at the tags
            Ok(Some((v, name))) if v.order(&current).is_gt() => return Outcome::Newer(name),
            Ok(Some(_)) => return Outcome::Latest,
        }
    }
    Outcome::Latest
}

fn curl(url: &str) -> Answer {
    let mut c = Command::new("curl");
    c.args(["--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--connect-timeout", "8", "--max-time", "20"])
        .args(["--max-filesize", "4000000"])
        .args(["--header", "Accept: application/vnd.github+json"])
        .args(["--user-agent", "polytabletop-update-check"])
        .args(["--write-out", "\n%{http_code}"])
        .arg(url);
    #[cfg(windows)]
    {
        // no console window flashing over the game window (CREATE_NO_WINDOW)
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let out = c
        .output()
        .map_err(|e| (e.kind() != std::io::ErrorKind::NotFound).then(|| e.to_string()))?;
    if !out.status.success() {
        return Err(Some(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", &*text));
    Ok((status.trim().parse().unwrap_or(0), body.to_string()))
}

/// Contacts GitHub (blocks up to 20 s). Call it only on the user's request, after showing
/// [`notice`].
pub fn check(current: &str) -> Outcome {
    check_with(current, &mut curl)
}

/// What is said before anything is sent.
pub fn notice(l: Lang) -> String {
    fmt(tr_in(l, "upd.notice"), &[("host", HOST)])
}

/// The outcome in words; `current` is this program's version. When [`Outcome::wants_link`], show
/// [`RELEASES_PAGE`] after it.
pub fn message(o: &Outcome, current: &str, l: Lang) -> String {
    let (key, name, value) = match o {
        Outcome::Latest => ("upd.latest", "n", ""),
        Outcome::Newer(n) => ("upd.newer", "n", n.as_str()),
        Outcome::Offline(e) => ("upd.offline", "e", e.as_str()),
        Outcome::Failed(e) => ("upd.failed", "e", e.as_str()),
    };
    // the outside text is filled in last
    fmt(
        tr_in(l, key),
        &[("host", HOST), ("v", current), (name, value)],
    )
}

/// Message and, when useful, the releases page: the text a terminal prints.
pub fn report(o: &Outcome, current: &str, l: Lang) -> String {
    let m = message(o, current, l);
    if o.wants_link() {
        format!("{m} {RELEASES_PAGE}")
    } else {
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap_or_else(|| panic!("{s} should be a version"))
    }

    #[test]
    fn versions_order_like_semver() {
        let rising = [
            "0.9.9",
            "1.0.0-alpha",
            "1.0.0-alpha.9",
            "1.0.0-alpha.10",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-rc.1",
            "1.0.0",
            "v1.2.0",
            "v1.10.0",
            "2.0",
        ];
        for (i, a) in rising.iter().enumerate() {
            for (j, b) in rising.iter().enumerate() {
                assert_eq!(v(a).order(&v(b)), i.cmp(&j), "{a} ? {b}");
            }
        }
        assert!(v("1.2").order(&v("1.2.0")).is_eq());
        assert!(v("1.2.0+build.7").order(&v("v1.2.0")).is_eq());
        for bad in [
            "engine-v1.0",
            "nightly",
            "",
            "v",
            "1.x",
            "1.0-",
            "1.2.3.4.5",
            "1..2",
        ] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
    }

    /// A fake server: the releases answer and the tags answer; counts the requests.
    fn run(current: &str, releases: &str, tags: &str) -> (Outcome, usize) {
        let mut asked = 0;
        let o = check_with(current, &mut |url| {
            asked += 1;
            let body = if url.contains("/releases?") {
                releases
            } else {
                tags
            };
            Ok((200, body.to_string()))
        });
        (o, asked)
    }

    // the shape GitHub sends, cut down
    const RELEASES: &str = r#"[
      {"url":"https://api.github.com/repos/o/r/releases/3","id":3,"tag_name":"v9.0.0","draft":true,"prerelease":false,"body":null},
      {"id":2,"tag_name":"engine-v7.0.0","draft":false,"body":"engine \"only\" [x] {y} \\ \u0103 \ud83d\ude97"},
      {"id":1,"tag_name":"v1.3.0","draft":false,"prerelease":false,"author":{"login":"x","site_admin":false},"assets":[{"size":12.5e3}]},
      {"id":0,"tag_name":"v1.2.0","draft":false,"prerelease":false,"body":"old\r\n"}
    ]"#;

    #[test]
    fn newer_release_skipping_drafts_and_other_tags() {
        assert_eq!(
            run("1.2.0", RELEASES, "[]"),
            (Outcome::Newer("1.3.0".into()), 1)
        );
        assert_eq!(run("1.3.0", RELEASES, "[]"), (Outcome::Latest, 1));
        assert_eq!(run("2.0.0", RELEASES, "[]"), (Outcome::Latest, 1));
        let pre = r#"[{"tag_name":"v2.0.0-alpha.10","prerelease":true,"draft":false},{"tag_name":"v2.0.0-alpha.9","draft":false}]"#;
        assert_eq!(
            run("1.3.0", pre, "[]").0,
            Outcome::Newer("2.0.0-alpha.10".into())
        );
        let odd = "[{\"tag_name\":\"v9.0.0-\u{1b}[2J\"}]";
        assert_eq!(run("1.3.0", odd, "[]").0, Outcome::Latest);
    }

    #[test]
    fn tags_when_there_is_no_release() {
        let tags =
            r#"[{"name":"engine-v3","commit":{"sha":"a"}},{"name":"v1.30.0"},{"name":"v1.4.0"}]"#;
        assert_eq!(
            run("1.3.0", "[]", tags),
            (Outcome::Newer("1.30.0".into()), 2)
        );
        assert_eq!(run("1.3.0", "[]", "[]"), (Outcome::Latest, 2));
    }

    #[test]
    fn failures_are_told_apart() {
        let o = |f: Answer| check_with("1.0.0", &mut |_| f.clone());
        assert_eq!(o(Err(None)), Outcome::Failed("curl?".into()));
        assert_eq!(
            o(Err(Some("no route".into()))),
            Outcome::Offline("no route".into())
        );
        assert_eq!(
            o(Ok((403, "{}".into()))),
            Outcome::Failed("HTTP 403".into())
        );
        let unreadable = Outcome::Failed("JSON".into());
        for bad in [
            "",
            "<html>",
            "{}",
            "[1]",
            "[{\"tag_name\":1}]",
            "[] x",
            "[\"",
        ] {
            assert_eq!(o(Ok((200, bad.into()))), unreadable, "{bad}");
        }
        assert_eq!(
            o(Ok((200, "[".repeat(100_000)))),
            unreadable,
            "deep nesting"
        );
    }

    #[test]
    fn every_language_has_complete_messages() {
        let outcomes = [
            Outcome::Latest,
            Outcome::Newer("9.9.9".into()),
            Outcome::Offline("detail".into()),
            Outcome::Failed("HTTP 500".into()),
        ];
        for l in Lang::ALL {
            let code = l.code();
            let n = notice(l);
            assert!(n.contains(HOST) && n.contains("IP"), "{code}: {n}");
            for o in &outcomes {
                let m = report(o, "1.0.0", l);
                assert!(!m.contains('{') && !m.starts_with("upd."), "{code}: {m}");
                match o {
                    Outcome::Latest => assert!(m.contains("1.0.0"), "{code}: {m}"),
                    Outcome::Newer(x) => {
                        assert!(m.contains(x.as_str()) && m.ends_with(RELEASES_PAGE), "{m}")
                    }
                    Outcome::Offline(e) | Outcome::Failed(e) => {
                        assert!(m.contains(e.as_str()), "{code}: {m}")
                    }
                }
            }
        }
    }
}
