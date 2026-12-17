fn apply(f: &dyn Fn(i32) -> i32, x: i32) -> i32 { f(x) }
fn main() { let k = 3; let mut acc = 0; acc += apply(&|x| x + k, 1); acc += apply(&move |x| x * k, 2); println!("{}", acc); }
