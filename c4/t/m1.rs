struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
impl D { fn v(&self) -> u8 { self.0.len() as u8 } fn r(&self) -> &D { self } }
fn mk(s: &'static str) -> D { println!("mk {}", s); D(s) }
fn f() -> u8 { match mk("tail").v() { 4 => { println!("arm"); 1 } _ => 0 } }
fn main() {
    match mk("a").v() { 1 => println!("one"), _ => println!("other") }
    println!("after1");
    let x = match mk("bb").v() { 2 => { let _i = D("inner"); 10 } _ => 0 }; println!("after2 {x}");
    let y = match (mk("c1"), mk("c2")) { (a, _) => a.0.len() }; println!("after3 {y}");
    let z = match mk("dd").r().v() { n => n + 1 }; println!("after4 {z}");
    println!("{}", f());
    let c = std::cell::RefCell::new(1);
    let w = match *c.borrow() { 1 => c.try_borrow_mut().is_err(), _ => false }; println!("{w}");
    let t = match &mk("e") { D(s) => s.len() }; println!("after5 {t}");
    let u = { match mk("blk").v() { _ => 7 } }; println!("after6 {u}");
    if let 3 = mk("ifl").v() { println!("ifl arm"); } println!("after7");
    let mut it = vec![mk("w1")].into_iter();
    while let Some(d) = it.next() { println!("loop {}", d.0); }
    println!("end");
}
