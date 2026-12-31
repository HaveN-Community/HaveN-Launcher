use std::fmt::Write;
use std::path::Path;

/// all pictures of a folder as one list for src/menu.rs
fn list(name: &str, folder: &str) -> String {
    println!("cargo:rerun-if-changed={folder}");
    let mut names: Vec<String> = std::fs::read_dir(folder).unwrap().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(".png").map(String::from)).collect();
    names.sort();
    let mut out = format!("pub static {name}: &[(&str, &[u8])] = &[\n");
    for n in names {
        let _ = writeln!(out, "    ({n:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{folder}/{n}.png\"))),");
    }
    out + "];\n"
}
/// menu/pages.css counts in the launcher's pixels ("12u"): 876 of them are the whole height of the window
fn units(css: &str) -> String {
    let mut out = String::with_capacity(css.len() + 4096);
    let mut number = String::new();
    let mut chars = css.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() || (c == '.' && chars.peek().is_some_and(char::is_ascii_digit)) {
            number.push(c);
            continue;
        }
        if c == 'u' && !number.is_empty() && !chars.peek().is_some_and(|n| n.is_alphanumeric()) {
            if let Ok(n) = number.parse::<f64>() {
                let _ = write!(out, "{:.3}vh", n / 8.76);
                number.clear();
                continue;
            }
        }
        out.push_str(&number);
        number.clear();
        out.push(c);
    }
    out + &number
}
fn main() {
    let to = std::env::var("OUT_DIR").unwrap();
    std::fs::write(Path::new(&to).join("skin.rs"), list("SKIN", "menu/skin") + &list("ICONS", "menu/icon")).unwrap();
    println!("cargo:rerun-if-changed=menu/pages.css");
    std::fs::write(Path::new(&to).join("pages.css"), units(&std::fs::read_to_string("menu/pages.css").unwrap())).unwrap();
    tauri_build::build()
}
