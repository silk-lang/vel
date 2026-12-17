macro_rules! chk { ($e:expr) => { std::panic::catch_unwind(|| assert!($e)).is_err() }; }
macro_rules! d { ($e:expr) => { dbg!($e * 2) }; }
macro_rules! neg { ($e:expr) => { stringify!(-$e) }; }
macro_rules! call { ($f:expr, $a:expr) => { stringify!($f($a)) }; }
macro_rules! idx { ($v:expr, $i:expr) => { stringify!($v[$i]) }; }
fn main() {
    println!("{}", chk!(1 + 1 == 3));
    let r = d!(1 + 2); println!("{}", r);
    println!("{}", neg!(a + b));
    println!("{}", call!(f, x + 1));
    println!("{}", idx!(v, i + 1));
    assert!({ let ok = d!(2 - 1) == 2; ok });
}
