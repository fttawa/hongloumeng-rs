use hongloumeng_rs::{BOOK, chapter, lookup};
use std::{collections::HashSet, fs, process::Command};

#[test]
fn one_function_one_chapter() {
    let mut names = HashSet::new();
    let mut scenes = HashSet::new();
    for (i, c) in BOOK.iter().enumerate() {
        assert_eq!(c.number, i + 1);
        assert!(names.insert(c.name));
        assert!(scenes.insert(c.read()));
        assert_eq!(lookup(c.name).unwrap().number, i + 1);
        assert_eq!(lookup(&format!("第{}回", i + 1)).unwrap().name, c.name);
        assert_eq!(c.title.split_whitespace().count(), 2);
        assert!(c.text.chars().count() > 3000, "{}", c.number);
        assert!(!c.text.contains("-----"));
        assert!(c.read().contains('\n'));
    }
    assert!(chapter(0).is_none() && chapter(121).is_none());
    assert!(lookup("不存在").is_none());
}

#[test]
fn across_the_book() {
    let read = |n| chapter(n).unwrap().read();
    assert!(read(1).contains("36501") && read(120).contains("石头"));
    assert_eq!(read(31).matches("嗤啦").count(), 2);
    assert!(read(34).contains("眼空蓄泪") && chapter(97).unwrap().code.contains("眼空蓄泪"));
    assert!(read(98).starts_with("宝玉，宝玉，你好……"));
    assert!(read(119).contains("第7名"));
    for n in [28, 103] {
        assert!(chapter(n).unwrap().search("rust:mem::swap").is_some());
    }
    assert!(
        chapter(27)
            .unwrap()
            .search("何处有香丘")
            .unwrap()
            .contains("何处有香丘")
    );
}

#[test]
fn command_line() {
    let cli = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_hongloumeng-rs"))
            .args(args)
            .output()
            .unwrap()
    };
    let book = cli(&["list"]);
    assert_eq!(String::from_utf8(book.stdout).unwrap().lines().count(), 120);
    assert_eq!(
        cli(&["code", "焚稿"]).stdout,
        chapter(97).unwrap().program().as_bytes()
    );
    assert!(!cli(&["0"]).status.success());
    assert!(!cli(&["pair", "121"]).status.success());
    assert!(cli(&["find", "rust:mem::swap"]).status.success());
}

#[test]
#[ignore = "逐回调用 rustc 和链接器"]
fn standalone() {
    let dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("chapters-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    std::thread::scope(|scope| {
        for group in BOOK.chunks(30) {
            let dir = &dir;
            scope.spawn(move || {
                for c in group {
                    let path = dir.join(format!("ch{:03}", c.number));
                    let src = path.with_extension("rs");
                    let exe = path.with_extension(std::env::consts::EXE_EXTENSION);
                    fs::write(&src, c.program()).unwrap();
                    let ok = Command::new("rustc")
                        .env("TEMP", dir)
                        .env("TMP", dir)
                        .env("TMPDIR", dir)
                        .args(["--edition=2024", "-Dwarnings"])
                        .arg(&src)
                        .arg("-o")
                        .arg(&exe)
                        .status()
                        .unwrap();
                    assert!(ok.success(), "第{}回", c.number);
                    let result = Command::new(&exe).output().unwrap();
                    assert!(result.status.success());
                    assert_eq!(
                        String::from_utf8(result.stdout).unwrap().trim_end(),
                        c.read(),
                        "第{}回",
                        c.number
                    );
                    fs::remove_file(src).unwrap();
                    fs::remove_file(exe).unwrap();
                    let pdb = path.with_extension("pdb");
                    if pdb.exists() {
                        fs::remove_file(pdb).unwrap();
                    }
                }
            });
        }
    });
    fs::remove_dir(dir).unwrap();
}
