struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn make(n: u8) -> D { println!("make {}", n); D(n) }
fn opt(n: u8) -> Option<D> { Some(make(n)) }
fn main() {
    let mut i = 0u8;
    'o: while i < 4 {
        let x = make(i);
        i += 1;
        for j in 0..2u8 {
            let y = make(100 + j);
            if j == 1 && i == 2 { continue 'o; }
            if i == 3 { break 'o; }
            let _ = y.0;
        }
        let _ = x.0;
    }
    let z;
    if i > 1 { z = make(7); } else { z = make(8); }
    let Some(w) = opt(9) else { return; };
    while let Some(q) = (if i < 6 { i += 1; opt(i) } else { None }) { let _ = q.0; }
    let mut k = make(20);
    for n in 0..2u8 { k = make(21 + n); }
    let c = move || { let _ = &k; make(30) };
    let r = c();
    let mut m = make(40);
    m = { let t = make(41); drop(t); make(42) };
    m = if i > 0 { make(43) } else { make(44) };
    m = match i { 0 => make(45), _ => make(46) };
    m = loop { break make(47); };
    println!("{} {} {} {}", z.0, w.0, r.0, m.0);
}
