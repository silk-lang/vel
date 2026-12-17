#[derive(Debug)] struct Pt { x: u16, y: [u8; 3] }
const P: Pt = Pt { x: 7, y: [1, 2, 3] };
const Q: [Pt; 2] = [Pt { x: 1, y: [0; 3] }, Pt { x: 2, y: [9; 3] }];
#[inline(never)] fn f() -> &'static [Pt; 2] { &Q }
#[inline(never)] fn g() -> &'static [Pt; 3] { &[P; 3] }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); let q = g(); println!("{}", clobber(3)); println!("{:?} {:?}", r, q); }
