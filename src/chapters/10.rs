// 第91回
pub fn 弱水() -> String {
    let mut 弱水 = 1..=3000;
    let 一瓢 = 弱水.next().unwrap();
    format!(
        "宝玉取了{一瓢}瓢，放过其余{}瓢。\n黛玉还要问，倘若这只瓢也漂走呢？",
        弱水.count()
    )
}

// 第92回
pub fn 母珠() -> String {
    let mut 盘子 = vec!["小珠"; 8];
    let mut 母珠 = vec!["母珠"];
    母珠.append(&mut 盘子);
    format!(
        "{}颗小珠子滚到母珠身旁，盘子里一颗散的也没有。\n贾政看了半日。若是一家子也能这样收拢就好了。",
        母珠.len() - 1
    )
}

// 第93回
pub fn 匿名帖() -> String {
    let 帖 = (None::<&str>, Some("贾芹"));
    let [署名, 点名] = [帖.0, 帖.1].map(|名| 名.unwrap_or("无名氏"));
    format!(
        "水月庵的事写在帖子上。落款是{署名}，被点名的是{点名}。\n找不到写字的，先把认得的那个人叫来。"
    )
}

// 第94回
pub fn 海棠与玉() -> String {
    let 旧景 = (None, Some("通灵宝玉"));
    let 今日 = (Some("海棠花"), None);
    let 变化 = |(花, 玉)| match (花, 玉) {
        (None, Some(物)) => format!("树是枯的，颈上有{物}"),
        (Some(花), None) => format!("枯枝上竟开了{花}，颈上却空了"),
        _ => String::from("寻常日子"),
    };
    format!("从前，{}。\n冬日一场宴席，{}。", 变化(旧景), 变化(今日))
}

// 第95回
pub fn 以假混真() -> String {
    let 赏银 = 10_000;
    let 送来 = Some("仿的");
    let 认得 = 送来.filter(|玉| *玉 == "原来的");
    format!(
        "门口贴出赏银{赏银}两，果然有人来送玉。\n众人看见一块。宝玉看见{}块。",
        认得.iter().count()
    )
}

// 第96回
pub fn 走漏() -> String {
    let 知情人 = ["贾母", "王夫人", "凤姐", "傻大姐"];
    let 泄密 = 知情人
        .iter()
        .find(|人| !["贾母", "王夫人", "凤姐"].contains(人))
        .unwrap();
    format!(
        "该嘱咐的都嘱咐了，单漏了{泄密}。\n宝二爷要娶宝姑娘。她只说了一遍，黛玉却听得字字分明。"
    )
}

// 第97回
pub fn 焚稿() -> String {
    struct 诗稿(String);
    fn 火盆(纸: 诗稿) -> usize {
        纸.0.lines().count()
    }
    let 旧帕 = 诗稿(String::from("眼空蓄泪泪空垂\n暗洒闲抛却为谁"));
    let 行数 = 火盆(旧帕);
    format!("紫鹃伸手来抢。已经迟了。\n绢上这{行数}行诗先卷了边，那边的喜乐才吹起来。")
}

// 第98回
pub fn 未竟() -> String {
    let 遗言 = [Some("宝玉"), Some("宝玉"), Some("你好"), None];
    let 听见: Vec<_> = 遗言.into_iter().map_while(|字| 字).collect();
    format!(
        "{}……\n紫鹃俯下身去。再往下，听见的是别人家的锣鼓。",
        听见.join("，")
    )
}

// 第99回
pub fn 门上() -> String {
    let 公事 = ["来帖", "呈文", "银子"];
    let (递进去, 留下) = 公事.split_at(2);
    format!(
        "贾政案头是{}，李十儿门上是{}。\n隔一扇门，里头做清官，外头做生意。",
        递进去.join("、"),
        留下[0]
    )
}

// 第100回
pub fn 远嫁() -> String {
    let 姊妹 = ["元春", "迎春", "探春", "惜春"];
    let 在家 = &姊妹[3..];
    format!(
        "{}。宝玉依着排行往下数。\n等探春再一走，家里便只剩一个{}。",
        姊妹.join("、"),
        在家[0]
    )
}
