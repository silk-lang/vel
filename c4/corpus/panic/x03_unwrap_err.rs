#[derive(Debug)] enum E { Bad { code: i32, why: String } }
fn main() { let r: Result<u8, E> = Err(E::Bad { code: 4, why: "nope".into() }); r.unwrap(); }
