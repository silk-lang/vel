macro_rules! dbl { ($e:expr) => { $e * 2 }; }
macro_rules! s1 { ($e:expr) => { stringify!($e) }; }
macro_rules! s2 { ($e:expr) => { s1!($e) }; }
macro_rules! mid { ($e:expr) => { stringify!(a + $e * 2) }; }
macro_rules! ty { ($t:ty) => { stringify!($t) }; }
macro_rules! pt { ($p:pat) => { stringify!($p) }; }
macro_rules! both { ($e:expr) => { (stringify!($e), $e) }; }
macro_rules! idt { ($i:ident, $l:literal, $b:block) => { stringify!($i $l $b) }; }
macro_rules! dbg2 { ($($e:expr),*) => { vec![$(format!("{}={:?}", stringify!($e), $e)),*] }; }
fn main() {
    println!("{} {}", dbl!(1 + 2), dbl!(-3));
    println!("{}", s1!(1 + 2 * 3));
    println!("{}", s2!(x.y(z) - 1));
    println!("{}", mid!(1 + 2));
    println!("{}", ty!(Vec<(u8, &'static str)>));
    println!("{}", pt!(Some(1) | None));
    println!("{:?}", both!(if true { 1 } else { 2 }));
    println!("{}", idt!(foo, 1.5, { let q = 2; q }));
    println!("{:?}", dbg2!(1 + 1, "a".len(), [1, 2].len() as u8, -5i32.abs()));
    println!("{}", s1!(|a: i32| a + 1));
    println!("{}", s1!(&mut *v));
    println!("{}", s1!(a..=b));
    println!("{}", s1!(x as u64));
}
