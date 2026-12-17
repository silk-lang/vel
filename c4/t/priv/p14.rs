mod m { pub enum E { V { x: i32 } } } fn main() { let e = m::E::V { x: 3 }; let m::E::V { x } = e; println!("{x}"); }
