use std::{fs, path::{Path, PathBuf}};

#[derive(Clone, Default)]
pub struct Host {
    pub name: String,
    pub hostname: String,
    pub user: String,
    pub port: String,
    pub file: PathBuf, // config file the entry was defined in
}

impl Host {
    pub fn target(&self) -> String {
        let mut s = String::new();
        if !self.user.is_empty() {
            s += &format!("{}@", self.user);
        }
        s += if self.hostname.is_empty() { &self.name } else { &self.hostname };
        if !self.port.is_empty() {
            s += &format!(":{}", self.port);
        }
        s
    }
}

/// Vim `:?pattern?` that matches a `Host` line containing `name` as a whole word.
pub fn vim_pattern(name: &str) -> String {
    let esc: String = name.chars().flat_map(|c| if "\\.*[]~^$?/".contains(c) { vec!['\\', c] } else { vec![c] }).collect();
    format!(r"^\s*\cHost\s\(.*\s\)\=\zs{esc}\ze\(\s\|$\)")
}

pub fn filtered<'a>(hosts: &'a [Host], query: &str) -> Vec<&'a Host> {
    let query = query.to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    if words.is_empty() { return hosts.iter().collect(); }
    hosts.iter().filter(|h| {
        let name = h.name.to_lowercase();
        let hostname = h.hostname.to_lowercase();
        words.iter().all(|w| name.contains(w) || hostname.contains(w))
    }).collect()
}

pub fn default_path() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".ssh/config")
}

/// Parse an ssh config (following `Include`), returning concrete (non-wildcard) hosts.
pub fn load(path: &Path) -> Vec<Host> {
    let mut out = Vec::new();
    parse(path, &mut out, 0);
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

fn parse(path: &Path, out: &mut Vec<Host>, depth: u8) {
    let Ok(text) = fs::read_to_string(path) else { return };
    // Indices into `out` for the current Host block's concrete names.
    let mut current: Vec<usize> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, val) = match line.split_once(|c: char| c.is_whitespace() || c == '=') {
            Some((k, v)) => (k.to_lowercase(), v.trim_start_matches(|c: char| c == '=' || c.is_whitespace()).trim()),
            None => continue,
        };
        match key.as_str() {
            "host" => {
                current.clear();
                for pat in val.split_whitespace() {
                    if pat.contains(['*', '?', '!']) {
                        continue;
                    }
                    out.push(Host { name: pat.trim_matches('"').to_string(), file: path.to_path_buf(), ..Default::default() });
                    current.push(out.len() - 1);
                }
            }
            "match" => current.clear(),
            "hostname" | "user" | "port" => {
                for &i in &current {
                    let h = &mut out[i];
                    let v = val.trim_matches('"').to_string();
                    match key.as_str() {
                        "hostname" => h.hostname = v,
                        "user" => h.user = v,
                        _ => h.port = v,
                    }
                }
            }
            "include" if depth < 5 => {
                for pat in val.split_whitespace() {
                    let p = expand(pat, path);
                    for f in glob(&p) {
                        parse(&f, out, depth + 1);
                    }
                }
            }
            _ => {}
        }
    }
}

fn expand(pat: &str, base: &Path) -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    if let Some(rest) = pat.strip_prefix("~/") {
        home.join(rest)
    } else if pat.starts_with('/') {
        pat.into()
    } else {
        // Relative includes resolve against ~/.ssh (ssh's behaviour for user config).
        base.parent().map_or(home.join(".ssh"), Path::to_path_buf).join(pat)
    }
}

/// Minimal glob: `*` wildcard in the final path component only.
fn glob(p: &Path) -> Vec<PathBuf> {
    let Some(name) = p.file_name().and_then(|n| n.to_str()) else { return vec![] };
    if !name.contains('*') {
        return vec![p.to_path_buf()];
    }
    let (pre, post) = name.split_once('*').unwrap();
    let Ok(rd) = fs::read_dir(p.parent().unwrap_or(Path::new("."))) else { return vec![] };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.len() >= pre.len() + post.len() && n.starts_with(pre) && n.ends_with(post)
        })
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hosts_skips_wildcards() {
        let dir = std::env::temp_dir().join(format!("shp-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("config");
        fs::write(&f, "Host *\n  User x\nHost web db\n  HostName 10.0.0.1\n  User root\n  Port 2222\nHost !bad foo*\nHost zed\n").unwrap();
        let h = load(&f);
        let names: Vec<_> = h.iter().map(|h| h.name.as_str()).collect();
        assert_eq!(names, ["db", "web", "zed"]);
        assert_eq!(h[1].target(), "root@10.0.0.1:2222");
        assert_eq!(filtered(&h, "  ").len(), 3);
        let matches = filtered(&h, "10.0  WEB");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].name, "web");
        assert!(filtered(&h, "web zed").is_empty());
        fs::remove_dir_all(dir).ok();
    }
}
