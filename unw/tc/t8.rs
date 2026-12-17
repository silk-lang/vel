fn a1(x: u32) -> u32 { x * 2 }
const C: Option<String> = None;
fn main() {
    let u: &[fn(u32) -> u32; 3] = &[a1; 3];
    let v: [Option<String>; 2] = [C; 2];
    let w = [a1; 2];
    let z: [u8; 0] = [];
    let q: &[Option<Box<dyn Fn() -> u8>>] = &[None, None];
    println!("{} {:?} {} {:?} {}", u[2](3), v, w[1](1), z, q.len());
}
