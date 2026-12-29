//! The scripts this program comes with, compiled when it was built: see ../build.rs. Reading them is most of what script takes to start.
use rquickjs::{Ctx, Error, FromJs, Result, Value, qjs};

macro_rules! ready { ($name:literal) => { include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".bin")) }; }
pub const SORT: &[u8] = ready!("sort");
pub const RANK: &[u8] = ready!("rank");
pub const DOM: &[u8] = ready!("dom");
pub const GUEST: &[u8] = ready!("guest");
pub const CANVAS: &[u8] = ready!("canvas");
pub const INTL: &[u8] = ready!("intl");
pub const WORDS: &[u8] = ready!("words");
/// The compare page's own scripts, each with the print of its text.
const PAGE: &[(u64, &[u8])] = include!(concat!(env!("OUT_DIR"), "/page.rs"));

/// FNV-1a, as in ../build.rs.
fn print(text: &str) -> u64 { text.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

/// A script of a page, if it is one that this program comes with.
pub fn of(script: &str) -> Option<&'static [u8]> { if script.len() < 1000 { return None } let own = print(script); PAGE.iter().find(|(print, _)| *print == own).map(|(_, code)| *code) }

/// Runs one, and gives what its last line comes to.
pub fn run<'js, V: FromJs<'js>>(c: &Ctx<'js>, code: &'static [u8]) -> Result<V> {
    // SAFETY: the code was written by this very version of the engine, and is copied as it is read. Running it takes what was read.
    let out = unsafe {
        let own = c.as_raw().as_ptr();
        let read = qjs::JS_ReadObject(own, code.as_ptr(), code.len() as _, qjs::JS_READ_OBJ_BYTECODE as _);
        if qjs::JS_IsException(read) { return Err(Error::Exception) }
        let out = qjs::JS_EvalFunction(own, read);
        if qjs::JS_IsException(out) { return Err(Error::Exception) }
        Value::from_raw(c.clone(), out)
    };
    V::from_js(c, out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_pages_scripts_are_ready() { assert!(super::PAGE.len() >= 2); }
}
