// SPDX-License-Identifier: GPL-3.0-or-later
//! Output packages: runs the steps of one script in a folder of its own.
use super::{Case, Out, p, put_code};
use forever_casc::{Locale, package::{self, Artifact, Component, Context, Error, Limits, PartialEncryptedSection, Run}};
use std::{fs, io::Read, os::unix::fs::symlink, path::{Path, PathBuf}};
fn s(b: &[u8]) -> &str { std::str::from_utf8(b).unwrap() }
fn sections(b: &[u8]) -> Vec<PartialEncryptedSection> {
    s(b).lines().map(|l| { let v: Vec<_> = l.split(' ').collect(); PartialEncryptedSection { lookup: v[0].into(), frame_ordinal: v[1].parse().unwrap(), decoded_size: v[2].parse().unwrap() } }).collect()
}
fn sha(b: &[u8]) -> [u8; 32] { forever_casc::integrity::digest(b) }
/// Changes to the files themselves. Those that cannot be made are left out.
fn change(op: &str, at: PathBuf, second: &[u8], dir: &Path) {
    let _ = match op {
        "rm" => if at.is_dir() { fs::remove_dir_all(at) } else { fs::remove_file(at) },
        "write" => { let _ = fs::remove_file(&at); fs::write(at, second) }
        "new" => if fs::symlink_metadata(&at).is_err() { fs::write(at, second) } else { Ok(()) },
        "flip" => fs::read(&at).and_then(|mut b| { if let Some(x) = b.last_mut() { *x ^= 1 } fs::write(at, b) }),
        "trim" => fs::read(&at).and_then(|mut b| { b.pop(); fs::write(at, b) }),
        "grow" => fs::read(&at).and_then(|mut b| { b.push(32); fs::write(at, b) }),
        "head" => fs::read(&at).and_then(|mut b| { b.truncate(b.len() / 2); fs::write(dir.join(s(second)), b) }),
        "link" => fs::hard_link(at, dir.join(s(second))),
        "move" => fs::rename(at, dir.join(s(second))),
        "sym" => symlink(s(second), at),
        "mkdir" => fs::create_dir(at),
        "mkdirs" => fs::create_dir_all(at),
        _ => unreachable!("{op}"),
    };
}
pub fn run(o: &mut Out, c: &Case, base: &Path) -> Result<(), &'static str> {
    let dir = &base.join(s(c.b[0])); let client = &dir.join("client"); let out = &dir.join("out");
    fs::create_dir_all(client).unwrap();
    let mut context = Context { build: c.n[0] as u32, locale: Locale::EnUs, source_sha256: [1; 32], plan_sha256: [2; 32], producer_sha256: [3; 32], components: c.n[1] as u8 };
    let limits = Limits { files: c.u(2), directories: c.u(3), file_bytes: c.n[4], total_bytes: c.n[5], metadata_bytes: c.u(6), manifest_bytes: c.n[7] };
    let mut run: Option<Run> = None;
    for step in c.b[1..].chunks(3) {
        let (op, a, b) = (s(step[0]), step[1], step[2]); let (op, k) = op.split_once(':').unwrap_or((op, "0")); let k: usize = k.parse().unwrap(); let k = Component::ALL[k];
        o.extend_from_slice(op.as_bytes()); o.push(b' ');
        let done: Result<(), Error> = (|| {
            match op {
                "create" | "resume" => {
                    run = None;
                    run = Some(if op == "create" { Run::create(out, context, &[client], limits)? } else { Run::resume(out, context, &[client], limits)? });
                }
                "close" => run = None,
                "plan" => context.plan_sha256 = [9; 32],
                "verify" => p(o, sha(package::verify(out, Some(context), limits)?.json().as_bytes())[0] as u64),
                "visit" => {
                    let stop: usize = s(a).parse().unwrap(); let log = std::cell::RefCell::new(vec![]);
                    let list = |v: &[PartialEncryptedSection]| v.iter().map(|x| x.json()).collect::<String>();
                    let mut seen = 0;
                    let r = package::verify_with_preflight_and_partial_declarations(out, None, limits, |v| { log.borrow_mut().push(list(v)); Ok(()) }, |v| { for t in v { log.borrow_mut().push(t.path.clone() + &list(&t.sections)) } Ok(()) }, |v| { log.borrow_mut().push(v.len().to_string()); Ok(()) }, |a, f| {
                        let mut b = vec![]; f.read_to_end(&mut b).unwrap(); log.borrow_mut().push(format!("{} {}", a.path, sha(&b)[0])); seen += 1; if seen == stop { Err(Error::Component) } else { Ok(()) }
                    });
                    for l in log.into_inner() { o.extend_from_slice(l.as_bytes()); o.push(b'\n') }
                    r?;
                }
                "put" | "fin" | "sections" | "table" | "admit" | "sealed" | "completed" => {
                    let Some(r) = &mut run else { return Ok(()) };
                    match op {
                        "put" => p(o, (r.put(k, s(a), b)? == package::Put::Written) as u64),
                        "fin" => r.finish_component(k)?,
                        "sections" => r.set_partial_encrypted_sections(&sections(b))?,
                        "table" => r.set_partial_encrypted_table(s(a), &sections(b))?,
                        "admit" => r.admit_partial_encrypted_scope(k == Component::GameTables, &s(a).lines().map(String::from).collect::<Vec<_>>())?,
                        "sealed" => r.verify_sealed_artifact(&Artifact { component: k, path: s(a).into(), bytes: b.len() as u64, sha256: sha(b) })?,
                        _ => p(o, r.completed_components()? as u64),
                    }
                }
                "finish" => if let Some(r) = run.take() { o.extend_from_slice(r.finish()?.json().as_bytes()) },
                _ => change(op, dir.join(s(a)), b, dir),
            }
            Ok(())
        })();
        code!(o, done.map_err(|e| e.code()));
    }
    Ok(())
}
