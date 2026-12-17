// Moves out of Box contents: remaining parts dropped and the allocation freed (counted by a global allocator).
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { ALLOCS.fetch_add(1, Ordering::SeqCst); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { FREES.fetch_add(1, Ordering::SeqCst); System.dealloc(p, l) }
}
#[global_allocator]
static GA: Counting = Counting;
fn live() -> usize { ALLOCS.load(Ordering::SeqCst) - FREES.load(Ordering::SeqCst) }
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn main() {
    let base = live();
    {
        let mut b = Box::new(E(2));
        let inner = *b;
        *b = E(3);
        println!("reinit {} {}", inner.0, b.0);
    }
    println!("leak2 {}", live() - base);
    {
        let b = Box::new(E(40));
        if std::hint::black_box(true) { take(*b); }
        println!("cond");
    }
    println!("leak6 {}", live() - base);
}
