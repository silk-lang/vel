struct P { x: i32 } impl P { fn get(&self) -> i32 { self.x } }
fn main() { let p = P { x: 1 }; let _ = p.get; }
