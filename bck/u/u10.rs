use std::mem::ManuallyDrop;
union U { a: ManuallyDrop<String>, b: u32 }
fn main() { let mut u = U { b: 7 }; u.a = ManuallyDrop::new(String::new()); let _ = &mut u; }
