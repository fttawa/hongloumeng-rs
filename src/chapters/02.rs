// 第11回
pub fn 寿席() -> String {
    let mut 座次 = vec!["贾敬", "贾珍", "贾蓉"];
    let 寿星 = 座次.remove(0);
    format!(
        "给{寿星}做寿，{寿星}在城外炼丹。\n{}忙着劝酒，空出来的上首倒最清静。",
        座次.join("、")
    )
}

// 第12回
pub fn 风月宝鉴() -> String {
    enum 镜面 {
        正,
        反,
    }
    let 照 = |面| match 面 {
        镜面::反 => "骷髅",
        镜面::正 => "凤姐招手",
    };
    let 先看 = 照(镜面::反);
    let 再看 = 照(镜面::正);
    format!(
        "道人说只许看背面。贾瑞看见{先看}，忙翻过来，见{再看}。\n到家里人替他合眼，才算又把镜子翻了过去。"
    )
}

// 第13回
pub fn 协理宁国府() -> String {
    let mut 病根 = vec![
        "人口混杂",
        "事无专执",
        "滥支冒领",
        "苦乐不均",
        "有脸的不服管",
    ];
    let 条陈 = 病根
        .drain(..)
        .enumerate()
        .map(|(序, 事)| format!("{}、{事}", 序 + 1))
        .collect::<Vec<_>>();
    format!(
        "可卿一死，宁府乱作一团。凤姐只接过一面牌，便开出一张脉案。\n{}。",
        条陈.join("　")
    )
}

// 第14回
pub fn 点卯() -> String {
    let 迟到 = |回数: u32| 20 * 回数.min(3);
    format!(
        "凤姐掷下对牌，打{}板，革一个月银米。明日再误，{}板。后日，{}板。\n第二天，天还没亮，人就都齐了。",
        迟到(1),
        迟到(2),
        迟到(3)
    )
}

// 第15回
pub fn 铁槛寺() -> String {
    let mut 账 = std::collections::BTreeMap::new();
    账.insert("盘缠", 3000);
    let 人命 = 账
        .get("人命")
        .map_or("账上没有这一栏".to_owned(), i32::to_string);
    format!(
        "一封信拆了一门亲。盘缠，{}两。\n张金哥和守备之子呢？{人命}。",
        账["盘缠"]
    )
}

// 第16回
pub fn 两处消息() -> String {
    let 消息 = [Ok("元春封妃"), Err("秦钟咽气")];
    let (喜, 悲): (Vec<_>, Vec<_>) = 消息.into_iter().partition(Result::is_ok);
    format!(
        "外头传进来的是{}，家家道喜。\n宝玉听进去的却只有{}。",
        喜[0].unwrap(),
        悲[0].unwrap_err()
    )
}

// 第17回
pub fn 题额() -> String {
    let mut 匾 = String::from("泻玉");
    let 原题 = std::mem::replace(&mut 匾, "沁芳".into());
    format!(
        "众人听得见水，说是{原题}。宝玉闻得见花，改作{匾}。\n贾政捋了捋胡子，没把这两个字抹去。"
    )
}

// 第18回
pub fn 省亲() -> String {
    let mut 家书 = String::from("父亲，女儿回来了。");
    家书 = 家书.replace("父亲", "贾政").replace("女儿", "贵妃");
    format!("{家书}\n珠帘隔开两个人。隔开父女的，倒是这几个字。")
}

// 第19回
pub fn 小耗子() -> String {
    let mut 果子 = String::from("香芋");
    果子.pop();
    果子.push('玉');
    format!(
        "小耗子领命去偷香芋，偷来一位林家的{果子}。\n故事还差一个收尾，讲故事的人已经被黛玉按住了。"
    )
}

// 第20回
pub fn 咬舌() -> String {
    let 湘云 = |话: &str| 话.replacen('二', "爱", 1);
    format!(
        "湘云唤一声「{}」，黛玉就笑。\n湘云合掌，保佑她也得个这么说话的林姐夫。",
        湘云("二哥哥")
    )
}
