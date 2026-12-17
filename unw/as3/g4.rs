struct P { w: Option<String> }
fn m(p: P) -> usize { match p.w { Some(s) if s.len() > 2 => s.len(), Some(_) => 1, None => 0 } }
fn m2(p: (u8, Option<String>)) -> usize { match p.1 { Some(s) if s.len() > 2 => s.len(), Some(_) => 1, None => 0 } }
fn main() { m(P { w: None }); m2((1, None)); }
