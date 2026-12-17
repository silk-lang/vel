trait T { const N: u64 = 10; const M: u64 = 2 + 3 * 4; }
struct X;
impl T for X { const M: u64 = 1; }
fn sum<U: T>(v: &[u64]) -> u64 { v.iter().map(|x| x * U::N + U::M).sum() }
fn main() { println!("{}", sum::<X>(&[1, 2, 3])); match 10u64 { X::N => println!("ten"), _ => println!("other") } }
