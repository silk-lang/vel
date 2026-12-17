struct W { v: u32 } impl W { const fn set(&mut self) { self.v = 9; } }
const fn f() -> u32 { let w = W { v: 1u32 }; w.set(); w.v }
const C: u32 = f(); fn main() { println!("{}", C); }
