const N: usize = 3;
fn main() {
    let y = 4;
    fn inner(y: i32) -> i32 { let z = y; z * 2 }
    const M: usize = N + 1;
    let a = [7u8; N];
    let b = [1u8; { let k = 2; k + M }];
    let c: [u8; M] = [0; M];
    static S: i32 = 5;
    println!("{} {:?} {:?} {:?} {}", inner(y), a, b, c, S);
}
