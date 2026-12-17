use std::panic;
use std::thread;
fn main() {
    let h = thread::spawn(|| {
        println!("spawned name {:?}", thread::current().name());
        panic!("from spawned first");
    });
    let _ = h.join();
    println!("main name {:?}", thread::current().name());
    let h = thread::Builder::new().name("outer".into()).spawn(|| {
        let inner = thread::spawn(|| panic!("inner {}", 1));
        let _ = inner.join();
        let n = thread::Builder::new().name("named-inner".into()).spawn(|| { let v: Vec<u8> = Vec::new(); v[0] }).unwrap();
        let _ = n.join();
        panic!("outer done");
    }).unwrap();
    let _ = h.join();
    panic::set_hook(Box::new(|i| eprintln!("custom: {}", i.payload().downcast_ref::<&str>().unwrap_or(&"?"))));
    let _ = panic::catch_unwind(|| panic!("hooked"));
    let _ = panic::take_hook();
    let _ = panic::catch_unwind(|| panic!("default again"));
    let _ = panic::catch_unwind(|| panic::panic_any(String::from("string payload")));
    let r = panic::catch_unwind(|| { let x: Option<u8> = None; x.expect("expected thing") });
    println!("{}", r.is_err());
    std::process::exit(0);
}
