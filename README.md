# 红楼梦.rs

一百二十回，每回一个可以单独编译的中文 Rust 函数。

[下载全书 ZIP](https://github.com/fttawa/hongloumeng-rs/archive/refs/heads/main.zip) · [单文件源码](dist/红楼梦.rs) · [离线对照读本](dist/红楼梦.html) · [底本说明](data/README.md)

女娲炼了三万六千五百零一块石头。故事从迭代器里剩下的那一块开始。

```rust
pub fn 补天() -> String {
    let mut 顽石 = 1..=36_501;
    let 补天 = 顽石.by_ref().take(36_500).count();
    let 我 = 顽石.next().unwrap();
    format!("天用了{补天}块石头。\n我是第{我}块。天衣无缝，我只好往人间去。")
}
```

运行第一回，石头会自己开口。

```text
天用了36500块石头。
我是第36501块。天衣无缝，我只好往人间去。
```

## 从一把扇子读起

[第三十一回](src/chapters/04.rs#L2)里，晴雯撕坏了一把扇子，宝玉又拿了一把来。

```rust
struct 扇子;
fn 撕(_: 扇子) -> &'static str {
    "嗤啦"
}
let (宝玉的, 麝月的) = (扇子, 扇子);
let 响声 = [撕(宝玉的), 撕(麝月的)];
```

把第二个 `撕(麝月的)` 改成 `撕(宝玉的)`，编译器就会拦住你。`扇子` 没有实现 `Copy`，第一声响的时候，所有权已经交了出去。要再听一声，得另找一把。

| 回目 | 可以留意的地方 |
| --- | --- |
| [第七回 · 送宫花](src/chapters/01.rs#L74) | 拿到两枝和只剩两枝，算出来的数一样。 |
| [第二十三回 · 共读西厢](src/chapters/03.rs#L26) | `Rc::clone` 添了一位读者，书仍是一本。 |
| [第二十八回 · 茜香罗](src/chapters/03.rs#L75) 和 [第一百零三回 · 换碗](src/chapters/11.rs#L22) | 同一个 `swap`，一回换了汗巾，一回换了两碗汤。 |
| [第五十二回 · 病补雀金裘](src/chapters/06.rs#L13) 和 [第八十九回 · 人亡物在](src/chapters/09.rs#L74) | 补得越好，日后越找不到她落针的地方。 |
| [第九十七回 · 焚稿](src/chapters/10.rs#L67) | 火盆收走了整份诗稿，只肯交还一个行数。 |
| [第一百一十五回 · 真假宝玉](src/chapters/12.rs#L37) | 比较相貌和比较整个人，`==` 给出两种答案。 |
| [第一百二十回 · 石头记](src/chapters/12.rs#L118) | 雪地清空，回到青埂峰下。 |

每回选一个场景或意象，运行结果是文学改写。对白、细节和算例有想象与简化，各回独立运行。要看人物还说了什么、前后发生了什么，可随时翻回同回原文。**全书含剧透。**

## 不装 Rust 也能读

下载 ZIP，解压后用浏览器打开 [dist/红楼梦.html](dist/红楼梦.html)。也可以到该文件的 GitHub 页面选择 **Download raw file**，单独保存 HTML。源码、实算结果和一百二十回简体检索本都在里面，全程可离线使用。

- 按 `/` 搜 `旧帕`、`晴雯`、`第27回` 或 `rust:swap`。按回车打开第一条结果。
- 在目录上方选一条线索，例如「晴雯 · 一声撕扇」。用 `←` `→` 按线索翻回，选「全书目录」恢复原顺序。手机上点「目录」打开搜索。
- 点「在原文中读」跳到高亮段落。「保存本回 .rs」会一并写好 `main()`，浏览器展示的是生成时算好的结果。

## 只带走一个 Rust 文件

在项目根目录运行以下命令。单文件版含全部改写，省略数字可从头读到尾。

```sh
rustc --edition=2024 dist/红楼梦.rs -o book
./book 31
```

Windows 上可将第二行换成 `./book.exe 31`。

## 用 Cargo 读、搜、导出

工程只用标准库，已在 Rust 1.93.1 上验证。直接运行默认展示第一回。

```sh
cargo run --offline --quiet -- 27
cargo run --offline --quiet -- pair 撕扇
cargo run --offline --quiet -- text 52
cargo run --offline --quiet -- find 旧帕
cargo run --offline --quiet -- find rust:swap
cargo run --offline --quiet -- list
cargo run --offline --quiet -- all
cargo run --offline --quiet -- code 97 > ch097.rs
rustc --edition=2024 ch097.rs
```

在 Windows PowerShell 5.1 中导出代码，请用 `| Set-Content -Encoding UTF8 ch097.rs` 替换 `> ch097.rs`。普通搜索逐回返回首个匹配片段，`rust:` 搜索代码，区分大小写。

## 改一回试试

[章节源码](src/chapters)每十回一份，`01.rs` 是第一至十回，`12.rs` 是第一百一十一至一百二十回。[构建脚本](build.rs)会核对回号，登记函数和对应原文。[定位词](edition/anchors.txt)每回一行，用于从改写跳回原文。

```sh
cargo fmt
cargo run --offline --bin edition
cargo test --offline --locked -- --include-ignored
cargo clippy --offline --all-targets -- -D warnings
```

`edition` 会重新生成 `dist` 下的两份读本。完整测试会调用 `rustc` 逐回编译、运行导出的程序，核对每一回的输出，并检查两份读本是否需要更新。
