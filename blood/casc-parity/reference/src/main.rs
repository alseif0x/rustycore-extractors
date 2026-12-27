// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs the synthetic cases through the Rust crate. main.blood writes the same layout.
use forever_casc::{Locale, archive_record, blte::{self, available, framing}, build_config, encoding, keys::Keyring, local_index, root::{self, name}};
/// The result runs before the output is borrowed for its code.
macro_rules! code { ($o:expr, $r:expr) => {{ let r = $r; put_code($o, r) }} }
pub(crate) use code;
type Out = Vec<u8>;
fn p(o: &mut Out, v: u64) { o.extend_from_slice(&v.to_le_bytes()) }
fn all(o: &mut Out, v: &[u64]) { for x in v { p(o, *x) } }
fn blob(o: &mut Out, b: &[u8]) { p(o, b.len() as u64); o.extend_from_slice(b) }
fn opt(o: &mut Out, v: Option<u64>) { p(o, v.is_some() as u64); p(o, v.unwrap_or(0)) }
fn key(o: &mut Out, v: Option<[u8; 16]>) { p(o, v.is_some() as u64); o.extend_from_slice(&v.unwrap_or([0; 16])) }
fn word(d: &[u8], at: usize) -> usize { u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) as usize }
fn put_code(o: &mut Out, r: Result<(), &'static str>) { o.extend_from_slice(r.err().unwrap_or("ok").as_bytes()); o.push(b'\n') }
mod clients;
mod collisions;
mod packages;
mod worlds;
struct Case<'a> { op: usize, n: Vec<u64>, b: Vec<&'a [u8]> }
impl Case<'_> {
    fn u(&self, i: usize) -> usize { self.n[i] as usize }
    fn k(&self, i: usize) -> [u8; 16] { self.b[i].try_into().unwrap() }
}
fn bytes(o: &mut Out, r: Result<Vec<u8>, &'static str>) { code!(o, r.map(|v| blob(o, &v))) }
fn evidence(o: &mut Out, r: Result<framing::Evidence, blte::Error>) {
    code!(o, r.map(|e| { all(o, &[(e.form == framing::Form::FramedMd5) as u64, e.encoded_bytes, e.expected_content_size]); opt(o, e.declared_content_size); all(o, &[e.frames, e.uncompressed_frames, e.zlib_frames, e.encrypted_frames, e.verified_frame_md5_count].map(u64::from)) }).map_err(|e| e.code()))
}
fn container(o: &mut Out, c: &Case) {
    let l = blte::Limits { max_encoded_bytes: c.n[1], max_decoded_bytes: c.n[2], max_frames: c.n[3] as u32 };
    let ck = (c.n[4] != 0).then(|| c.k(2));
    bytes(o, blte::decode(c.b[0], c.n[0], ck, l).map_err(|e| e.code()));
    match Keyring::parse(c.b[3]) {
        Ok(k) => { p(o, k.len() as u64); bytes(o, blte::decode_with_keys(c.b[0], c.n[0], ck, l, &k).map_err(|e| e.code())) }
        Err(e) => code!(o, Err(e.code())),
    }
    evidence(o, framing::inspect(c.b[0], c.n[0], l));
    evidence(o, framing::inspect_encrypted_unavailable(c.b[0], c.n[0], c.k(1), l));
    evidence(o, framing::inspect_encrypted_unavailable_with_scratch(c.b[0], c.n[0], c.k(1), l, &mut vec![0; c.u(5)]));
    let a = match available::decode(c.b[0], c.n[0], c.k(1), c.k(2), l) { Ok(a) => a, Err(e) => return code!(o, Err(e.code())) };
    all(o, &[a.declared_bytes(), a.available_bytes(), a.full_ckey_verified() as u64]);
    for r in a.coverage() { all(o, &[r.offset, r.bytes, (r.state == available::RangeState::Available) as u64]) }
    for s in a.partial_sections() { o.extend_from_slice(s.lookup_hex.as_bytes()); all(o, &[s.frame_ordinal as u64, s.decoded_size]) }
    for r in c.n[6..].chunks(2) {
        match a.range(r[0], r[1] as usize) { Ok(b) => blob(o, b), Err(e) => p(o, match e { available::RangeError::Empty => 1 << 60, available::RangeError::Bounds => 2 << 60, available::RangeError::Unavailable => 3 << 60 }) }
    }
    let all_bytes = a.into_zerofilled().0; bytes(o, Ok(all_bytes));
}
fn run(o: &mut Out, c: &Case, base: &std::path::Path) -> Result<(), &'static str> {
    match c.op {
        0 => { container(o, c); Ok(()) }
        1 => {
            let l = local_index::Limits { max_bytes: c.n[2], max_entries: c.u(3), max_pages: c.u(4) };
            let i = local_index::parse(c.b[0], c.n[1] as u8, if c.n[0] == 0 { local_index::Layout::Contiguous } else { local_index::Layout::Paged }, l).map_err(|e| e.code())?;
            all(o, &[i.header.bucket as u64, i.header.file_offset_bits as u64, i.header.segment_size, match i.checksums { local_index::Checksums::Blizzard => 0, local_index::Checksums::BlizzGet => 1, local_index::Checksums::Paged => 2 }]);
            for e in &i.entries {
                o.extend_from_slice(&e.key_prefix); all(o, &[e.storage_offset, e.archive_index, e.archive_offset, e.encoded_size as u64]);
                let r = archive_record::plan(e, c.n[5], c.n[6]);
                code!(o, r.map(|s| all(o, &[s.archive_index(), s.offset(), s.encoded_size(), s.end()])).map_err(|e| e.code()));
            }
            Ok(())
        }
        2 => {
            let mut v = vec![];
            for n in &c.b { let r = local_index::parse_filename(std::str::from_utf8(n).unwrap()); code!(o, r.map(|f| { all(o, &[f.bucket as u64, f.generation as u64]); v.push(f) }).map_err(|e| e.code())) }
            for f in local_index::select_latest(&v, c.u(0)).map_err(|e| e.code())? { opt(o, f.map(|f| (f.bucket as u64) << 32 | f.generation as u64)) }
            Ok(())
        }
        3 => {
            let l = build_config::Limits { max_bytes: c.n[0], max_lines: c.u(1), max_keys: c.u(2) };
            let b = build_config::parse(c.b[0], c.k(1), l).map_err(|e| e.code())?;
            for r in [b.root, b.encoding] { key(o, Some(r.content_key)); key(o, r.encoded_key); opt(o, r.content_size.map(u64::from)); opt(o, r.encoded_size.map(u64::from)) }
            for t in [b.build_uid, b.build_name] { blob(o, t.unwrap_or("?none").as_bytes()) }
            p(o, b.ignored_keys as u64);
            for a in &b.auxiliary {
                use build_config::AuxiliaryKind::*;
                p(o, match a.kind { Download => 0, Install => 1, Patch => 2, Size => 3, VfsRoot => 4, Vfs(n) => 5 + n as u64 });
                key(o, a.content_key); key(o, a.encoded_key); opt(o, a.content_size.map(u64::from)); opt(o, a.encoded_size.map(u64::from));
            }
            Ok(())
        }
        4 => {
            let l = encoding::Limits { max_bytes: c.n[0], max_pages: c.u(1), max_page_bytes: c.u(2), max_espec_bytes: c.u(3), max_tail_bytes: c.u(4), max_entries: c.u(5), max_encoded_keys: c.u(6) };
            let r = encoding::parse_ckey_routes(c.b[0], c.k(1), l).map_err(|e| e.code())?;
            let h = r.header; all(o, &[h.ckey_page_bytes as u64, h.ekey_page_bytes as u64, h.ckey_page_count as u64, h.ekey_page_count as u64, h.espec_bytes as u64]);
            for e in &r.entries { key(o, Some(e.content_key)); opt(o, e.content_size.map(u64::from)); blob(o, e.encoded_keys.as_flattened()) }
            blob(o, r.espec); blob(o, r.tail); Ok(())
        }
        5 => {
            use root::Layout::*;
            let layout = [Headerless18125, Header30080, Header50893V1, Header50893V2][c.u(0)];
            let l = root::Limits { max_bytes: c.n[1], max_header_bytes: c.u(2), max_blocks: c.u(3), max_entries: c.u(4) };
            let r = root::parse_root(c.b[0], c.k(1), layout, l).map_err(|e| e.code())?;
            opt(o, r.header.total_files.map(u64::from)); opt(o, r.header.files_with_name_hash.map(u64::from)); blob(o, r.header.extension);
            for b in r.blocks() { all(o, &[b.locale_flags as u64, b.content_flags.effective() as u64, b.entries.start as u64, b.entries.end as u64]) }
            for e in r.entries() { p(o, e.file_data_id as u64); key(o, Some(e.content_key)); opt(o, e.file_name_hash); p(o, e.block_index as u64) }
            let locale = if c.n[5] == 0 { Locale::EnUs } else { Locale::EsEs };
            for id in 0..12 { for e in r.candidates(id, locale) { o.extend_from_slice(&e.content_key) } p(o, id as u64) }
            let l = name::Limits { max_blocks: c.u(6), max_entries: c.u(7), max_nodes: c.u(8), max_names: c.u(9), max_memory_bytes: c.u(10), max_name_bytes: c.u(11) };
            let n = name::NameIndex::build(r.blocks(), r.entries(), locale, |k| k[0] % 5 != 0, l).map_err(|e| e.code())?;
            let s = n.stats(); all(o, &[s.observed_entries, s.eligible_entries, s.central_entries, s.nodes, s.names, s.resident_bytes, s.peak_bytes].map(|v| v as u64));
            for t in &c.b[2..] {
                let r = n.resolve(t);
                code!(o, r.map(|r| match r { None => p(o, 0), Some(r) => { all(o, &[1, r.first_entry_ordinal as u64, r.file_data_id as u64]); key(o, Some(r.content_key)) } }).map_err(|e| e.code()));
            }
            Ok(())
        }
        6 => {
            let e = local_index::Entry { key_prefix: c.b[1][..9].try_into().unwrap(), storage_offset: 0, archive_index: c.n[0], archive_offset: c.n[1], encoded_size: c.n[2] as u32 };
            let s = archive_record::plan(&e, c.n[3], c.n[4]).map_err(|e| e.code())?;
            let l = blte::Limits { max_encoded_bytes: c.n[6], max_decoded_bytes: c.n[7], max_frames: c.n[8] as u32 };
            bytes(o, archive_record::decode_span(c.b[0], &s, c.k(2), c.k(3), c.n[5], l).map_err(|e| e.code()));
            let k = Keyring::parse(c.b[4]).map_err(|e| e.code())?;
            bytes(o, archive_record::decode_span_with_keys(c.b[0], &s, c.k(2), c.k(3), c.n[5], l, &k).map_err(|e| e.code()));
            Ok(())
        }
        8 => clients::run(o, c, base),
        9 => packages::run(o, c, base),
        10 => worlds::run(o, c, base),
        11 => collisions::run(o, c, base),
        _ => { for t in &c.b { let r = name::hash_name(t, c.u(0)); code!(o, r.map(|h| p(o, h)).map_err(|e| e.code())) } Ok(()) }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    // CASES OUTPUT [CLIENTS]
    let base = std::path::Path::new(a.get(3).map_or("", |v| v));
    let d = std::fs::read(&a[1]).unwrap();
    let mut o = vec![]; let mut at = 0;
    while at < d.len() {
        let end = at + word(&d, at);
        let mut c = Case { op: word(&d, at + 4), n: vec![], b: vec![] };
        let k = word(&d, at + 8); at += 12;
        for _ in 0..k { c.n.push(u64::from_le_bytes(d[at..at + 8].try_into().unwrap())); at += 8 }
        while at < end { let n = word(&d, at); c.b.push(&d[at + 4..at + 4 + n]); at += 4 + n }
        // Output before a failure stays, so every stage is compared.
        let r = run(&mut o, &c, base); code!(&mut o, r);
        o.extend_from_slice(format!("#{at}\n").as_bytes());
    }
    std::fs::write(&a[2], o).unwrap();
}
