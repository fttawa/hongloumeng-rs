// 第1回
pub fn 补天() -> String {
    let mut 顽石 = 1..=36_501;
    let 补天 = 顽石.by_ref().take(36_500).count();
    let 我 = 顽石.next().unwrap();
    format!("天用了{补天}块石头。\n我是第{我}块。天衣无缝，我只好往人间去。")
}

// 第2回
pub fn 冷子兴演说荣国府() -> String {
    let 门面 = ["宁国府", "荣国府"];
    let 内囊 = ["人丁", "排场", "进项"];
    let (长, 消) = 内囊.split_at(2);
    format!(
        "{}，隔一条巷子，一样的气派。\n{}都长了，独独{}消了。",
        门面.join("、"),
        长.join("和"),
        消[0]
    )
}

// 第3回
pub fn 摔玉() -> String {
    let mut 宝玉 = Some("通灵宝玉");
    let 黛玉: Option<&str> = None;
    match (宝玉.as_ref(), 黛玉) {
        (Some(_), None) => format!(
            "妹妹没有，我也不要了！\n咣当。地上多了一块{}。",
            宝玉.take().unwrap()
        ),
        (_, Some(玉)) => format!("原来妹妹也有{玉}。"),
        _ => String::from("两手空空，倒也相配。"),
    }
}

// 第4回
pub fn 护官符() -> String {
    use std::collections::HashSet;
    let 护官符 = HashSet::from(['贾', '史', '王', '薛']);
    let 被告 = "薛蟠";
    let 判词 = if 被告.starts_with(|姓| 护官符.contains(&姓)) {
        "已死，免提"
    } else {
        "拘来问话"
    };
    format!("冯渊真的死了。\n贾雨村提起笔，叫活着的{被告}也死了一回。案结，{被告}{判词}。")
}

// 第5回
pub fn 太虚幻境() -> String {
    let 正册 = ["玉带林中挂", "金簪雪里埋"];
    let 解签 = |句: &str| {
        句.chars()
            .filter(|字| "林雪".contains(*字))
            .collect::<String>()
    };
    let 线索 = 正册.map(解签);
    format!(
        "{}，{}。\n宝玉认得一个{}字，一个{}字。再合上册子，还是一个人也没认出来。",
        正册[0], 正册[1], 线索[0], 线索[1]
    )
}

// 第6回
pub fn 一进荣国府() -> String {
    let mut 凤姐 = Some(20);
    let 姥姥 = 凤姐.take().unwrap();
    format!(
        "刘姥姥把{姥姥}两银子往怀里一揣，领着板儿出了后门。\n门房只记得她来讨过一回钱。且替他把这笔记住。"
    )
}

// 第7回
pub fn 送宫花() -> String {
    let mut 花 = 12;
    for 拿去 in [2, 2, 2, 4] {
        花 -= 拿去;
    }
    format!("周瑞家的揭开匣子，给林姑娘的两枝，一枝也没少。\n黛玉往匣子里一看，果然只剩{花}枝。")
}

// 第8回
pub fn 金玉() -> String {
    let 玉 = ["莫失莫忘", "仙寿恒昌"];
    let 锁 = ["不离不弃", "芳龄永继"];
    let 对子 = 玉
        .into_iter()
        .zip(锁)
        .map(|(上, 下)| format!("{上}　{下}"))
        .collect::<Vec<_>>();
    format!(
        "{}\n莺儿只把两件东西并排搁着，屋里便多了一桩婚事。",
        对子.join("\n")
    )
}

// 第9回
pub fn 闹学堂() -> String {
    let mut 书桌 = vec!["四书", "砚台", "书匣"];
    let 飞出去 = 书桌.split_off(1);
    format!(
        "{}都飞了起来。\n{}倒还在桌上，只是没人顾得上念。",
        飞出去.join("、"),
        书桌[0]
    )
}

// 第10回
pub fn 诊脉() -> String {
    let 脉 = [
        ("左寸", "沉数"),
        ("左关", "沉伏"),
        ("右寸", "细而无力"),
        ("右关", "虚而无神"),
    ];
    let 方子 = 脉.map(|(部, 象)| format!("{部}{象}")).join("，");
    format!("张先生按了半日，才道，{方子}。\n隔着帐子，可卿听见自己的心事，一件件有了名字。")
}
