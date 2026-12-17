fn mk(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || v.len() }
fn mk1(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || (*v).len() }
fn mk3(v: &Vec<u8>) -> impl Fn() -> usize + '_ { || v[0] as usize }
fn main() {
    let v = vec![5u8, 6];
    println!("{}", mk1(&v)());
    println!("{}", mk(&v)());
    println!("{}", mk3(&v)());
}
