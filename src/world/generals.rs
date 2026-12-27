//! 百年戦争の将軍の登場・捕縛と、配下の部隊への指揮。

use super::*;

pub const COMMAND_LIMIT: usize = 12;
const SKILL_SECONDS: f32 = 30.0;

#[derive(Clone, Copy)]
pub enum Doctrine {
    Advance,
    Guard,
    Raid,
    Siege,
}

impl Doctrine {
    pub fn name(self) -> &'static str {
        match self {
            Self::Advance => t!("前進", "Advance", "推进"),
            Self::Guard => t!("防衛", "Defense", "防守"),
            Self::Raid => t!("遊撃", "Raiding", "游击"),
            Self::Siege => t!("攻城", "Siege", "攻城"),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Advance => t!(
                "将軍を中心に前線を押し上げ、近くの敵兵を攻撃する。",
                "Advances the line around the general and engages nearby enemy troops.",
                "以将军为中心推进战线，攻击附近敌军。"
            ),
            Self::Guard => t!(
                "将軍のそばで迎撃し、離れた敵は深追いしない。",
                "Intercepts threats near the general and breaks off distant pursuits.",
                "在将军附近拦截敌军，避免远距离追击。"
            ),
            Self::Raid => t!(
                "将軍の周辺を広く動き、敵の村や手薄な部隊を狙う。",
                "Ranges farther from the general to strike enemy villages and vulnerable troops.",
                "在将军周边机动，袭击敌方村庄和薄弱部队。"
            ),
            Self::Siege => t!(
                "将軍の近くにある敵の街や要塞を優先する。",
                "Prioritizes enemy towns and forts near the general.",
                "优先攻击将军附近的敌方城镇与要塞。"
            ),
        }
    }

    fn radius(self) -> f32 {
        match self {
            Self::Guard => 8.0,
            Self::Advance => 18.0,
            Self::Raid | Self::Siege => 26.0,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Effect {
    Attack(u8),
    Defense(u8),
    Speed(u8),
    Range(u8),
    Siege(u8),
    Volley(u8),
}

#[derive(Clone, Copy)]
pub struct Skill {
    names: [&'static str; 3],
    pub timed: bool,
    effect: Effect,
}

impl Skill {
    pub fn name(self) -> &'static str {
        t!(self.names[0], self.names[1], self.names[2])
    }

    pub fn description(self) -> String {
        let effect = match self.effect {
            Effect::Attack(n) => tf!("攻撃力 +{}%", "Attack +{}%", "攻击力 +{}%", n),
            Effect::Defense(n) => tf!("被ダメージ −{}%", "Damage taken −{}%", "受到伤害 −{}%", n),
            Effect::Speed(n) => tf!("移動速度 +{}%", "Move speed +{}%", "移动速度 +{}%", n),
            Effect::Range(n) => tf!("射撃射程 +{}%", "Ranged reach +{}%", "远程射程 +{}%", n),
            Effect::Siege(n) => tf!(
                "対建物攻撃 +{}%",
                "Damage to buildings +{}%",
                "对建筑伤害 +{}%",
                n
            ),
            Effect::Volley(n) => tf!("攻撃速度 +{}%", "Attack rate +{}%", "攻击速度 +{}%", n),
        };
        if self.timed {
            tf!(
                "1対局に1回・{}秒間　{}",
                "Once per game for {} s · {}",
                "每局一次，持续{}秒 · {}",
                SKILL_SECONDS,
                effect
            )
        } else {
            tf!("常時　{}", "Passive · {}", "常驻 · {}", effect)
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct CommandBonus {
    pub attack: f32,
    pub defense: f32,
    pub speed: f32,
    pub range: f32,
    pub siege: f32,
    pub volley: f32,
}

impl CommandBonus {
    const NONE: Self = Self {
        attack: 1.0,
        defense: 1.0,
        speed: 1.0,
        range: 1.0,
        siege: 1.0,
        volley: 1.0,
    };
}

pub struct GeneralDef {
    pub name: &'static str,
    /// 国・活躍した年代（表示用）
    pub era: &'static str,
    pub nation: usize,
    /// 戦場に現れる年
    pub from_ad: i32,
    /// 史実の没年（この年を越えて生きることはない）
    pub death_ad: i32,
    /// 兵種（UNIT_DEFS の番号）
    pub ut: u8,
    /// 能力
    pub power: f32,
    /// 身代金（金貨。0なら身代金では解放されない）
    pub ransom: f32,
    pub doctrine: Doctrine,
    pub skill: Skill,
    /// 現れる街（TOWNS の名前。自国のものでなければ都）
    pub town: &'static str,
    pub desc: &'static str,
}

macro_rules! hd {
    ($n:expr, $e:expr, $nat:ident, $f:expr, $d:expr, $u:expr, $p:expr, $r:expr, $t:expr, $desc:expr,
        $doctrine:ident, [$ja:expr, $en:expr, $zh:expr], $effect:expr, $timed:expr) => {
        GeneralDef {
            name: $n,
            era: $e,
            nation: $nat,
            from_ad: $f,
            death_ad: $d,
            ut: $u,
            power: $p,
            ransom: $r,
            town: $t,
            desc: $desc,
            doctrine: Doctrine::$doctrine,
            skill: Skill {
                names: [$ja, $en, $zh],
                effect: $effect,
                timed: $timed,
            },
        }
    };
}

/// ジャンヌ・ダルク（身代金を取れない）
pub const JOAN: usize = 13;

// IDs remain stable for save files, the portrait atlas and the Joan of Arc event.
#[rustfmt::skip]
pub const GENERALS: &[GeneralDef] = &[
    // ---- イングランド
    hd!("エドワード3世", "イングランド王・1337〜1377年", ENGLAND, 1338, 1377, UT_KNIGHT_E, 3.0, 1200.0, "ロンドン", "フランス王位を求めて百年戦争を始めた王。クレシーで大勝し、カレーを囲んだ", Advance, ["クレシーの王旗", "Royal Standard of Crécy", "克雷西王旗"], Effect::Volley(25), true),
    hd!("エドワード黒太子", "イングランド・1346〜1376年", ENGLAND, 1346, 1376, UT_KNIGHT_E, 3.6, 900.0, "ボルドー", "十六歳でクレシーに戦い、ポワティエでフランス王ジャン2世を捕らえた。黒い鎧の王太子", Raid, ["黒太子の騎行", "Ride of the Black Prince", "黑太子骑行"], Effect::Speed(28), true),
    hd!("ランカスター公ヘンリー", "イングランド・1345〜1361年", ENGLAND, 1345, 1361, UT_KNIGHT_E, 3.0, 700.0, "ボルドー", "ヘンリー・オブ・グロスモント。ガスコーニュとブルターニュで勝ち続けた名将。黒死病に倒れた", Advance, ["ガスコーニュの先陣", "Gascon Vanguard", "加斯科涅先锋"], Effect::Attack(14), false),
    hd!("ジョン・シャンドス", "イングランド・1346〜1370年", ENGLAND, 1346, 1370, UT_KNIGHT_E, 2.8, 450.0, "ボルドー", "黒太子の右腕。オーレーでデュ・ゲクランを捕らえ、リュサックの橋で討たれた", Guard, ["オーレーの堅陣", "Line at Auray", "欧赖坚阵"], Effect::Defense(16), false),
    hd!("ロバート・ノールズ", "イングランド・1351〜1407年", ENGLAND, 1351, 1407, UT_MOUNTED_ARCHER, 2.6, 350.0, "ブレスト", "傭兵隊長から身を起こし、騎行でパリの城門まで迫った", Raid, ["街道の疾駆", "Roadside Raiders", "大道突袭"], Effect::Speed(18), false),
    hd!("ジョン・オブ・ゴーント", "イングランド・1369〜1399年", ENGLAND, 1369, 1399, UT_KNIGHT_E, 2.6, 800.0, "ボルドー", "エドワード3世の子、ランカスター公。カレーからボルドーへの大騎行を率いた", Raid, ["ランカスターの長駆", "Lancastrian Long March", "兰开斯特远征"], Effect::Speed(14), false),
    hd!("ヘンリー・パーシー（ホットスパー）", "イングランド・1385〜1403年", ENGLAND, 1385, 1403, UT_KNIGHT_E, 2.8, 450.0, "ニューカッスル", "スコットランドとの境を守った北の猛将。オッターバーンで捕らえられ、王に背いて討たれた", Advance, ["北境の突進", "Charge of the Marches", "北境冲锋"], Effect::Attack(17), false),
    hd!("ヘンリー5世", "イングランド王・1413〜1422年", ENGLAND, 1415, 1422, UT_KNIGHT_E, 4.0, 1500.0, "サウサンプトン", "アジャンクールで大勝し、ノルマンディーを征し、トロワ条約でフランス王の後継者となった", Guard, ["アジャンクールの陣", "Agincourt Line", "阿金库尔战阵"], Effect::Defense(30), true),
    hd!("ベッドフォード公ジョン", "イングランド・1422〜1435年", ENGLAND, 1422, 1435, UT_KNIGHT_E, 3.0, 900.0, "ルーアン", "幼いヘンリー6世に代わってフランスを治めた摂政。ヴェルヌイユで勝った", Guard, ["摂政の守備隊", "Regent’s Garrison", "摄政守军"], Effect::Defense(13), false),
    hd!("ソールズベリー伯トマス・モンタギュー", "イングランド・1415〜1428年", ENGLAND, 1415, 1428, UT_KNIGHT_E, 3.0, 500.0, "ルーアン", "攻城の名手。オルレアンの包囲のさなか、砲弾に倒れた", Siege, ["包囲陣の号令", "Siege Marshal’s Orders", "围城号令"], Effect::Siege(24), false),
    hd!("ジョン・タルボット", "イングランド・1427〜1453年", ENGLAND, 1427, 1453, UT_KNIGHT_E, 3.4, 600.0, "ルーアン", "「イングランドのアキレス」。パテーで捕らえられ、八十に近くしてカスティヨンで討たれた", Advance, ["アキレスの進軍", "March of Achilles", "阿喀琉斯进军"], Effect::Attack(32), true),
    hd!("ジョン・ファストルフ", "イングランド・1415〜1459年", ENGLAND, 1415, 1459, UT_LONGBOW, 2.6, 400.0, "ルーアン", "ニシンの戦いで補給の荷車を守り抜いた老練の騎士", Guard, ["荷車の防陣", "Wagon Defense", "车阵防御"], Effect::Range(15), false),
    // ---- フランス
    hd!("フィリップ6世", "フランス王・1337〜1350年", FRANCE, 1337, 1350, UT_KNIGHT_F, 2.6, 1500.0, "パリ", "ヴァロワ朝の初代の王。ギュイエンヌを没収して戦を始め、クレシーで敗れた", Guard, ["ヴァロワの盾", "Shield of Valois", "瓦卢瓦之盾"], Effect::Defense(15), false),
    hd!("ジャンヌ・ダルク", "フランス・1429〜1431年", FRANCE, 1429, 1431, UT_KNIGHT_F, 3.5, 0.0, "ヴォークルール", "神の声を聞いたロレーヌの乙女。オルレアンを解放し、王をランスで戴冠させた。身代金では救えない", Advance, ["オルレアンの旗", "Standard of Orléans", "奥尔良旗帜"], Effect::Attack(35), true),
    hd!("ジャン2世", "フランス王・1350〜1364年", FRANCE, 1350, 1364, UT_KNIGHT_F, 2.8, 1500.0, "パリ", "善良王。ポワティエで黒太子に捕らえられ、三百万エキュの身代金を求められた", Guard, ["王の近衛", "King’s Retinue", "国王近卫"], Effect::Defense(18), false),
    hd!("ベルトラン・デュ・ゲクラン", "フランス・1357〜1380年", FRANCE, 1357, 1380, UT_KNIGHT_F, 3.6, 600.0, "レンヌ", "ブルターニュの小貴族から大元帥へ。会戦を避けて城を一つずつ取り返した", Siege, ["城塞の奪回", "Fortress Reclaimed", "夺回城堡"], Effect::Siege(22), false),
    hd!("オリヴィエ・ド・クリッソン", "フランス・1370〜1407年", FRANCE, 1370, 1407, UT_KNIGHT_F, 3.0, 500.0, "ナント", "「屠殺者」の異名を持つブルターニュの大元帥。デュ・ゲクランの後を継いだ", Advance, ["ブルターニュの鉄腕", "Iron Hand of Brittany", "布列塔尼铁腕"], Effect::Attack(16), false),
    hd!("ジャン・ド・ヴィエンヌ", "フランス・1373〜1396年", FRANCE, 1373, 1396, UT_CROSSBOW, 2.6, 400.0, "アルフルール", "フランスの提督。ガレー船でイングランドの海岸を襲い、ニコポリスで斃れた", Raid, ["沿岸の奇襲", "Coastal Sortie", "海岸奇袭"], Effect::Range(18), false),
    hd!("ブーシコー", "フランス・1391〜1421年", FRANCE, 1391, 1421, UT_KNIGHT_F, 2.8, 500.0, "パリ", "騎士道の鑑と讃えられた元帥。アジャンクールで捕らえられ、イングランドで世を去った", Advance, ["元帥の模範", "Marshal’s Example", "元帅的表率"], Effect::Volley(16), false),
    hd!("バカン伯ジョン・ステュアート", "フランス（スコットランド人）・1419〜1424年", FRANCE, 1419, 1424, UT_SCOTS, 3.0, 400.0, "トゥール", "スコットランド軍を率いてフランスに渡り、ボージェで勝って大元帥となった。ヴェルヌイユで斃れた", Guard, ["ボージェの槍兵", "Spears of Baugé", "博热枪阵"], Effect::Defense(17), false),
    hd!("ラ・イール", "フランス・1418〜1443年", FRANCE, 1418, 1443, UT_KNIGHT_F, 3.0, 400.0, "オルレアン", "「怒り」の名を持つ荒武者。ジャンヌとともにオルレアンとパテーで戦った", Advance, ["ラ・イールの猛攻", "La Hire’s Fury", "拉伊尔猛攻"], Effect::Volley(24), false),
    hd!("ジャン・ド・デュノワ", "フランス・1427〜1468年", FRANCE, 1427, 1468, UT_KNIGHT_F, 3.2, 600.0, "オルレアン", "オルレアンの私生児。オルレアンを守り抜き、ノルマンディーとギュイエンヌを取り戻した", Guard, ["ロワールの守り", "Defense of the Loire", "卢瓦尔防线"], Effect::Defense(19), false),
    hd!("アルテュール・ド・リッシュモン", "フランス・1425〜1458年", FRANCE, 1425, 1458, UT_KNIGHT_F, 3.2, 700.0, "ナント", "ブルターニュ公の弟、大元帥。パリを取り返し、フォルミニーで勝ちを決めた", Siege, ["大元帥の攻勢", "Constable’s Offensive", "大元帅攻势"], Effect::Siege(20), false),
    hd!("ジャン・ポトン・ド・ザントライユ", "フランス・1418〜1461年", FRANCE, 1418, 1461, UT_KNIGHT_F, 2.8, 350.0, "ブールジュ", "ラ・イールの戦友。パテーでタルボットを捕らえた", Raid, ["パテーの追撃", "Pursuit at Patay", "帕泰追击"], Effect::Speed(17), false),
    hd!("ジャン・ビュロー", "フランス・1436〜1463年", FRANCE, 1436, 1463, UT_ROYAL_GUNS, 3.0, 400.0, "パリ", "王の砲兵長官。弟ガスパールとともに大砲でノルマンディーの城を次々と落とし、カスティヨンで勝った", Siege, ["カスティヨンの砲列", "Battery of Castillon", "卡斯蒂永炮阵"], Effect::Siege(45), true),
];

/// 捕らえられた将軍
#[derive(Clone, Debug)]
pub struct Captive {
    pub general: usize,
    /// 捕らえた国
    pub captor: usize,
    /// 捕らえた年（経過年）
    pub since: f32,
    /// 次に身代金を求める年（経過年。AI の催促）
    pub next_ask: f32,
}

impl World {
    pub fn general_unit(&self, id: usize) -> Option<Handle> {
        self.units
            .iter()
            .position(|u| u.alive && u.general as usize == id)
            .map(|i| self.uh(i))
    }

    pub fn command_size(&self, id: usize) -> usize {
        self.units
            .iter()
            .filter(|u| u.alive && u.commander as usize == id)
            .count()
    }

    pub fn can_assign_production(&self, nation: usize, bh: Handle) -> bool {
        self.bld(bh).is_some_and(|b| {
            b.nation as usize == nation
                && self.trainable_at(b).iter().any(|&(ut, _)| {
                    let kind = udef(ut).class;
                    kind.military() && !kind.naval()
                })
        })
    }

    pub fn assign_production(&mut self, nation: usize, bh: Handle, general: Option<usize>) -> bool {
        if self.game_over.is_some() || !self.can_assign_production(nation, bh) {
            return false;
        }
        if let Some(id) = general {
            if GENERALS.get(id).is_none_or(|d| d.nation != nation) || !self.general_on_field(id) {
                return false;
            }
        }
        let b = self.bld_mut(bh).unwrap();
        b.commander = general.map_or(NONE, |id| id as u8);
        true
    }

    pub fn reinforcement_waiting(&self, b: &Building) -> bool {
        b.commander != NONE
            && b.queue.front().is_some_and(|&ut| {
                let def = udef(ut);
                def.class.military()
                    && !def.class.naval()
                    && b.queue_t >= def.time
                    && self.command_size(b.commander as usize) >= COMMAND_LIMIT
            })
    }

    pub(super) fn can_command(u: &Unit) -> bool {
        u.alive && u.kind.military() && !u.kind.naval() && !u.divine && u.general == NONE
    }

    pub fn delegation_count(&self, id: usize, hs: &[Handle]) -> usize {
        let Some(d) = GENERALS.get(id) else { return 0 };
        hs.iter()
            .filter(|&&h| {
                self.unit(h).is_some_and(|u| {
                    Self::can_command(u)
                        && u.nation as usize == d.nation
                        && u.commander as usize != id
                })
            })
            .count()
    }

    pub fn delegate(&mut self, nation: usize, id: usize, hs: &[Handle]) -> usize {
        if self.game_over.is_some()
            || GENERALS.get(id).is_none_or(|d| d.nation != nation)
            || !self.general_on_field(id)
        {
            return 0;
        }
        let mut slots = COMMAND_LIMIT.saturating_sub(self.command_size(id));
        let before = slots;
        for &h in hs {
            if slots == 0 {
                break;
            }
            if let Some(u) = self.unit_mut(h).filter(|u| {
                Self::can_command(u) && u.nation as usize == nation && u.commander as usize != id
            }) {
                Self::change_command(u, id as u8);
                slots -= 1;
            }
        }
        before - slots
    }

    pub fn recall_command(&mut self, nation: usize, hs: &[Handle]) -> usize {
        let mut count = 0;
        for &h in hs {
            if let Some(u) = self
                .unit_mut(h)
                .filter(|u| u.nation as usize == nation && u.commander != NONE)
            {
                Self::change_command(u, NONE);
                count += 1;
            }
        }
        count
    }

    fn change_command(u: &mut Unit, commander: u8) {
        u.commander = commander;
        // 船に向かう命令は渡海が終わるまで生かす。
        if u.aboard.is_none() && !matches!(u.order, Order::Board(_) | Order::Ferry(..)) {
            u.order = Order::Idle;
            u.resume = None;
            u.reset_nav();
        }
    }

    pub(super) fn release_command(&mut self, id: u8) {
        for u in self
            .units
            .iter_mut()
            .filter(|u| u.alive && u.commander == id)
        {
            Self::change_command(u, NONE);
        }
        for b in self.blds.iter_mut().filter(|b| b.commander == id) {
            b.commander = NONE;
        }
    }

    pub fn skill_used(&self, id: usize) -> bool {
        self.skill_until[id].is_some()
    }

    pub fn skill_remaining(&self, id: usize) -> f32 {
        (self.skill_until[id].unwrap_or(0.0) - self.time).max(0.0)
    }

    pub fn can_activate_skill(&self, nation: usize, id: usize) -> bool {
        self.game_over.is_none()
            && GENERALS.get(id).is_some_and(|d| {
                d.nation == nation
                    && d.skill.timed
                    && !self.skill_used(id)
                    && self
                        .general_unit(id)
                        .is_some_and(|h| self.unit(h).is_some_and(Unit::on_map))
                    && self
                        .units
                        .iter()
                        .any(|u| u.on_map() && u.commander as usize == id)
            })
    }

    pub fn activate_skill(&mut self, nation: usize, id: usize) -> bool {
        if !self.can_activate_skill(nation, id) {
            return false;
        }
        self.skill_until[id] = Some(self.time + SKILL_SECONDS);
        if nation == self.player
            || self.skill_notice.is_none_or(|(previous, at)| {
                GENERALS[previous].nation != self.player || self.time - at >= 4.0
            })
        {
            self.skill_notice = Some((id, self.time));
        }
        let d = &GENERALS[id];
        if nation == self.player {
            self.push_msg(
                tf!(
                    "{}が「{}」を発動",
                    "{} invoked {}",
                    "{}发动了「{}」",
                    tx(d.name),
                    d.skill.name()
                ),
                [1.0, 0.85, 0.5],
            );
        }
        true
    }

    pub(super) fn command_bonus(&self, u: &Unit) -> CommandBonus {
        let mut bonus = CommandBonus::NONE;
        let id = u.commander as usize;
        if let Some(d) = GENERALS
            .get(id)
            .filter(|d| !d.skill.timed || self.skill_remaining(id) > 0.0)
        {
            match d.skill.effect {
                Effect::Attack(n) => bonus.attack += f32::from(n) / 100.0,
                Effect::Defense(n) => bonus.defense -= f32::from(n) / 100.0,
                Effect::Speed(n) => bonus.speed += f32::from(n) / 100.0,
                Effect::Range(n) => bonus.range += f32::from(n) / 100.0,
                Effect::Siege(n) => bonus.siege += f32::from(n) / 100.0,
                Effect::Volley(n) => bonus.volley += f32::from(n) / 100.0,
            }
        }
        bonus
    }

    pub(crate) fn recruit_ai_commands(&mut self, nation: usize) {
        let mut remaining = self
            .units
            .iter()
            .filter(|u| Self::can_command(u) && u.nation as usize == nation)
            .count()
            / 4;
        remaining = remaining.saturating_sub(
            self.units
                .iter()
                .filter(|u| u.alive && u.nation as usize == nation && u.commander != NONE)
                .count(),
        );
        for (id, d) in GENERALS
            .iter()
            .enumerate()
            .filter(|(_, d)| d.nation == nation)
        {
            if remaining == 0 {
                break;
            }
            let Some(leader) = self
                .general_unit(id)
                .and_then(|h| self.unit(h))
                .filter(|u| u.on_map())
            else {
                continue;
            };
            let pos = leader.pos;
            let slots = 5usize.saturating_sub(self.command_size(id)).min(remaining);
            let recruits: Vec<_> = self
                .units
                .iter()
                .enumerate()
                .filter(|(_, u)| {
                    u.nation as usize == d.nation
                        && u.on_map()
                        && Self::can_command(u)
                        && u.commander == NONE
                        && u.pos.dist(pos) < 12.0
                        && self.same_land(u.pos, pos)
                })
                .take(slots)
                .map(|(i, _)| self.uh(i))
                .collect();
            remaining -= self.delegate(nation, id, &recruits);
        }
    }

    pub(super) fn update_commands(&mut self) {
        let mut leaders = [None; GENERALS.len()];
        for u in self
            .units
            .iter()
            .filter(|u| u.on_map() && u.general != NONE)
        {
            leaders[u.general as usize] = Some(u.pos);
        }
        for i in 0..self.units.len() {
            let u = &self.units[i];
            let id = u.commander as usize;
            let Some(anchor) = leaders.get(id).copied().flatten() else {
                continue;
            };
            if !u.on_map() || matches!(u.order, Order::Board(_) | Order::Ferry(..)) {
                continue;
            }
            let d = &GENERALS[id];
            let nearby =
                self.nearest_command_enemy(d.nation, u.pos, u.kind.sight(), anchor, d.doctrine);
            self.issue_general_order(i, anchor, nearby);
            if d.skill.timed && !self.skill_used(id) && (d.nation != self.player || self.ai_player)
            {
                let u = &self.units[i];
                let engaged = match u.order {
                    Order::Attack(Target::Unit(enemy))
                        if !matches!(d.skill.effect, Effect::Siege(_)) =>
                    {
                        self.unit(enemy).is_some_and(|e| e.kind.military())
                    }
                    Order::Attack(Target::Bld(b)) => self
                        .bld(b)
                        .is_some_and(|b| b.dist_to_footprint(u.pos) <= u.def().range + 1.0),
                    _ => false,
                };
                if engaged {
                    self.activate_skill(d.nation, id);
                }
            }
        }
    }

    fn nearest_command_enemy(
        &self,
        nation: usize,
        pos: V2,
        sight: f32,
        anchor: V2,
        doctrine: Doctrine,
    ) -> Option<Handle> {
        self.find_enemy_unit(nation, pos, sight, |enemy, distance| {
            if enemy.kind.naval()
                || !self.same_land(enemy.pos, pos)
                || enemy.pos.dist(anchor) > doctrine.radius()
            {
                return None;
            }
            let priority = match doctrine {
                Doctrine::Raid => (enemy.hp / enemy.max_hp()).clamp(0.0, 1.0) * 4.0,
                _ if !enemy.kind.military() => 2.0,
                _ => 0.0,
            };
            Some(distance + priority)
        })
        .map(|i| self.uh(i))
    }

    fn issue_general_order(&mut self, i: usize, anchor: V2, nearby: Option<Handle>) {
        let u = &self.units[i];
        let d = &GENERALS[u.commander as usize];
        let within = u.pos.dist(anchor) <= d.doctrine.radius() && self.same_land(u.pos, anchor);
        let building = if within && !matches!(d.doctrine, Doctrine::Guard) {
            self.blds
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.alive
                        && self.at_war(d.nation, b.nation as usize)
                        && b.center().dist(anchor) <= d.doctrine.radius()
                        && self.same_land(u.pos, b.center())
                        && match d.doctrine {
                            Doctrine::Raid => {
                                b.kind == BKind::Village && u.pos.dist(b.center()) <= 12.0
                            }
                            Doctrine::Siege => {
                                matches!(b.kind, BKind::Fort | BKind::Capital | BKind::Town)
                                    && (matches!(b.kind, BKind::Capital | BKind::Town)
                                        || u.pos.dist(b.center()) <= u.kind.sight())
                            }
                            _ => {
                                matches!(b.kind, BKind::Capital | BKind::Town)
                                    || b.dist_to_footprint(u.pos) <= u.kind.sight()
                            }
                        }
                })
                .min_by(|(_, a), (_, b)| u.pos.dist(a.center()).total_cmp(&u.pos.dist(b.center())))
                .map(|(bi, _)| Target::Bld(self.bh(bi)))
        } else {
            None
        };
        let troop = within.then_some(nearby).flatten().map(Target::Unit);
        let target = match d.doctrine {
            Doctrine::Raid => building.or(troop),
            // 包囲中も至近距離の敵兵を迎撃する。
            _ => troop.or(building),
        };
        let order = if let Some(t) = target {
            Order::Attack(t)
        } else if u.pos.dist(anchor) > 5.0 {
            if !self.same_land(u.pos, anchor) {
                if !self.has_ships(d.nation) {
                    return;
                }
                Order::Ferry(anchor, true)
            } else {
                Order::Move(anchor)
            }
        } else {
            Order::Idle
        };
        let u = &mut self.units[i];
        let same = matches!((u.order, order), (Order::Move(a), Order::Move(b)) if a.dist(b) < 2.0);
        if !same && u.order != order {
            u.order = order;
            u.resume = None;
            u.reset_nav();
        }
    }

    /// その将軍がいま地上にいるか
    pub fn general_on_field(&self, h: usize) -> bool {
        self.general_unit(h).is_some()
    }

    /// 将軍の状態（地上・捕虜・まだ現れない・世を去った）
    pub fn general_status(&self, h: usize) -> &'static str {
        let ad = self.year_ad();
        let d = &GENERALS[h];
        if self.general_on_field(h) {
            t!("戦場に", "in the field", "在战场")
        } else if self.captives.iter().any(|c| c.general == h) {
            t!("捕虜", "captive", "被俘")
        } else if ad < d.from_ad {
            t!("まだ現れない", "not yet", "尚未登场")
        } else {
            t!("世を去った", "gone", "已离世")
        }
    }

    /// 将軍を地上に出す（現れる街、なければ都）
    fn spawn_general(&mut self, h: usize, power_mul: f32) -> bool {
        let d = &GENERALS[h];
        let n = d.nation;
        if !self.nations[n].alive || self.general_on_field(h) {
            return false;
        }
        let home = TOWNS
            .iter()
            .position(|t| t.name == d.town)
            .and_then(|t| self.town_bld(t))
            .filter(|&bi| self.blds[bi].nation as usize == n);
        let bi = match home {
            Some(bi) => bi,
            None => match self.nations[n]
                .capital
                .and_then(|c| self.bld(c).map(|_| c.idx as usize))
            {
                Some(bi) => bi,
                None => return false,
            },
        };
        let bh = self.bh(bi);
        let Some(sp) = self.spawn_point(bh) else {
            return false;
        };
        let pw = (d.power * power_mul).max(1.0);
        let uh = self.spawn_unit(n, d.ut, sp, pw);
        self.unit_mut(uh).unwrap().general = h as u8;
        true
    }

    /// 毎年：史実の年に将軍が現れ、没年が来れば世を去る。捕虜の身代金を AI が求める
    pub(super) fn yearly_generals(&mut self) {
        let ad = self.year_ad();
        if ad == self.general_year {
            return;
        }
        self.general_year = ad;
        let p = self.player;
        for h in 0..GENERALS.len() {
            let d = &GENERALS[h];
            // 没年：戦場にいても捕虜でも世を去る
            if ad >= d.death_ad && ad < d.death_ad + 1 {
                let mut gone = false;
                for i in 0..self.units.len() {
                    if self.units[i].alive && self.units[i].general as usize == h {
                        self.kill_unit(i);
                        gone = true;
                    }
                }
                if let Some(k) = self.captives.iter().position(|c| c.general == h) {
                    self.captives.remove(k);
                    gone = true;
                }
                if gone {
                    let t = if h == JOAN {
                        t!("ジャンヌ・ダルクはコンピエーニュで捕らえられ、ルーアンで異端として火刑に処された（1431年）", "Joan of Arc was captured at Compiègne and burned as a heretic at Rouen (1431)", "贞德在贡比涅被俘，以异端之名在鲁昂被处以火刑（1431年）").to_string()
                    } else {
                        tf!(
                            "{}が世を去った（{}年）",
                            "{} has died ({})",
                            "{}去世了（{}年）",
                            tx(d.name),
                            d.death_ad
                        )
                    };
                    self.push_msg(t.clone(), [0.85, 0.8, 0.95]);
                    if d.nation == p || h == JOAN {
                        self.queue_banner(Banner {
                            title: tx(d.name).to_string(),
                            text: t,
                            t: 6.0,
                        });
                    }
                }
            }
            // 登場
            if ad == d.from_ad
                && ad < d.death_ad
                && !self.captives.iter().any(|c| c.general == h)
                && self.spawn_general(h, 1.0)
            {
                let t = tf!(
                    "将軍・{}が{}に現れた",
                    "The general {} has come to the side of {}",
                    "将军{}投效{}",
                    tx(d.name),
                    tx(self.nations[d.nation].name)
                );
                self.push_msg(t.clone(), [1.0, 0.88, 0.5]);
                if d.nation == p || h == JOAN {
                    self.queue_banner(Banner {
                        title: tf!("将軍・{}", "General {}", "将军·{}", tx(d.name)),
                        text: format!("{}\n{}", tx(d.desc), t),
                        t: 7.0,
                    });
                }
            }
        }
        // AI が捕らえた将軍の身代金を求める
        let years = self.years;
        let snapshot: Vec<Captive> = self.captives.clone();
        for c in snapshot {
            let Some(k) = self.captives.iter().position(|x| x.general == c.general) else {
                continue;
            };
            if years < c.next_ask {
                continue;
            }
            let owner = GENERALS[c.general].nation;
            if c.captor == p && !self.ai_player {
                continue;
            }
            self.captives[k].next_ask = years + 4.0;
            let amount = self.ransom_price(c.general);
            if owner == p && !self.ai_player {
                if !self
                    .peace_asks
                    .iter()
                    .any(|q| q.ransom.map_or(false, |r| r.0 == c.general))
                {
                    let why = tf!(
                        "{}の身代金",
                        "ransom for {}",
                        "{}的赎金",
                        tx(GENERALS[c.general].name)
                    );
                    let t = tf!(
                        "{0}が{2}の身代金として金貨{1:.0}を求めてきた",
                        "{0} demands {1:.0} gold as ransom for {2}",
                        "{0}索要金币{1:.0}作为{2}的赎金",
                        tx(self.nations[c.captor].name),
                        amount,
                        tx(GENERALS[c.general].name)
                    );
                    self.push_msg(t, [1.0, 0.85, 0.5]);
                    self.peace_asks.push_back(PeaceAsk {
                        from: c.captor,
                        years: 0.0,
                        why,
                        ransom: Some((c.general, amount)),
                    });
                }
            } else if self.nations[owner].coin >= amount {
                // AI どうし：払えれば払う
                self.pay_ransom(c.general, amount);
            }
        }
    }

    /// 身代金の額（年代とともに少し上がる）
    pub fn ransom_price(&self, h: usize) -> f32 {
        (GENERALS[h].ransom * self.era_mult()).round()
    }

    /// 将軍が討たれた：国に討たれれば捕虜になり、そうでなければ斃れる
    pub(super) fn general_fallen(&mut self, ui: usize, by: usize) {
        let h = self.units[ui].general as usize;
        let n = self.units[ui].nation as usize;
        self.kill_unit(ui);
        let d = &GENERALS[h];
        let p = self.player;
        if by >= NATIONS.len() || by == n {
            let t = tf!(
                "将軍・{}が討ち死にした",
                "The general {} has fallen in battle",
                "将军{}阵亡了",
                tx(d.name)
            );
            self.push_msg(t, [1.0, 0.6, 0.5]);
            return;
        }
        if d.ransom == 0.0 {
            // ジャンヌは身代金では救えない
            let t = t!("ジャンヌ・ダルクが捕らえられた。フランス王は身代金を払わず、乙女はルーアンで異端として火刑に処された……", "Joan of Arc has been captured. The King of France paid no ransom, and the Maid was burned as a heretic at Rouen...", "贞德被俘。法兰西国王没有支付赎金，少女在鲁昂以异端之名被处以火刑……").to_string();
            self.push_msg(t.clone(), [1.0, 0.5, 0.4]);
            self.queue_banner(Banner {
                title: t!("乙女の最期", "The Maid's End", "少女的结局").to_string(),
                text: t,
                t: 8.0,
            });
            self.nations[by].aggression += 10.0;
            return;
        }
        self.captives.push(Captive {
            general: h,
            captor: by,
            since: self.years,
            next_ask: self.years + 1.0,
        });
        let t = tf!(
            "将軍・{}が{}に捕らえられた（身代金 金貨{:.0}）",
            "The general {} has been captured by {} (ransom: {:.0} gold)",
            "将军{}被{}俘获（赎金：金币{:.0}）",
            tx(d.name),
            tx(self.nations[by].name),
            self.ransom_price(h)
        );
        let col = if by == p {
            [0.6, 1.0, 0.6]
        } else if n == p {
            [1.0, 0.45, 0.35]
        } else {
            [0.9, 0.85, 0.7]
        };
        self.push_msg(t.clone(), col);
        if by == p || n == p {
            let more = if by == p {
                t!(
                    "「将軍と捕虜」（H）で相手国に身代金を請求できる。",
                    "Demand a ransom on the Generals & Captives screen (H).",
                    "可在「将军与俘虏」（H）向敌国索要赎金。"
                )
            } else {
                t!(
                    "相手国が身代金を求めてくる。払えば将軍は戻ってくる。",
                    "The enemy will demand a ransom. Pay it and the general returns.",
                    "敌国会索要赎金。支付后将军即可归来。"
                )
            };
            self.queue_banner(Banner {
                title: tf!("{}の捕縛", "{} Captured", "{}被俘", tx(d.name)),
                text: format!("{}\n{}", t, more),
                t: 7.0,
            });
        }
    }

    /// 身代金を払い、将軍を国へ戻す
    fn pay_ransom(&mut self, h: usize, amount: f32) -> bool {
        let Some(k) = self.captives.iter().position(|c| c.general == h) else {
            return false;
        };
        let captor = self.captives[k].captor;
        let owner = GENERALS[h].nation;
        if self.nations[owner].coin < amount
            || self.year_ad() >= GENERALS[h].death_ad
            || !self.spawn_general(h, 0.9)
        {
            return false;
        }
        self.nations[owner].coin -= amount;
        self.nations[captor].coin += amount;
        self.nations[captor].coin_earned += amount;
        self.captives.remove(k);
        let t = tf!(
            "{0}が金貨{2:.0}の身代金で{1}から解き放たれた",
            "{0} was released by {1} for a ransom of {2:.0} gold",
            "{0}以金币{2:.0}的赎金从{1}获释",
            tx(GENERALS[h].name),
            tx(self.nations[captor].name),
            amount
        );
        self.push_msg(t, [0.95, 0.9, 0.6]);
        true
    }

    /// プレイヤーが捕らえた将軍の身代金を相手国に求める（AI は払えれば払う）
    pub fn demand_ransom(&mut self, h: usize) -> Result<f32, &'static str> {
        let Some(c) = self.captives.iter().find(|c| c.general == h) else {
            return Err("");
        };
        if c.captor != self.player {
            return Err("");
        }
        let owner = GENERALS[h].nation;
        if !self.nations[owner].alive {
            return Err(t!(
                "相手の国はもう無い",
                "That kingdom is gone",
                "对方国家已不存在"
            ));
        }
        let amount = self.ransom_price(h);
        if self.nations[owner].coin < amount {
            return Err(t!(
                "相手国は今は身代金を払えない（金貨が足りない）",
                "The enemy cannot pay the ransom yet (not enough gold)",
                "敌国目前付不起赎金（金币不足）"
            ));
        }
        if !self.pay_ransom(h, amount) {
            return Err(t!(
                "将軍を帰還させられない",
                "The general cannot return",
                "将军无法返回"
            ));
        }
        Ok(amount)
    }

    /// 相手国が求める身代金に答える（プレイヤー）
    pub(super) fn answer_ransom(&mut self, h: usize, amount: f32, accept: bool) {
        if accept {
            if !self.pay_ransom(h, amount) {
                self.push_msg(
                    t!(
                        "身代金の取引を成立させられなかった",
                        "The ransom could not be completed",
                        "赎金交易未能完成"
                    )
                    .to_string(),
                    [1.0, 0.6, 0.4],
                );
            }
        } else {
            let t = tf!(
                "{}の身代金を払わなかった（捕虜のまま）",
                "Refused to pay the ransom for {} (still a captive)",
                "拒付{}的赎金（仍为俘虏）",
                tx(GENERALS[h].name)
            );
            self.push_msg(t, [1.0, 0.7, 0.5]);
        }
    }
}
