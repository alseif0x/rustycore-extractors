// SPDX-License-Identifier: GPL-3.0-or-later
//! Whole clients: opens one and asks it the questions of the case.
use super::{Case, Out, all, blob, key, opt, p, put_code};
use forever_casc::{self as casc, Locale, blte::framing::{Evidence, Form}, keys::Keyring, local_index::Layout, local_store::{self, LocalStore, framing, probe, routes}, root};
use std::path::Path;

fn stats(o: &mut Out, s: &LocalStore) { let t = s.stats(); all(o, &[t.index_entries, t.encoding_entries, t.encoded_keys, t.root_entries, t.resident_bytes].map(|v| v as u64)) }
fn error(o: &mut Out, e: local_store::Error) -> &'static str {
    if let local_store::Error::NoLocalEncoding(f) = e { all(o, &[f.missing, f.incomplete, f.encrypted, f.corrupt, f.unsupported].map(u64::from)) }
    e.code()
}
fn file(o: &mut Out, r: Result<local_store::VerifiedFile, local_store::Error>) {
    match r { Ok(f) => { p(o, f.file_data_id as u64); key(o, Some(f.content_key)); blob(o, &f.bytes); p(o, f.candidate_attempts as u64); code!(o, Ok(())) } Err(e) => { let c = error(o, e); code!(o, Err(c)) } }
}
fn evidence(o: &mut Out, e: &Evidence) { all(o, &[(e.form == Form::FramedMd5) as u64, e.encoded_bytes, e.expected_content_size]); opt(o, e.declared_content_size); all(o, &[e.frames, e.uncompressed_frames, e.zlib_frames, e.encrypted_frames, e.verified_frame_md5_count].map(u64::from)) }
fn small(o: &mut Out, v: Option<u32>) { opt(o, v.map(u64::from)) }
fn change(client: &Path, config: &str, k: u64) {
    let data = client.join("Data/data/data.000"); let info = client.join(".build.info");
    match k {
        0 => std::fs::write(client.join(config), b"changed").unwrap(),
        1 => std::fs::write(data, b"").unwrap(),
        2 => { let _ = std::fs::remove_file(data); }
        3 => { let mut b = std::fs::read(&info).unwrap(); b.push(10); std::fs::write(info, b).unwrap() }
        4 => { let b = std::fs::read(&info).unwrap(); std::fs::write(info, b).unwrap() }
        _ => { let _ = std::fs::remove_file(&data); std::os::unix::fs::symlink("data.001", data).unwrap() }
    }
}
pub fn run(o: &mut Out, c: &Case, base: &Path) -> Result<(), &'static str> {
    let name = std::str::from_utf8(c.b[0]).unwrap(); let client = &base.join(name); let config = std::str::from_utf8(c.b[2]).unwrap();
    let admitted = match c.n[0] { 0 => casc::admit(client), 70374 => casc::admit_db2_70374(client), 70425 => casc::admit_db2_70425(client), 70450 => casc::admit_db2_70450(client), 70862 => casc::admit_db2_70862(client), _ => casc::admit_db2_schema_bound(client) };
    code!(o, admitted.map(|b| p(o, b as u64)).map_err(|e| e.code()));
    let mut limits = local_store::Limits::default();
    limits.max_resident_bytes = c.u(6); limits.max_memory_bytes = c.u(7); limits.max_scratch_bytes = c.u(8); limits.max_candidate_attempts = c.u(9); limits.max_path_bytes = c.u(10); limits.max_decoded_file_bytes = c.n[11];
    let options = local_store::OpenOptions {
        locale: if c.n[1] == 0 { Locale::EnUs } else { Locale::EsEs }, index_layouts: std::array::from_fn(|i| if c.n[3] >> i & 1 != 0 { Layout::Paged } else { Layout::Contiguous }),
        root_layout: [root::Layout::Headerless18125, root::Layout::Header30080, root::Layout::Header50893V1, root::Layout::Header50893V2][c.u(2)], limits,
    };
    let ring = if c.n[4] != 0 && matches!(c.n[0], 0 | 70374 | 70450) { Keyring::parse(c.b[1]).ok() } else { None };
    let opened = match (c.n[0], ring) {
        (0, Some(k)) => LocalStore::open_with_keys(client, options, k), (70374, Some(k)) => LocalStore::open_db2_70374_with_keys(client, options, k), (_, Some(k)) => LocalStore::open_db2_70450_with_keys(client, options, k),
        (0, _) => LocalStore::open(client, options), (70374, _) => LocalStore::open_db2_70374(client, options), (70425, _) => LocalStore::open_db2_70425(client, options), (70450, _) => LocalStore::open_db2_70450(client, options),
        (70862, _) => LocalStore::open_db2_70862(client, options), _ => LocalStore::open_db2_schema_bound(client, options),
    };
    let mut s = match opened { Ok(s) => s, Err(e) => return Err(error(o, e)) };
    let b = s.build(); blob(o, b.product.as_bytes()); blob(o, b.version.as_bytes()); p(o, b.build as u64); key(o, Some(b.build_key)); key(o, Some(b.cdn_key)); blob(o, b.tags.as_bytes());
    blob(o, b.config_build_uid.as_deref().unwrap_or("?").as_bytes()); blob(o, b.config_build_name.as_deref().unwrap_or("?").as_bytes()); o.extend_from_slice(&s.content_identity()); stats(o, &s);
    let probes = c.u(5); let ids: Vec<u32> = c.n[12..12 + probes].iter().map(|v| *v as u32).collect();
    for q in c.n[12 + probes..].chunks(4) {
        p(o, q[0]);
        match q[0] {
            0 => { let r = s.read_file_data_id_with_limit(q[1] as u32, q[2]); file(o, r) }
            1 => { let r = s.read_name_with_limit(c.b[3 + q[1] as usize], q[2]); file(o, r) }
            2 => { let r = s.enable_names(root::name::Limits { max_memory_bytes: q[1] as usize, ..Default::default() }); match r { Ok(t) => { all(o, &[t.names, t.resident_bytes, t.peak_bytes, s.names_limits().unwrap().max_memory_bytes].map(|v| v as u64)); stats(o, &s); code!(o, Ok(())) } Err(e) => { let k = error(o, e); code!(o, Err(k)) } } }
            3 => {
                let (id, max) = (q[1] as u32, q[2]);
                let r = match q[3] { 70374 => s.read_file_data_id_available_with_limit(id, max), 70425 => s.read_file_data_id_available_70425_with_limit(id, max), 70450 => s.read_file_data_id_available_70450_with_limit(id, max), 70862 => s.read_file_data_id_available_70862_with_limit(id, max), 1 => s.read_file_data_id_available_schema_bound_with_limit(id, max), _ => { code!(o, Err("none")); continue } };
                match r {
                    Ok(a) => { let w = a.work(); all(o, &[a.file_data_id() as u64, a.declared_bytes(), a.available_bytes(), a.full_ckey_verified() as u64, a.encoded_key_authenticated() as u64, w.strict_candidate_attempts as u64, w.partial_candidate_attempts as u64, w.partial_encoded_bytes_read, a.resident_bytes().unwrap() as u64, a.coverage().len() as u64]); let (d, h) = a.into_zerofilled(); blob(o, &d); p(o, h.len() as u64); code!(o, Ok(())) }
                    Err(e) => { if let local_store::availability::Error::Store(x) = e { error(o, x); } code!(o, Err(e.code())) }
                }
            }
            4 => {
                let l = routes::Limits { max_root_rows_per_input: 64, max_candidates_per_input: q[1] as usize, max_candidates_total: q[2] as usize };
                match s.diagnose_required_routes(l) {
                    Ok(v) => { for d in &v { all(o, &[d.root_rows as u64, d.eligible_root_rows as u64]); small(o, d.selected_root_ordinal); small(o, d.expected_decoded_bytes); p(o, d.route as u64); for x in &d.candidates { p(o, x.encoding_ordinal as u64); small(o, x.index_match_ordinal); small(o, x.encoded_record_bytes); opt(o, x.observed_archive_bytes); p(o, x.span as u64) } } code!(o, Ok(())) }
                    Err(e) => code!(o, Err(e.code())),
                }
            }
            5 => {
                let l = framing::Limits { routes: routes::Limits { max_root_rows_per_input: 64, max_candidates_per_input: q[1] as usize, max_candidates_total: q[2] as usize }, max_record_bytes: q[3], ..Default::default() };
                match s.diagnose_required_framing(l) {
                    Ok(v) => { for d in &v { all(o, &[d.root_rows as u64, d.eligible_root_rows as u64]); small(o, d.selected_root_ordinal); small(o, d.expected_decoded_bytes); p(o, d.route as u64); for x in &d.candidates { p(o, x.encoding_ordinal as u64); small(o, x.index_match_ordinal); small(o, x.encoded_record_bytes); opt(o, x.observed_archive_bytes); p(o, x.span as u64); match &x.inspection { framing::Inspection::NotRead => code!(o, Ok(())), framing::Inspection::Rejected(k) => code!(o, Err(*k)), framing::Inspection::Complete(e) => evidence(o, e) } } } code!(o, Ok(())) }
                    Err(e) => code!(o, Err(e.code())),
                }
            }
            6 => {
                let l = probe::Limits { routes: routes::Limits { max_candidates_per_input: q[1] as usize, ..Default::default() }, max_record_bytes: q[2], max_decoded_bytes: q[3], ..Default::default() };
                match s.probe_file_data_ids(&ids, l) { Ok(r) => { o.extend_from_slice(r.render().unwrap().as_bytes()); p(o, r.candidate_bytes_considered); code!(o, Ok(())) } Err(e) => code!(o, Err(e.code())) }
            }
            8 => change(client, config, q[1]),
            // 7 asks for something the Rust crate keeps private.
            7 => {}
            _ => { let r = s.verify_unchanged(); code!(o, r.map_err(|e| e.code())) }
        }
    }
    Ok(())
}
