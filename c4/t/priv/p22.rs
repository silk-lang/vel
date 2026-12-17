fn main() { struct L { v: i32 } impl L { fn get(&self) -> i32 { self.v } } let l = L { v: 9 }; println!("{} {}", l.v, l.get()); }
