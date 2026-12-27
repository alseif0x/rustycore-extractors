// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust side of the comparison: `pack` writes the cases, `run` answers them.
use std::path::Path;

mod packages;
mod plans;
#[path = "../../../navigation-parity/reference/src/shapes.rs"]
mod shapes;

pub struct Words { pub v: Vec<u32>, pub at: usize }
impl Words {
    pub fn u(&mut self) -> u32 { self.at += 1; self.v[self.at - 1] }
    pub fn n(&mut self) -> usize { self.u() as usize }
    pub fn blob(&mut self) -> Vec<u8> { let n = self.n(); let v = (0..n.div_ceil(4)).flat_map(|_| self.u().to_le_bytes()).collect::<Vec<_>>(); v[..n].to_vec() }
    pub fn text(&mut self) -> String { String::from_utf8(self.blob()).unwrap() }
}
#[derive(Default)]
pub struct Out(pub Vec<u8>);
impl Out {
    pub fn u(&mut self, v: u32) { self.0.extend(v.to_le_bytes()) }
    pub fn n(&mut self, v: usize) { self.u(v as u32) }
    pub fn s(&mut self, v: &str) { self.n(v.len()); self.0.extend(v.as_bytes()) }
}
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Self { Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1) }
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 16 }
    pub fn below(&mut self, n: u64) -> u64 { self.next() % n }
    pub fn chance(&mut self, percent: u64) -> bool { self.below(100) < percent }
    pub fn pick<T: Copy>(&mut self, v: &[T]) -> T { v[self.below(v.len() as u64) as usize] }
}
pub fn all(b: &mut Vec<u8>, v: &[u32]) { for x in v { b.extend(x.to_le_bytes()) } }
pub fn blob(s: &mut Vec<u8>, b: &[u8]) { all(s, &[b.len() as u32]); s.extend(b); s.resize(s.len().next_multiple_of(4), 0) }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let kind = a[2].as_str();
    if a[1] == "pool" { return packages::pool(kind.parse().unwrap(), Path::new(&a[3])) }
    if a[1] == "make" { return packages::make(Path::new(kind), Path::new(&a[3])) }
    if a[1] == "pack" {
        let (mut r, count, dir) = (Dice::new(a[3].parse().unwrap()), a[4].parse::<usize>().unwrap(), Path::new(&a[5])); let mut cases = vec![];
        for case in 0..count { let s = match kind { "plans" => plans::pack(&mut r, case, dir), _ => panic!() }; all(&mut cases, &[s.len() as u32 / 4]); cases.extend(s) }
        return std::fs::write(&a[6], cases).unwrap();
    }
    let b = std::fs::read(&a[3]).unwrap(); let v: Vec<u32> = b.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    let (mut at, mut out) = (0, vec![]);
    while at < v.len() {
        let n = v[at] as usize; let mut w = Words { v: v[at + 1..at + 1 + n].to_vec(), at: 0 }; let mut o = Out::default(); at += 1 + n;
        let r: Result<(), String> = match kind { "plans" => plans::run(&mut w, &mut o), _ => panic!() };
        if let Err(e) = r { o.s(&e) } else { assert_eq!(w.at, n) }
        all(&mut out, &[o.0.len() as u32]); out.extend(o.0);
    }
    std::fs::write(&a[4], out).unwrap();
}
