//! What tells the page's script that something it asked before still holds. Script asks the same things of a compared page
//! again and again, and an answer from memory is far quicker than one from here. So both sides see these few numbers: one
//! that says whether the layout has to be worked out again, and for each page one that goes up whenever that page, or how
//! it is laid out, is another.
use std::cell::Cell;
use std::rc::Rc;

use rquickjs::{Ctx, Value, qjs};

const MANY: usize = 1 << 12;
/// Whether a layout is due.
const DUE: usize = 0;
/// Goes up with every page, for the pages past the last number.
const ANY: usize = 1;
const FIRST: usize = 2;

pub struct Marks(Rc<[Cell<u32>]>);
impl Default for Marks {
    fn default() -> Self { let all = Self(vec![Cell::new(1); MANY].into()); all.due(true); all }
}
impl Marks {
    pub fn due(&self, on: bool) { self.0[DUE].set(on as u32); }
    /// This page is not what it was.
    pub fn moved(&self, page: usize) {
        for at in [ANY, FIRST + page] { if let Some(own) = self.0.get(at) { own.set(own.get().wrapping_add(1)); } }
    }
    pub fn all_moved(&self) { for own in &self.0[ANY..] { own.set(own.get().wrapping_add(1)); } }

    /// The same numbers, as script reads them.
    pub fn shared<'js>(&self, c: &Ctx<'js>) -> rquickjs::Result<Value<'js>> {
        use std::ffi::c_void;
        // The engine asks for a size of none when it is done with it. It asks for no other, as this has the one size.
        unsafe extern "C" fn let_go(_: *mut qjs::JSRuntime, held: *mut c_void, _: *mut c_void, size: qjs::size_t) -> *mut c_void {
            if size == 0 { drop(unsafe { Box::from_raw(held as *mut Rc<[Cell<u32>]>) }); }
            std::ptr::null_mut()
        }
        let held = Box::into_raw(Box::new(self.0.clone()));
        // SAFETY: the numbers live as long as the box, which goes when the engine lets go of the buffer. Both sides are on one thread.
        let buffer = unsafe {
            let raw = qjs::JS_NewArrayBuffer(c.as_raw().as_ptr(), self.0.as_ptr() as *mut u8, (MANY * 4) as _, 0, Some(let_go), held.cast(), false);
            Value::from_raw(c.clone(), raw)
        };
        let array: rquickjs::function::Constructor = c.globals().get("Uint32Array")?;
        array.construct((buffer,))
    }
}
