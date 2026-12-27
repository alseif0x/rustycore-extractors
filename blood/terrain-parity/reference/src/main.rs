// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust side of the comparison: same cases, same output layout.
use forever_terrain::{conversion::*, liquid::*};
struct L;
impl LiquidLookup for L {
    fn liquid_type(&self, id: u32) -> Option<LiquidType> { (id % 11 != 10).then(|| LiquidType { sound_bank: (id % 6) as u8, material_id: (id.wrapping_mul(7) & 255) as u8 }) }
    fn material(&self, id: u32) -> Option<LiquidMaterial> { (id % 13 != 12).then(|| LiquidMaterial { flags: if id % 5 == 0 { 2 } else { 0 }, vertex_format: (id % 9) as i8 - 1 }) }
}
fn wdt(b: &[u8], l: Limits, out: &mut Vec<u8>) {
    let limits = forever_terrain::Limits { max_file_bytes: l.max_input_bytes, max_chunks: l.max_chunks };
    match forever_terrain::Wdt::parse(b, limits) {
        Ok(w) => {
            if let Some(h) = w.mphd() { for v in [h.flags, h.lgt_file_data_id, h.occ_file_data_id, h.fogs_file_data_id, h.mpv_file_data_id, h.tex_file_data_id, h.wdl_file_data_id, h.pd4_file_data_id] { out.extend_from_slice(&v.to_le_bytes()) } }
            for t in w.tiles() {
                out.push(t.x); out.push(t.y); out.push(t.present() as u8);
                out.extend_from_slice(&t.flags.to_le_bytes()); out.extend_from_slice(&t.data1.to_le_bytes());
                if let Some(i) = t.file_ids { for v in [i.root_adt, i.obj0_adt, i.obj1_adt, i.tex0_adt, i.lod_adt, i.map_texture, i.map_texture_n, i.minimap_texture] { out.extend_from_slice(&v.to_le_bytes()) } }
            }
            match w.modern_root_adts() {
                Ok(r) => for t in r { out.push(t.x); out.push(t.y); out.extend_from_slice(&t.file_data_id.to_le_bytes()) },
                Err(e) => { out.extend_from_slice(e.code().as_bytes()); out.push(b'\n') }
            }
        }
        Err(e) => { out.extend_from_slice(e.code().as_bytes()); out.push(b'\n') }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let w = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let (mut o, mut out) = (0usize, Vec::<u8>::new());
    while o < d.len() {
        let (n, gate) = (w(o) as usize, w(o + 4));
        let c = Context { map_id: w(o + 8), tile_y: d[o + 12], tile_x: d[o + 13], pack: d[o + 14] != 0, build: w(o + 16) };
        let l = Limits { max_input_bytes: w(o + 20) as usize, max_chunks: w(o + 24) as usize, max_output_bytes: w(o + 28) as usize };
        let b = &d[o + 32..o + 32 + n];
        if gate == 9 {
            wdt(b, l, &mut out);
            o += 32 + n;
            continue;
        }
        let r = match gate { 0 => convert_adt(b, &L, c, l), 1 => convert_adt_70374(b, &L, c, l), 2 => convert_adt_70450(b, &L, c, l), _ => convert_adt_schema_bound(b, &L, c, l) };
        match r {
            Ok(t) => { let s = t.stats();
                out.extend_from_slice(&(t.bytes().len() as u32).to_le_bytes()); out.extend_from_slice(t.bytes());
                for v in [s.visited_cells, s.unique_cells, s.missing_mcvt] { out.extend_from_slice(&(v as u32).to_le_bytes()); }
                for v in s.coverage { out.push(v as u8) }
                for v in [s.has_flight_bounds, s.has_liquid, s.has_holes, s.ignore_deep_water] { out.push(v as u8) } }
            Err(e) => { out.extend_from_slice(e.code().as_bytes()); out.push(b'\n') }
        }
        o += 32 + n;
    }
    std::fs::write(&a[2], out).unwrap();
}
