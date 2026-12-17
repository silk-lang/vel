// negative: use after move through destructuring assignment
struct D;
fn main() {
    let x = D;
    let mut y = D;
    let mut z = D;
    (y, z) = (x, D);
    let _w = x;
    let _ = (y, z);
}
