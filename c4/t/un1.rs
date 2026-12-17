use std::panic::catch_unwind as cu;
fn main() {
    std::panic::set_hook(Box::new(|i| { let p = i.payload(); let s = p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())); println!("{:?}", s); }));
    let x = 5;
    let _ = cu(|| unreachable!());
    let _ = cu(|| unreachable!("lit"));
    let _ = cu(|| unreachable!("x={}", x));
    let _ = cu(|| unreachable!("cap {x}"));
    let _ = cu(|| unreachable!("br {{}}"));
    let _ = cu(|| unimplemented!());
    let _ = cu(|| unimplemented!("lit"));
    let _ = cu(|| unimplemented!("x={}", x));
    let _ = cu(|| todo!());
    let _ = cu(|| todo!("lit"));
    let _ = cu(|| todo!("x={x:>3}"));
    let _ = cu(|| panic!("plain {}", 1));
}
