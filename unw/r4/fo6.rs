struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn once<F: FnOnce() -> u32>(f: F) -> u32 { let r = f(); println!("after once"); r }
fn once_arg<F: FnOnce(u32) -> u32>(f: F, x: u32) -> u32 { f(x) + 1 }
fn twice<F: FnMut() -> u32>(mut f: F) -> u32 { f() + f() }
fn nested<F: FnOnce() -> u32>(f: F) -> u32 { once(f) }
fn main() {
    let a = D("a");
    println!("{}", once(move || a.0.len() as u32));
    let mut n = 0u32; let b = D("b");
    println!("{}", once(move || { n += 1; n + b.0.len() as u32 }));
    let c = D("c");
    println!("{}", once_arg(move |x| x + c.0.len() as u32, 5));
    let d = D("d"); let mut k = 0u32;
    println!("{}", twice(move || { k += 1; k + d.0.len() as u32 }));
    let e = D("e");
    println!("{}", nested(move || e.0.len() as u32));
    let g = D("g");
    println!("{:?}", Some(3u32).map(move |x| x + g.0.len() as u32));
    let h = D("h");
    let r = &h;
    println!("{}", once(|| r.0.len() as u32));
    let i = D("i");
    println!("{}", once(move || { let j = i; j.0.len() as u32 }));
    println!("end");
}
