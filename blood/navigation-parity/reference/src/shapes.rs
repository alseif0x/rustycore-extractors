// SPDX-License-Identifier: GPL-3.0-or-later
//! Synthetic models, terrain and map lists. The comparison of whole packages uses them too.
use forever_terrain::{height::{self, HeightSection}, liquid_section::{self, LiquidSection}, maps::{self, AreaSection, MapSections}};
use forever_vmap::{Limits as RawLimits, RAW_MAGIC, RawM2, vmo, wmo::raw::RawWmo};

pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Self { Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1) }
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16 }
    pub fn below(&mut self, n: u64) -> u64 { self.next() % n }
    pub fn chance(&mut self, percent: u64) -> bool { self.below(100) < percent }
    pub fn real(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * (self.below(1 << 20) as f32 / 1048576.) }
    pub fn pick<T: Copy>(&mut self, v: &[T]) -> T { v[self.below(v.len() as u64) as usize] }
}
pub fn all(b: &mut Vec<u8>, v: &[u32]) { for x in v { b.extend(x.to_le_bytes()) } }
/// A model that things can stand on or in.
pub fn shape(r: &mut Dice) -> Vec<u8> {
    let z = r.pick(&[9., 9., 30.]);
    let (mut v, mut t) = (vec![], vec![]);
    if r.chance(70) { // A box that one can stand on.
        for h in [-2., r.real(0., 6.)] { for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] { v.push([a * z, b * z, h]) } }
        for f in [[4, 5, 6], [4, 6, 7], [0, 2, 1], [0, 3, 2], [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5], [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7]] { t.push(f.map(|i: u32| i)) }
    } else { for _ in 0..3 + r.below(9) { v.push([r.real(-z, z), r.real(-z, z), r.real(-4., 9.)]) } for _ in 0..1 + r.below(12) { t.push(std::array::from_fn(|_| r.below(v.len() as u64) as u32)) } }
    let mut b = RAW_MAGIC.to_vec(); let room = r.chance(50); let (n, m) = (v.len() as u32, t.len() as u32);
    if room { all(&mut b, &[m, 1, 77, 0, 0, 5]) } else { all(&mut b, &[n, 1, 0, 1, 0, 0]) }
    all(&mut b, &[-z, -z, -9., z, z, 9.].map(f32::to_bits)); all(&mut b, &[if room { 1 } else { 0 }]);
    b.extend(b"GRP "); all(&mut b, &[8, 1, m * 3]); b.extend(b"INDX"); all(&mut b, &[4 + m * 6, m * 3]);
    for f in &t { all(&mut b, f) }
    b.extend(b"VERT"); all(&mut b, &[4 + n * 12, n]); for p in &v { all(&mut b, &p.map(f32::to_bits)) }
    if !room { return vmo::convert_m2(&RawM2::parse(&b, RawLimits::default()).unwrap(), Default::default()).unwrap().into_bytes() }
    let (x, y) = (1 + r.below(4) as u32, 1 + r.below(4) as u32); let k = (x + 1) * (y + 1);
    b.extend(b"LIQU"); all(&mut b, &[34 + k * 4 + x * y, r.pick(&[1, 2, 3, 4, 20, 99]), x + 1, y + 1, x, y]); all(&mut b, &[-z, -z, 0.].map(f32::to_bits)); b.extend([3, 0]);
    let h = r.real(-1., 8.); for _ in 0..k { all(&mut b, &[(h + if z == 30. { r.real(0., 1.) } else { 0. }).to_bits()]) } for _ in 0..x * y { b.push(r.pick(&[0, 0, 1, 15])) }
    vmo::convert_wmo(&RawWmo::parse(&b, Default::default()).unwrap(), Default::default()).unwrap().into_bytes()
}
/// One terrain file. Most have large holes, which keeps the comparison quick.
pub fn ground(r: &mut Dice, build: u32, full: bool) -> Vec<u8> {
    let (a, b, high, base) = (r.real(0.002, 0.08), r.real(0.002, 0.08), r.pick(&[0.5f32, 4., 20., 60.]), r.real(-20., 20.)); let steps = r.chance(20);
    let y = |x: f32, z: f32| { let v = base + high * (x * a).sin() * (z * b).cos(); if steps { (v / 3.).floor() * 3. } else { v } };
    let flat = r.chance(8);
    let v9 = (0..height::V9_COUNT).map(|i| if flat { base } else { y((i % 129) as f32 * 4.1667, (i / 129) as f32 * 4.1667) }.to_bits()).collect::<Vec<_>>();
    let v8 = (0..height::V8_COUNT).map(|i| if flat { base } else { y((i % 128) as f32 * 4.1667 + 2., (i / 128) as f32 * 4.1667 + 2.) }.to_bits()).collect::<Vec<_>>();
    let h = HeightSection::from_bits(&v9, &v8, height::Options { pack_integers: r.chance(50), ..Default::default() }, None, 1 << 20).unwrap();
    let liquid = if r.chance(50) {
        let kind = r.pick(&[1u8, 2, 4, 8, 3]); let mixed = r.chance(60); let level = base + r.real(-high, high);
        let entries = (0..256).map(|_| if mixed { r.below(4) as u16 } else { 3 }).collect::<Vec<_>>();
        let flags = (0..256).map(|_| if mixed && r.chance(50) { r.pick(&[0, kind, kind | 16]) } else { kind }).collect::<Vec<_>>();
        let (lo, hi) = (r.below(60), 70 + r.below(59)); let show = (0..16384u64).map(|i| u8::from(!mixed || (lo..hi).contains(&(i % 128)) && (lo..hi).contains(&(i / 128)))).collect::<Vec<_>>();
        let wave = r.chance(50); let bits = (0..16641).map(|i| (level + if wave { (i % 129) as f32 * 0.02 } else { 0. }).to_bits()).collect::<Vec<_>>();
        LiquidSection::from_arrays(&show, &entries, &flags, &bits, liquid_section::Options::default(), 1 << 20).unwrap()
    } else { None };
    let mut holes = [0u8; 2048]; let gone = if full { r.pick(&[0, 10]) } else { 93 }; let whole = r.chance(50);
    if gone != 0 { for c in holes.chunks_exact_mut(8) { if whole { if r.chance(gone) { c.fill(255) } } else { for x in c { for k in 0..8 { if r.chance(gone) { *x |= 1 << k } } } } } }
    let area = AreaSection::from_ids(&[5; 256]); let s = MapSections { area: &area, height: &h, liquid: liquid.as_ref(), holes: if gone == 0 { None } else { Some(&holes) } };
    match build { 70374 => maps::assemble_70374(build, s, 1 << 20), 70450 => maps::assemble_70450(build, s, 1 << 20), 70170 | 70205 => maps::assemble(build, s, 1 << 20), _ => maps::assemble_schema_bound(build, s, 1 << 20) }.unwrap()
}
