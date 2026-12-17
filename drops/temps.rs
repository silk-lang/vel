// Temporaries in expression statements, match scrutinees, method chains, with ZSTs mixed in.
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
impl D { fn me(&self) -> &Self { self } fn val(&self) -> usize { self.0.len() } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
impl Z { fn get(&self) -> u8 { 7 } fn chain(self) -> Z { println!("chain"); self } }
fn mkd(s: &'static str) -> D { D(s) }
fn pair(_a: &D, _b: &Z) -> u8 { 1 }
fn main() {
    mkd("stmt");
    println!("1");
    Z;
    println!("2");
    Z.get();
    println!("3");
    let n = Z.get() + mkd("x").me().val() as u8;
    println!("4 {}", n);
    let k = pair(&mkd("a"), &Z) + pair(&D("b"), &Z.chain());
    println!("5 {}", k);
    match (Z, mkd("m")) { (_, ref d) => println!("6 {}", d.0) }
    println!("7");
    let r = { let _inner = Z; mkd("blockval") };
    println!("8 {}", r.0);
    if Z.get() == 7 && mkd("cond").val() == 4 { println!("9"); }
    println!("10");
    let v = vec![mkd("v0"), mkd("v1")];
    for d in v { println!("it {}", d.0); }
    println!("11");
    let zs: Vec<Z> = (0..2).map(|_| Z).collect();
    for z in zs.into_iter().rev() { let _ = z.get(); }
    println!("12");
    let s = format!("{}", Z.get());
    println!("13 {}", s);
}
