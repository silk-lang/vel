struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn make(n: u8) -> D { println!("make {}", n); D(n) }
fn res(n: u8) -> Result<D, String> { if n > 50 { Err(String::from("e")) } else { Ok(make(n)) } }
fn tryit() -> Result<u8, String> {
    let mut a = res(1)?;
    a = res(2)?;
    let b = res(60)?;
    Ok(a.0 + b.0)
}
fn main() {
    for d in vec![make(10), make(11)] { let _ = d.0; }
    let mut it = vec![make(20), make(21)].into_iter();
    while let Some(q) = it.next() { let _ = q.0; }
    if let Some(z) = Some(make(30)) { let _ = z.0; }
    println!("{:?}", tryit());
    let mut cell = std::cell::RefCell::new(make(40));
    *cell.borrow_mut() = make(41);
    cell = std::cell::RefCell::new(make(42));
    let mut st = String::new();
    st += "x";
    let mut v = Vec::new();
    v.push(make(50));
    v[0] = make(51);
    println!("{}", st);
    let _ = cell;
}
