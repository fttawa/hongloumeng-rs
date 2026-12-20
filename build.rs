use std::{env, fmt::Write, fs, path::PathBuf};

// 以回号为边界，同时登记函数指针和可导出的同一份源码。
fn main() {
    println!("cargo:rerun-if-changed=src/chapters");
    println!("cargo:rerun-if-changed=data/红楼梦.txt");
    let text = fs::read_to_string("data/红楼梦.txt")
        .unwrap()
        .replace("\r\n", "\n");
    let mut chapters = text.trim().split("\n\n");
    let mut index = String::from("pub static BOOK: [Chapter; 120] = [\n");
    for section in 1..=12 {
        let file = format!("src/chapters/{section:02}.rs");
        let src = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
        let parts: Vec<_> = src.trim().split("// 第").skip(1).collect();
        assert_eq!(parts.len(), 10, "{file}");
        for (offset, part) in parts.iter().enumerate() {
            let number = (section - 1) * 10 + offset + 1;
            let code = part
                .strip_prefix(&format!("{number}回\n"))
                .expect("源码回号错位")
                .trim();
            let name = code
                .strip_prefix("pub fn ")
                .unwrap()
                .split_once('(')
                .unwrap()
                .0;
            let (heading, text) = chapters.next().unwrap().split_once('\n').unwrap();
            let title = heading
                .strip_prefix(&format!("第{number}回　"))
                .expect("底本回号错位");
            writeln!(index,"Chapter {{ number:{number}, name:{name:?}, title:{title:?}, code:{code:?}, text:{text:?}, run:chapters::{name} }},").unwrap();
        }
    }
    assert!(chapters.next().is_none());
    index.push_str("];\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("index.rs"),
        index,
    )
    .unwrap();
}
