fn keep(_b: &Box<dyn Fn()>) {}
fn main() { let mut z = 4u8; let b: Box<dyn Fn()> = Box::new(|| ()); keep(&b); let r = &mut z; *r = 5; drop(b); println!("{}", z); }
