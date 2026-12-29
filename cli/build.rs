//! Compiles the scripts that the program comes with, so that it doesn't read them each time it runs: see src/ready.rs.
use std::{env, fs, path::Path};

use rquickjs::{CatchResultExt, Context, Ctx, Runtime, qjs};

#[path = "src/marked.rs"]
mod marked;

const PAGE: &str = "../skills/diff-anything/compare-template.html";

/// Without its text, which is only for a function that is printed. With its lines, for what is said of a fault.
fn compile(c: &Ctx, name: &str, text: &str) -> Vec<u8> {
    let source = format!("{text}\0");
    let name = format!("{name}\0");
    // SAFETY: the text ends in a zero, and what the engine hands out is copied and given back.
    unsafe {
        let own = c.as_raw().as_ptr();
        let flags = qjs::JS_EVAL_TYPE_GLOBAL | qjs::JS_EVAL_FLAG_STRICT | qjs::JS_EVAL_FLAG_COMPILE_ONLY;
        let made = qjs::JS_Eval(own, source.as_ptr().cast(), text.len() as _, name.as_ptr().cast(), flags as _);
        assert!(!qjs::JS_IsException(made), "{name}: {:?}", c.catch());
        let mut long = 0;
        let bytes = qjs::JS_WriteObject(own, &mut long, made, (qjs::JS_WRITE_OBJ_BYTECODE | qjs::JS_WRITE_OBJ_STRIP_SOURCE) as _);
        assert!(!bytes.is_null(), "{name}: could not be written");
        let out = std::slice::from_raw_parts(bytes, long as usize).to_vec();
        qjs::js_free(own, bytes.cast());
        qjs::JS_FreeValue(own, made);
        out
    }
}

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    let put = |name: &str, bytes: &[u8]| fs::write(Path::new(&out).join(name), bytes).unwrap();
    let read = |path: &str| { println!("cargo:rerun-if-changed={path}"); fs::read_to_string(path).unwrap() };
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/marked.rs");
    let runtime = Runtime::new().unwrap();
    runtime.set_max_stack_size(4 << 20);
    Context::full(&runtime).unwrap().with(|c| {
        for name in ["sort", "rank", "dom", "guest", "canvas", "intl", "words"] { put(&format!("{name}.bin"), &compile(&c, name, &read(&format!("src/{name}.js")))); }

        // The page's own, with what main.rs and rank.js put in.
        let page = marked::MARKED.iter().fold(read(PAGE), |page, (own, ours)| page.replace(own, ours));
        c.eval::<(), _>("globalThis.$ = { boxesNear: {} }").unwrap();
        c.eval::<(), _>(read("src/rank.js")).catch(&c).unwrap();
        let mut list = String::from("&[");
        for (at, rest) in page.split("\n<script>").skip(1).enumerate() {
            let text = rest.split("</script>").next().unwrap();
            let print = text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
            c.globals().set("text", text).unwrap();
            let quick: String = c.eval("$quick(text)").catch(&c).unwrap();
            put(&format!("page{at}.bin"), &compile(&c, "page", &quick));
            list += &format!("({print}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/page{at}.bin\")) as &[u8]),");
        }
        put("page.rs", (list + "]").as_bytes());
    });
}
