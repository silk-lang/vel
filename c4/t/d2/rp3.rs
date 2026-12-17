struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk<const N: usize>() -> [Option<D>; N] { [const { None }; N] }
fn main() {
    let a: [Vec<i32>; 3] = [const { Vec::new() }; 3];
    let mut b = a; b[1].push(5); println!("{:?}", b);
    let c = [const { String::new() }; 2]; println!("{:?}", c);
    let mut m = mk::<2>(); m[0] = Some(D(1)); m[1] = Some(D(2)); println!("set");
    let d = [const { D(7) }; 2]; println!("{}", d.len());
    let e = [(const { D(8) }); 1]; println!("{}", e.len());
}
