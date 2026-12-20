use hongloumeng_rs::BOOK;
use std::{fmt::Write, fs};

// JSON string literal embedded in a script element. Escape HTML delimiters too.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' | '>' | '&' | '\u{2028}' | '\u{2029}' | '\0'..='\u{1f}' => {
                write!(out, "\\u{:04x}", ch as u32).unwrap()
            }
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn render() -> String {
    let keys: Vec<_> = include_str!("../../edition/anchors.txt").lines().collect();
    assert_eq!(keys.len(), BOOK.len());
    let mut records = Vec::new();
    for (c, key) in BOOK.iter().zip(keys) {
        assert!(
            !key.is_empty() && c.text.contains(key),
            "第{}回未找到定位词 {key}",
            c.number
        );
        let fields = [c.name, c.title, c.code, &c.read(), key, c.text].map(quote);
        records.push(format!("[{}]", fields.join(",")));
    }
    include_str!("../../edition/reader.html")
        .replace("\r\n", "\n")
        .replace("/*BOOK*/", &records.join(",\n"))
}

fn single_file() -> String {
    let mut s = String::from(
        "//! 红楼梦.rs · rustc --edition=2024 红楼梦.rs -o book\n//! 带回号读一回，省略回号通读改写。由 cargo run --bin edition 生成。\n\n",
    );
    for c in &BOOK {
        writeln!(s, "// 第{}回　{}\n{}\n", c.number, c.title, c.code).unwrap();
    }
    s.push_str("fn main() {\n    let book: [(&str, fn() -> String); 120] = [\n");
    for c in &BOOK {
        writeln!(s, "        ({:?}, {}),", c.heading(), c.name).unwrap();
    }
    s.push_str(
        r#"    ];
    if let Some(arg) = std::env::args().nth(1) {
        let number = arg.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
        let Some((title, run)) = number.and_then(|i| book.get(i)) else {
            eprintln!("请输入 1 到 120 的回号。");
            std::process::exit(2);
        };
        println!("{title}\n{}", run());
    } else {
        for (title, run) in book {
            println!("{title}\n{}\n", run());
        }
    }
}
"#,
    );
    s
}

fn artifacts() -> [(&'static str, String); 2] {
    [
        ("dist/红楼梦.html", render()),
        ("dist/红楼梦.rs", single_file()),
    ]
}
fn main() -> std::io::Result<()> {
    fs::create_dir_all("dist")?;
    for (path, content) in artifacts() {
        fs::write(path, content)?;
    }
    Ok(())
}

#[test]
fn edition_is_current() {
    for (path, content) in artifacts() {
        assert!(
            fs::read_to_string(path).unwrap().replace("\r\n", "\n") == content,
            "{path} 需要用 cargo run --bin edition 重新生成"
        );
    }
}
