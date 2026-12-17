macro_rules! s1 { ($e:expr) => { stringify!($e) }; }
fn main() { println!("{}|{}|{}|{}|{}", stringify!(1.max(2)), stringify!(5i32.abs()), s1!(1.max(2)), s1!(t.0.1), stringify!(x . y)); }
