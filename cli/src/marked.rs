// Also read by ../build.rs, which compiles the page's script with these in it.
/// The places where the page draws a callout and its line, and the same with what is ours to know: which changes it is
/// about, and that it is a check. Nothing here is drawn by itself.
pub const MARKED: &[(&str, &str)] = &[
    ("if (note.written) node.dataset.written = \"true\";", "if (note.written) node.dataset.written = \"true\"; node.dataset.about = note.changes.join(\" \"); if (note.check) node.dataset.check = \"true\";"),
    ("\"data-n\": n, \"data-side\": side", "\"data-n\": n, ...(item.note.check ? { \"data-check\": \"true\" } : {}), \"data-side\": side"),
    ("\"data-n\": entry.change.n, \"data-side\": side", "\"data-n\": entry.change.n, ...(entry.note.check ? { \"data-check\": \"true\" } : {}), \"data-side\": side"),
    ("await fillWindows(board.windows, renderings);", "if (window.diffAnythingReach) diffAnythingReach.board(board, result.changes, frames, scale); await fillWindows(board.windows, renderings);"),
    // One thing inside another gives up its callout where there are many. Not one that somebody wrote.
    ("inner = own(child);", "inner = child.note.written ? null : own(child);"),
];
