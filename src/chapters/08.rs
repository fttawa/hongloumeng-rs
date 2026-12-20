// 第71回
pub fn 撞破() -> String {
    let 眼见 = Some(("司棋", "潘又安"));
    let mut 口中 = 眼见;
    let (她, 他) = 口中.take().unwrap();
    format!(
        "月亮照见{她}和{他}，鸳鸯也看见了。\n次日，传到别人耳朵里的有{}件。",
        口中.iter().count()
    )
}

// 第72回
pub fn 借当() -> String {
    let 现银: Option<u32> = None;
    let 主意 = 现银.map_or("请鸳鸯挪老太太的东西去典", |_| "开库支银");
    format!("贾琏把声音放低了些。{主意}。\n隔着一层帐子的凤姐醒了，照旧闭着眼。")
}

// 第73回
pub fn 两样失物() -> String {
    let mut 手里 = Some("累丝金凤");
    let 丢的 = 手里.replace("绣春囊").unwrap();
    format!(
        "迎春丢了{丢的}，不肯问一个人。\n傻大姐捡到{}，从此园里没有一个人能躲过盘问。",
        手里.unwrap()
    )
}

// 第74回
pub fn 抄检大观园() -> String {
    let mut 箱子 = vec!["簪环", "衣裳", "针线"];
    let 地上: Vec<_> = 箱子.drain(..).rev().collect();
    format!(
        "晴雯掀起箱底，{}滚了一地。\n诸位慢慢搜。箱子里还剩{}件。",
        地上.join("、"),
        箱子.len()
    )
}

// 第75回
pub fn 墙下() -> String {
    let 更深 = ["碰杯", "行令", "长叹", "碰杯"];
    let 酒席: Vec<_> = 更深.into_iter().take_while(|声| *声 != "长叹").collect();
    format!(
        "{}。墙下一声长叹。\n贾珍问了几遍谁在那里，后半席竟没一个人敢替那一声答话。",
        酒席.join("，")
    )
}

// 第76回
pub fn 凹晶联诗() -> String {
    let 湘云 = "寒塘渡鹤影";
    let mut 黛玉 = String::from("冷月葬花");
    if 湘云.ends_with('影') {
        黛玉.push('魂');
    }
    format!("{湘云}，{黛玉}。\n鹤已飞过去了。水上还留着两个人的影子。")
}

// 第77回
pub fn 临别() -> String {
    let mut 晴雯 = vec!["旧红绫袄", "两根指甲"];
    let mut 宝玉 = vec![];
    宝玉.append(&mut 晴雯);
    format!(
        "{}。宝玉把这几样藏在身上。\n从前怕人说他们私相传递，临了晴雯说，只管告诉人是我给的。",
        宝玉.join("，")
    )
}

// 第78回
pub fn 芙蓉诔() -> String {
    let 职司 = |谁| match 谁 {
        "晴雯" => Some("芙蓉花神"),
        _ => None,
    };
    let 称呼 = 职司("晴雯").unwrap();
    format!(
        "小丫头随口给晴雯派了个差使，{称呼}。\n宝玉当了真。祭文写得很长，芙蓉开了一水面，够她管的了。"
    )
}

// 第79回
pub fn 议亲() -> String {
    let 庚帖 = ["世交", "有官职", "家资饶富", "弓马娴熟"];
    let 见过 = 庚帖.contains(&"迎春点头");
    format!(
        "孙绍祖，{}。\n宝玉翻到末尾，{}",
        庚帖.join("，"),
        if 见过 {
            "妹妹同意了。"
        } else {
            "没见着妹妹说的一个字。"
        }
    )
}

// 第80回
pub fn 疗妒汤() -> String {
    let mut 梨 = std::iter::repeat("秋梨");
    let 一辈子 = 梨.by_ref().take(100 * 365).count();
    format!(
        "王道士笑嘻嘻开了张玩笑方。一天一只梨，且吃它一百年。\n宝玉问，吃过{一辈子}只呢？那时还跟谁争呢？"
    )
}
