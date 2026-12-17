#[derive(Debug)]
struct T<A>(A, u8);
#[derive(Debug)]
enum E { B(u8, char), C(i64) }
fn main() {
    let c = T;
    let d = c("x", 3);
    let e = E::B;
    let f = e(1, 'z');
    let g = Some;
    let h = g(5u16);
    let k = E::C;
    let arr = [1i64, 2].map(k);
    let o: Option<u8> = None;
    let w = Box::new;
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", d, f, h, arr, o, w(1));
}
