pub struct Guard<'a> { p: &'a i32 }
impl<'a> Drop for Guard<'a> { fn drop(&mut self) {} }
pub struct Handle { x: i32 }
pub fn get_handle() -> Handle { Handle { x: 1 } }
impl Handle { pub fn borrow_guard(&self) -> Guard<'_> { Guard { p: &self.x } } }
pub fn bad_temp_guard() { let _g = get_handle().borrow_guard(); }
fn main() { bad_temp_guard(); }
