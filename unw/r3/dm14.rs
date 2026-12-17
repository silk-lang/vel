use std::sync::Arc;
struct S { n: u32 }
fn main() { let mut a = Arc::new(S { n: 1 }); let r = &mut a.n; *r = 2; }
