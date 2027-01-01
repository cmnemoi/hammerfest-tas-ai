//! Each node is a forked process (copy-on-write savestate) connected to the driver.
//! Driver sends `E <id> <keys>*<frames>,...` (fork a child that plays it; `<keys>@<milliseconds>*<frames>` sets how much the clock advances at each frame) `C <id> <path> <numbers>` (fork a child that calls a method of the game) `P <id> <keys>*<frames>,... <frame>=<file>\t...` (play it in this very process, and photograph some frames: a graphics driver does not survive a fork) or `Q`; every node first sends its state.
use crate::G;
use std::{collections::HashMap, io::{BufRead, BufReader, Write}, os::unix::net::UnixStream};
pub fn path(m: &HashMap<String, String>, p: &str) -> String {
    p.split("::").map(|x| m.get(x).map(|s| s.as_str()).unwrap_or(x)).collect::<Vec<_>>().join("\t")
}
/// args: socket, boot script frames, then the paths reported by every node; a path starting with `~` is reported after each frame of a move.
pub fn serve(mut g: G, m: &HashMap<String, String>, a: &[String]) {
    unsafe { libc::signal(libc::SIGCHLD, libc::SIG_IGN); }
    let paths: Vec<String> = a[3..].iter().map(|p| path(m, p)).collect();
    let (c, n): (u32, u32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    for _ in 0..c { g.step(); }
    g.click(210.0, 260.0);
    for _ in 0..n { g.step(); }
    let (mut id, mut held) = (0u64, String::new());
    let mut rows: Vec<String> = vec![row(&g, &paths)];
    'node: loop {
        let mut s = UnixStream::connect(&a[0]).unwrap();
        writeln!(s, "{id}|{}", rows.join(";")).unwrap();
        let r = BufReader::new(s.try_clone().unwrap());
        for l in r.lines() {
            let Ok(l) = l else { unsafe { libc::_exit(0) } };
            let f: Vec<&str> = l.splitn(4, ' ').collect();
            if f[0] == "Q" { unsafe { libc::_exit(0) } }
            let for_good = f[0] == "P";
            if for_good || unsafe { libc::fork() } == 0 {
                id = f[1].parse().unwrap();
                if f[0] == "C" {
                    g.call(m, f[2], f[3]);
                    rows = vec![row(&g, &paths)];
                    continue 'node;
                }
                let photographs: HashMap<usize, &str> = f.get(3).iter().flat_map(|p| p.split('\t')).filter_map(|p| p.split_once('=')).map(|(frame, file)| (frame.parse().unwrap(), file)).collect();
                rows.clear();
                for hold in f[2].split(',') {
                    let (pressed, frames) = hold.split_once('*').unwrap();
                    let (keys, milliseconds) = pressed.split_once('@').map_or((pressed, crate::MILLISECONDS_PER_FRAME), |(keys, clock)| (keys, clock.parse().unwrap()));
                    g.milliseconds_of_this_frame = milliseconds;
                    for c in "LRUDSXCPEKT".chars() {
                        match (held.contains(c), keys.contains(c)) { (false, true) => g.key(c, true), (true, false) => g.key(c, false), _ => {} }
                    }
                    held = keys.into();
                    for _ in 0..frames.parse().unwrap() { g.step(); rows.push(row(&g, &paths)); if let Some(file) = photographs.get(&rows.len()) { g.shot(file); } }
                }
                continue 'node;
            }
        }
        unsafe { libc::_exit(0) }
    }
}
fn row(g: &G, p: &[String]) -> String {
    let v: Vec<String> = p.iter().map(|p| g.get(p)).collect();
    format!("{},{:?},{}", g.f, g.p.lock().unwrap().tas_rng(), v.join(","))
}
