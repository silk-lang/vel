// Temporaries in operands of lazy boolean expressions are dropped at the end of each operand.
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
impl D { fn t(&self) -> bool { println!("eval {}", self.0); true } fn f(&self) -> bool { println!("eval {}", self.0); false } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
impl Z { fn t(&self) -> bool { println!("eval Z"); true } }
fn main() {
    if D("a").t() && D("b").t() { println!("then1"); }
    if D("c").f() || D("d").t() && Z.t() { println!("then2"); }
    if D("e").f() && D("never").t() { println!("then3"); } else { println!("else3"); }
    let r = D("f").t() && (D("g").f() || Z.t());
    println!("r={}", r);
    let s = (D("h").t(), D("i").t() || D("j").t());
    println!("s={:?}", s);
    while D("w").f() && Z.t() {}
    let k = match D("m").t() && D("n").t() { true => 1, false => 0 };
    println!("k={}", k);
    let v = if Z.t() && D("o").t() { D("then-val") } else { D("else-val") };
    println!("v={}", v.0);
    if let Some(x) = Some(D("p")) { if x.t() && Z.t() { println!("inner"); } }
    println!("end");
}
