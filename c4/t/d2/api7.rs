fn main() {
    let e: [u8; 0] = [];
    let it: std::slice::Split<'_, u8, _> = e.split(|x: &u8| *x == 0);
    println!("{}", it.count());
    let f: [u8; 0] = [];
    let g = f.split(|x: &u8| *x == 0).count(); println!("{}", g);
    let h: [u16; 0] = []; println!("{}", h.split(|x: &u16| *x == 0).count());
    let k: [u8; 2] = [0, 0]; println!("{}", k.split(|x: &u8| *x == 0).count());
}
