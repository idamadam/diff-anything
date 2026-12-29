//! Where the time goes, for whoever makes this faster: cargo build --profile fast --features times. Then every run says
//! on stderr how long each part took and how often script asked for what. With DIFF_ANYTHING_LINES=1 it also says which
//! lines of script it was in and which asked for a layout, which takes time of its own. Without the feature nothing of
//! this is in the program.
#![cfg_attr(not(feature = "times"), allow(dead_code))]

#[cfg(not(feature = "times"))]
mod own {
    pub struct Span;
    #[inline(always)]
    pub fn span(_: &'static str) -> Span { Span }
    #[inline(always)]
    pub fn say() {}
    #[inline(always)]
    pub fn laid() {}
}

#[cfg(feature = "times")]
mod own {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    #[derive(Default)]
    struct Held { open: Vec<(&'static str, Instant, Duration)>, all: HashMap<&'static str, (u64, Duration, Duration)> }
    thread_local!(static HELD: RefCell<Held> = RefCell::default());
    static DONE: Mutex<Vec<(&'static str, (u64, Duration, Duration))>> = Mutex::new(vec![]);
    static LINES: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

    pub struct Span;
    pub fn span(name: &'static str) -> Span { HELD.with_borrow_mut(|h| h.open.push((name, Instant::now(), Duration::ZERO))); Span }
    impl Drop for Span {
        fn drop(&mut self) {
            HELD.with_borrow_mut(|h| {
                let Some((name, from, inside)) = h.open.pop() else { return };
                let took = from.elapsed();
                if let Some(up) = h.open.last_mut() { up.2 += took; }
                // One inside another of the same name counts once.
                let again = h.open.iter().any(|(own, ..)| *own == name);
                let own = h.all.entry(name).or_default();
                own.0 += 1; if !again { own.1 += took; } own.2 += took.saturating_sub(inside);
            });
        }
    }
    /// The parts are timed on the thread that does the work: this is said there, once it is done.
    pub fn done() { HELD.with_borrow_mut(|h| DONE.lock().unwrap().extend(h.all.drain())); }

    pub fn say() {
        done();
        let mut all: Vec<_> = std::mem::take(&mut *DONE.lock().unwrap());
        all.sort_by_key(|(_, (_, _, own))| std::cmp::Reverse(*own));
        eprintln!("{:>9} {:>9} {:>9}  part", "ms", "own ms", "times");
        for (name, (times, whole, own)) in all { eprintln!("{:9.2} {:9.2} {:9}  {name}", whole.as_secs_f64() * 1e3, own.as_secs_f64() * 1e3, times); }
        let mut laid: Vec<_> = LAID.lock().unwrap().take().unwrap_or_default().into_iter().collect();
        laid.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for (line, n) in laid { eprintln!("LAID {n} {line}"); }
        let Some(lines) = LINES.lock().unwrap().take() else { return };
        let all: u64 = lines.values().sum();
        let mut lines: Vec<_> = lines.into_iter().collect();
        lines.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        eprintln!("script, by stack: {all} looks");
        for (line, n) in lines.iter() { eprintln!("STACK {n} {line}"); }
    }

    /// Looks every millisecond or so at which lines of script are running. Taken when the engine asks whether to go on.
    pub fn watch(runtime: &rquickjs::Runtime, context: &rquickjs::Context) {
        if std::env::var_os("DIFF_ANYTHING_LINES").is_none() { return }
        let raw = context.as_raw().as_ptr() as usize;
        let last = std::cell::Cell::new(Instant::now());
        let busy = std::cell::Cell::new(false);
        runtime.set_interrupt_handler(Some(Box::new(move || {
            if busy.get() || last.get().elapsed() < Duration::from_micros(300) { return false; }
            busy.set(true);
            let line = stack(raw);
            *LINES.lock().unwrap().get_or_insert_default().entry(line).or_default() += 1;
            last.set(Instant::now());
            busy.set(false);
            false
        })));
        RAW.set(raw);
    }
    thread_local!(static RAW: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
    static LAID: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
    /// Who asked for a layout.
    pub fn laid() { if RAW.get() != 0 { *LAID.lock().unwrap().get_or_insert_default().entry(stack(RAW.get())).or_default() += 1; } }
    fn stack(raw: usize) -> String {
            use rquickjs::qjs;
            let stack = unsafe {
                let c = raw as *mut qjs::JSContext;
                let code = c"(new Error).stack";
                let value = qjs::JS_Eval(c, code.as_ptr(), code.to_bytes().len() as _, c"look".as_ptr(), 0);
                let mut size = 0;
                let text = qjs::JS_ToCStringLen2(c, &mut size, value, false);
                let out = if text.is_null() { String::new() } else { String::from_utf8_lossy(std::slice::from_raw_parts(text as *const u8, size as usize)).into_owned() };
                qjs::JS_FreeCString(c, text);
                qjs::JS_FreeValue(c, value);
                out
            };
            stack.lines().skip(1).take(14).map(|l| l.trim().trim_start_matches("at ")).collect::<Vec<_>>().join(" < ")
    }
}
pub use own::*;
