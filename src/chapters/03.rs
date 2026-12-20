// 第21回
pub fn 续庄子() -> String {
    let mut 书 = String::from("庄子");
    for 人 in ["宝玉", "黛玉"] {
        书.push_str(&format!(" → {人}"));
    }
    format!("{书}。\n宝玉续了一篇，要断绝儿女情。黛玉在后头续一首，单笑他断得这样长。")
}

// 第22回
pub fn 灯谜() -> String {
    let 谜底 = ["爆竹", "算盘", "风筝", "海灯"];
    let 贾政 = ["一响而散", "乱如麻", "随风而去", "清冷孤独"];
    let 谶 = 谜底
        .into_iter()
        .zip(贾政)
        .map(|(物, 命)| format!("{物}，{命}"))
        .collect::<Vec<_>>();
    format!(
        "孩子们猜中了前半截。贾政独自猜到后半截。\n{}。",
        谶.join("。")
    )
}

// 第23回
pub fn 共读西厢() -> String {
    use std::rc::Rc;
    let 宝玉 = Rc::new("落红成阵");
    let 黛玉 = Rc::clone(&宝玉);
    format!(
        "一本《西厢》，{}个人。\n宝玉读到「{宝玉}」，黛玉也正读到「{黛玉}」。一阵风过，书上真落满了桃花。",
        Rc::strong_count(&宝玉)
    )
}

// 第24回
pub fn 醉金刚() -> String {
    let 银子 = 15_342;
    let 利钱 = 0;
    let 还 = 银子 + 利钱;
    format!(
        "贾芸到钱铺复秤，十五两三钱四分二厘，一厘不少。\n倪二连文契都不许写。日后该还{还}厘，另有一笔，秤不出来。"
    )
}

// 第25回
pub fn 持诵() -> String {
    let mut 日子 = 1..=33;
    let 病中 = 日子.by_ref().take(32).count();
    format!(
        "通灵玉挂在门楣上，守了凤姐和宝玉{病中}天。\n第{}天，门里那两个，终于又是旧日模样。",
        日子.next().unwrap()
    )
}

// 第26回
pub fn 闭门羹() -> String {
    let 叩门 = Some("是我");
    let 认得 = 叩门.filter(|声音| *声音 == "林姑娘");
    let 回话 = 认得.map_or("一概不许放人进来", |_| "快开门");
    format!("晴雯隔门说，{回话}。\n黛玉在门外站了一会儿，听见宝钗在里头笑。")
}

// 第27回
pub fn 葬花() -> String {
    let mut 锦囊 = vec!["落红", "残瓣", "余香"];
    let 花冢 = std::mem::take(&mut 锦囊);
    format!(
        "{}，一齐归了土。黛玉抖了抖空锦囊。\n侬今葬花人笑痴，他年葬侬知是谁？",
        花冢.join("、")
    )
}

// 第28回
pub fn 茜香罗() -> String {
    let (mut 宝玉, mut 蒋玉菡) = ("袭人的松花汗巾", "大红茜香罗");
    std::mem::swap(&mut 宝玉, &mut 蒋玉菡);
    format!("宝玉带回{宝玉}，蒋玉菡系上了{蒋玉菡}。\n两个人换了信物，第三个人还蒙在鼓里。")
}

// 第29回
pub fn 冤家() -> String {
    let mut 玉 = Some("通灵玉");
    let mut 穗子 = Some("黛玉结的穗子");
    let 摔下去 = 玉.take();
    玉 = 摔下去;
    format!(
        "{}摔下去，捡起来还是那么一块。\n剪子一响，{}却接不回去了。",
        玉.unwrap(),
        穗子.take().unwrap()
    )
}

// 第30回
pub fn 龄官画蔷() -> String {
    let 一笔一画 = "蔷".repeat(3000);
    let 看见 = 一笔一画.chars().count();
    let 认得 = 一笔一画
        .chars()
        .collect::<std::collections::HashSet<_>>()
        .len();
    format!(
        "雨下来了。龄官写了{看见}个字，宝玉只读出{认得}个字。\n她写的是一个人的名字。他还只当是一朵花。"
    )
}
