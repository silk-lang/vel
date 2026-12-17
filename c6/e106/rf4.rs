struct B(u8);
fn helper(x: &u8, _y: &u8) -> &'static u8 { &5 }
fn sel<'a>(x: &'a u8, y: &'a u8) -> &'a u8 { if *x > *y { x } else { y } }
impl B {
    fn a(&self, k: &u8) -> &u8 { helper(&self.0, k) }
    fn b<'s>(&'s self, k: &'s u8) -> &'s u8 { sel(&self.0, k) }
    fn c(&self, k: &mut Vec<u8>) -> &u8 { k.push(1); &self.0 }
    fn d(self: &Box<Self>, k: &[u8]) -> &u8 { let _ = k.len(); &self.0 }
    fn e(&self, k: &u8) -> (&u8, u8) { (&self.0, *k) }
    fn f(&self, k: &&u8) -> &u8 { let _ = **k; &self.0 }
}
fn main() { let b = B(1); let v = 2; println!("{} {} {} {} {:?} {}", b.a(&v), b.b(&v), b.c(&mut vec![]), Box::new(B(3)).d(&[1]), b.e(&v), b.f(&&v)); }
