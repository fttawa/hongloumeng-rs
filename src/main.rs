use hongloumeng_rs::{BOOK, lookup};
use std::{
    io::{self, Write},
    process::ExitCode,
};
const HELP: &str = "红楼梦.rs　·　一百二十回\n\n  hongloumeng-rs 27          读一回，可用函数名或第27回\n  hongloumeng-rs pair 撕扇    对照源码和运行结果\n  hongloumeng-rs code 97     导出独立 Rust 程序\n  hongloumeng-rs text 52     读底本正文\n  hongloumeng-rs find 旧帕    搜回目、改写与底本\n  hongloumeng-rs find rust:take   搜源码\n  hongloumeng-rs list        列目录\n  hongloumeng-rs all         通读改写";
fn run(args: &[String], mut out: impl Write) -> io::Result<()> {
    let bad = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "请输入 1 到 120 的回号或准确的函数名。用 --help 查看用法。",
        )
    };
    let (cmd, key) = match args {
        [] => ("pair", "1"),
        [a] => match a.as_str() {
            "help" | "-h" | "--help" => return writeln!(out, "{HELP}"),
            "list" | "all" => (a.as_str(), ""),
            _ => ("run", a.as_str()),
        },
        [a, b]
            if !b.trim().is_empty()
                && matches!(a.as_str(), "pair" | "text" | "code" | "find" | "run") =>
        {
            (a.as_str(), b.as_str())
        }
        _ => return Err(bad()),
    };
    if matches!(cmd, "list" | "all" | "find") {
        let mut found = false;
        for c in &BOOK {
            match cmd {
                "list" => writeln!(out, "{}", c.heading())?,
                "all" => writeln!(out, "{}\n{}\n", c.heading(), c.read())?,
                _ => {
                    if let Some(line) = c.search(key) {
                        found = true;
                        writeln!(out, "{}\n  {line}", c.heading())?;
                    }
                }
            }
        }
        if cmd == "find" && !found {
            writeln!(out, "未找到「{key}」。")?;
        }
        return Ok(());
    }
    let c = lookup(key).ok_or_else(bad)?;
    match cmd {
        "code" => write!(out, "{}", c.program()),
        "text" => writeln!(out, "第{}回　{}\n{}", c.number, c.title, c.text),
        "pair" => writeln!(out, "{}\n\n{}\n\n{}", c.heading(), c.code, c.read()),
        _ => writeln!(out, "{}\n{}", c.heading(), c.read()),
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args, io::stdout().lock()) {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
        _ => ExitCode::SUCCESS,
    }
}
