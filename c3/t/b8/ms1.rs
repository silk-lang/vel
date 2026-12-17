struct W { v: u32 } impl W { const fn set(&mut self) { self.v = 9; } const fn get(&self) -> u32 { self.v } }
const fn f() -> u32 { let mut w = W { v: 1u32 }; w.set(); let r = &mut w; r.set(); W { v: 2 }.set(); w.get() + W { v: 3 }.get() }
const C: u32 = f(); fn main() { println!("{}", C); }
