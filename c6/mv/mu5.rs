fn main() { let mut x = 1; let r = &mut x; if x > 0 { *r = 2; } let mut y = 5; let z = &mut y; match y { 0 => {}, _ => {} } *z = 1; }
