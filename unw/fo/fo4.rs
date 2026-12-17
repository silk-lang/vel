struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn call<F: FnOnce()>(f: F) { f(); println!("after call"); }
fn call_mut<F: FnMut()>(mut f: F) { f(); println!("after call_mut"); }
fn call_once_dyn(f: Box<dyn FnOnce()>) { f(); println!("after dyn"); }
fn main() {
    let q = D("q");
    call(move || { let _b = &q; });
    let q1 = D("q1");
    call(move || { let _b = q1; });
    let q2 = D("q2");
    call_mut(move || { let _b = &q2; });
    let q3 = D("q3");
    call_once_dyn(Box::new(move || { let _b = &q3; }));
    let q4 = D("q4");
    let c = move || { let _b = &q4; };
    c();
    println!("end");
}
