#[derive(Clone, Copy, Debug, PartialEq)] struct P { x: i32 }
#[derive(Clone, Copy, Debug)] struct Q { p: P, ps: [P; 2], o: Option<P>, r: Result<P, u8> }
fn main() { let q = Q { p: P { x: 1 }, ps: [P { x: 2 }; 2], o: None, r: Ok(P { x: 3 }) }; let r = q; println!("{:?} {:?}", q, r.ps); }
