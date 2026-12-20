//! 《红楼梦》一百二十回。
//! ```
//! use hongloumeng_rs::{chapter,chapters};
//! assert_eq!(chapter(31).unwrap().read(), chapters::撕扇());
//! ```
pub mod chapters {
    #[path = "01.rs"]
    mod book01;
    pub use book01::*;
    #[path = "02.rs"]
    mod book02;
    pub use book02::*;
    #[path = "03.rs"]
    mod book03;
    pub use book03::*;
    #[path = "04.rs"]
    mod book04;
    pub use book04::*;
    #[path = "05.rs"]
    mod book05;
    pub use book05::*;
    #[path = "06.rs"]
    mod book06;
    pub use book06::*;
    #[path = "07.rs"]
    mod book07;
    pub use book07::*;
    #[path = "08.rs"]
    mod book08;
    pub use book08::*;
    #[path = "09.rs"]
    mod book09;
    pub use book09::*;
    #[path = "10.rs"]
    mod book10;
    pub use book10::*;
    #[path = "11.rs"]
    mod book11;
    pub use book11::*;
    #[path = "12.rs"]
    mod book12;
    pub use book12::*;
}

pub struct Chapter {
    pub number: usize,
    pub name: &'static str,
    pub title: &'static str,
    pub code: &'static str,
    pub text: &'static str,
    run: fn() -> String,
}
include!(concat!(env!("OUT_DIR"), "/index.rs"));

impl Chapter {
    pub fn read(&self) -> String {
        (self.run)()
    }
    pub fn program(&self) -> String {
        format!(
            "// 第{}回　{}\n{}\n\nfn main() {{\n    println!(\"{{}}\", {}());\n}}\n",
            self.number, self.title, self.code, self.name
        )
    }
    pub fn heading(&self) -> String {
        format!("第{:03}回　{}　·　{}", self.number, self.title, self.name)
    }
    pub fn search(&self, query: &str) -> Option<String> {
        if let Some(needle) = query.strip_prefix("rust:") {
            return self
                .code
                .lines()
                .find(|line| !needle.is_empty() && line.contains(needle))
                .map(|line| line.trim().to_owned());
        }
        if query.is_empty() {
            return None;
        }
        let out = self.read();
        for source in [self.name, self.title, &out, self.text] {
            if let Some(at) = source.find(query) {
                let start = source[..at]
                    .char_indices()
                    .rev()
                    .nth(14)
                    .map_or(0, |(i, _)| i);
                let after = &source[at + query.len()..];
                let end =
                    at + query.len() + after.char_indices().nth(24).map_or(after.len(), |(i, _)| i);
                return Some(source[start..end].replace('\n', " "));
            }
        }
        None
    }
}

pub fn chapter(number: usize) -> Option<&'static Chapter> {
    BOOK.get(number.checked_sub(1)?)
}

pub fn lookup(key: &str) -> Option<&'static Chapter> {
    let digits = key.trim_start_matches('第').trim_end_matches('回');
    match digits.parse::<usize>() {
        Ok(n) => chapter(n),
        Err(_) => BOOK.iter().find(|c| c.name == key),
    }
}
