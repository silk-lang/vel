struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
fn main() {
    let mut z = Z;
    unsafe { std::ptr::drop_in_place(&mut z as *mut Z); }
    std::mem::forget(z);
    println!("after dip");
    let b = Box::new(Z);
    drop(b);
    println!("after box");
    let b2: Box<[Z]> = vec![Z, Z].into_boxed_slice();
    drop(b2);
    println!("end");
}
