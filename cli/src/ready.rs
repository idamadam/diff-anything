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

/// Those that an engine has read, and not run yet.
#[derive(Default)]
pub struct Read(Vec<(*const u8, qjs::JSValue)>);

impl Read {
    /// Reads all that it takes to run a compare page, before there is a page.
    pub fn ahead(c: &Ctx) -> Result<Self> {
        let mut own = Self::default();
        for code in [SORT, RANK, DOM].into_iter().chain(PAGE.iter().map(|(_, code)| *code)) { own.0.push((code.as_ptr(), read(c, code)?)); }
        Ok(own)
    }

    pub fn run<'js>(&mut self, c: &Ctx<'js>, code: &'static [u8]) -> Result<()> {
        match self.0.iter().position(|(own, _)| *own == code.as_ptr()) { Some(at) => go(c, self.0.swap_remove(at).1).map(|_| ()), None => run(c, code) }
    }

    /// Gives back what was not run after all.
    pub fn clear(&mut self, c: &Ctx) {
        // SAFETY: each was read by this engine, and nothing else has it.
        for (_, own) in self.0.drain(..) { unsafe { qjs::JS_FreeValue(c.as_raw().as_ptr(), own) } }
    }
}

fn read(c: &Ctx, code: &'static [u8]) -> Result<qjs::JSValue> {
    // SAFETY: the code was written by this very version of the engine, and is copied as it is read.
    let read = unsafe { qjs::JS_ReadObject(c.as_raw().as_ptr(), code.as_ptr(), code.len() as _, qjs::JS_READ_OBJ_BYTECODE as _) };
    if unsafe { qjs::JS_IsException(read) } { Err(Error::Exception) } else { Ok(read) }
}

fn go<'js>(c: &Ctx<'js>, read: qjs::JSValue) -> Result<Value<'js>> {
    // SAFETY: it was read by this engine. Running it takes it, and what comes back is ours.
    unsafe {
        let out = qjs::JS_EvalFunction(c.as_raw().as_ptr(), read);
        if qjs::JS_IsException(out) { Err(Error::Exception) } else { Ok(Value::from_raw(c.clone(), out)) }
    }
}

/// Runs one, and gives what its last line comes to.
pub fn run<'js, V: FromJs<'js>>(c: &Ctx<'js>, code: &'static [u8]) -> Result<V> { V::from_js(c, go(c, read(c, code)?)?) }

#[cfg(test)]
mod tests {
    #[test]
    fn the_pages_scripts_are_ready() { assert!(super::PAGE.len() >= 2); }
}
