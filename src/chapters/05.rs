// 第41回
pub fn 梅花雪() -> String {
    let mut 花瓮 = Some("玄墓蟠香寺梅花上的雪");
    let 茶 = (1..=5).find_map(|年| if 年 == 5 { 花瓮.take() } else { None });
    format!(
        "黛玉猜是旧年雨水。妙玉嫌她俗。\n这一口茶，从{}落下，走了五年才到唇边。",
        茶.unwrap()
    )
}

// 第42回
pub fn 牙牌令() -> String {
    let 酒令 = ["良辰美景奈何天", "纱窗也没有红娘报"];
    let 书名 = 酒令.map(|句| {
        if 句.contains("红娘") {
            "西厢记"
        } else {
            "牡丹亭"
        }
    });
    format!(
        "昨天黛玉只顾行令。今天宝钗关起门来，一一报出书名。\n{}。两个人这才知道，原来彼此都偷读过。",
        书名.join("、")
    )
}

// 第43回
pub fn 两个寿辰() -> String {
    let 同日 = [("凤姐", Some("满堂宾客")), ("金钏", None)];
    let 席 = 同日.map(|(人, 客)| format!("{人}跟前，{}", 客.unwrap_or("只有井边焚香的宝玉")));
    format!(
        "{}。\n满府攒份子的钱，也买不回同一天过生日的另一个人了。",
        席.join("。")
    )
}

// 第44回
pub fn 平儿理妆() -> String {
    let mut 妆 = String::from("泪痕");
    妆.clear();
    妆.push_str("胭脂");
    format!(
        "宝玉端来水，一层擦去，一层匀上。镜里平儿两颊又有了{妆}。\n贾琏和凤姐的两场气，怎么都落在她一张脸上？"
    )
}

// 第45回
pub fn 秋窗() -> String {
    let 雨 = ["秋花惨淡", "秋草黄", "耿耿秋灯", "秋夜长"];
    let 秋 = 雨.concat().matches('秋').count();
    format!(
        "{}，{}。\n开头十四个字，落了{秋}个秋。窗上的雨还没停。",
        雨[..2].concat(),
        雨[2..].concat()
    )
}

// 第46回
pub fn 鸳鸯拒婚() -> String {
    let 说亲 = ["大老爷", "太太", "哥哥", "嫂子"];
    let 答应 = 说亲.contains(&"鸳鸯");
    format!(
        "{}，替她拿了四回主意。\n鸳鸯答应了么？{}。半绺头发已落在贾母跟前。",
        说亲.join("、"),
        if 答应 { "是" } else { "没有" }
    )
}

// 第47回
pub fn 赴约() -> String {
    let 路 = ["酒席", "城门", "苇塘"];
    let 去 = 路.join(" → ");
    let 回 = 路.into_iter().rev().collect::<Vec<_>>().join(" → ");
    format!("{去}。薛蟠跟着柳湘莲去赴约。\n{回}。回来时，薛蟠的脸连熟人也认不得了。")
}

// 第48回
pub fn 香菱学诗() -> String {
    let 稿 = [
        Err("措辞不雅"),
        Err("过于穿凿"),
        Ok("可是有了，难道这一首还不好？"),
    ];
    let (次, 句) = 稿
        .into_iter()
        .enumerate()
        .find_map(|(i, 稿)| 稿.ok().map(|句| (i + 1, 句)))
        .unwrap();
    format!(
        "第{次}首，香菱在梦里笑道，{句}\n夜里众人都睡了，香菱也睡了。只有那轮月亮还在替她改诗。"
    )
}

// 第49回
pub fn 芦雪烤鹿() -> String {
    let mut 鹿肉 = ["生"; 3];
    鹿肉.fill("熟");
    format!(
        "湘云拿铁叉子一翻，{}。\n鹿肉吃下去，雪地里这几位才肯腾出嘴来做诗。",
        鹿肉.join("了，") + "了"
    )
}

// 第50回
pub fn 联句() -> String {
    let mut 接龙 = String::from("一夜北风紧");
    for 句 in ["开门雪尚飘", "入泥怜洁白", "匝地惜琼瑶"] {
        接龙.push('，');
        接龙.push_str(句);
    }
    format!("{接龙}。\n凤姐只负责第一阵风，底下的雪，自有她们接着下。")
}
