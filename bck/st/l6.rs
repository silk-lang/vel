fn main() { let a = 1; let p: (&'static str, i32) = ("x", a); let o: Option<&'static str> = Some("y"); println!("{:?} {:?}", p, o); }
