//! 将軍と捕虜の名簿、委任・スキルの操作と地図上の名札

use super::*;

impl Game {
    pub(super) fn production_selection(&self) -> impl Iterator<Item = &Building> {
        let pl = self.world.player;
        self.sel_b
            .iter()
            .copied()
            .filter(move |&h| self.world.can_assign_production(pl, h))
            .filter_map(|h| self.world.bld(h))
    }

    pub(super) fn default_general(&self, nation: usize) -> Option<usize> {
        GENERALS
            .iter()
            .enumerate()
            .filter(|(_, d)| d.nation == nation)
            .min_by_key(|(id, d)| {
                if self.world.general_on_field(*id) {
                    (0, d.from_ad)
                } else if self.world.captives.iter().any(|c| c.general == *id) {
                    (1, d.from_ad)
                } else if self.world.year_ad() < d.from_ad {
                    (2, d.from_ad)
                } else {
                    (3, -d.death_ad)
                }
            })
            .map(|(id, _)| id)
    }

    pub(super) fn render_generals(&mut self) {
        let (w, h) = (self.gfx.width as f32, self.gfx.height as f32);
        let pl = self.world.player;
        let Some(id) = self.general_focus.or_else(|| self.default_general(pl)) else {
            return;
        };
        let nation = GENERALS[id].nation;
        let pw = 1050.0f32.min(w - 20.0);
        let ph = 668.0f32.min(h - 28.0);
        let x = (w - pw) / 2.0;
        let y = (h - ph) / 2.0;
        let gold = [1.0, 0.85, 0.5, 1.0];
        let paper = [0.95, 0.92, 0.85, 1.0];
        let dim = [0.74, 0.72, 0.67, 1.0];
        self.gfx.fill_rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, 0.55]);
        self.art.draw_stone_panel(&self.gfx, x, y, x + pw, y + ph);
        self.art.draw_corner_ornaments(
            &self.gfx,
            x + 3.0,
            y + 3.0,
            x + pw - 3.0,
            y + ph - 3.0,
            16.0,
        );
        self.gfx.text_shadow(
            t!("将軍と捕虜", "Generals & Captives", "将军与俘虏"),
            x + 21.0,
            y + 10.0,
            pw - 120.0,
            33.0,
            Font::Big,
            gold,
        );
        if !self.gfx.compact {
            self.add_button(
                x + pw - 87.0,
                y + 10.0,
                x + pw - 12.0,
                y + 40.0,
                t!("閉じる", "Close", "关闭"),
                "",
                0,
                true,
                Act::CloseOverlay,
                "",
            );
        }

        let list = (pw * 0.44).clamp(235.0, 465.0);
        let left = x + 14.0;
        let right = left + list;
        let tab = (list - 6.0) / 2.0;
        for (i, n) in [pl, 1 - pl].into_iter().enumerate() {
            let tx = left + i as f32 * (tab + 6.0);
            let count = self
                .world
                .captives
                .iter()
                .filter(|c| c.captor == pl && GENERALS[c.general].nation == n)
                .count();
            let count = if count > 0 {
                tf!("捕虜 {}", "{} captive(s)", "俘虏 {}", count)
            } else {
                String::new()
            };
            self.add_button(
                tx,
                y + 48.0,
                tx + tab,
                y + 81.0,
                crate::lang::tx(self.world.nations[n].name),
                &count,
                0,
                n != nation,
                Act::GeneralNation(n),
                "",
            );
        }
        let rows = GENERALS.iter().filter(|d| d.nation == nation).count();
        let rowh = ((ph - 101.0) / rows as f32).min(42.0);
        self.art
            .draw_inset_box(&self.gfx, left, y + 88.0, right, y + ph - 10.0);
        for (row, (k, d)) in GENERALS
            .iter()
            .enumerate()
            .filter(|(_, d)| d.nation == nation)
            .enumerate()
        {
            let ry = y + 91.0 + row as f32 * rowh;
            let portrait_x = left + 6.0;
            let size = rowh - 5.0;
            if k == id {
                self.gfx.fill_rect(
                    left + 3.0,
                    ry,
                    right - 3.0,
                    ry + rowh,
                    [0.56, 0.38, 0.16, 0.58],
                );
            } else if row % 2 == 0 {
                self.gfx.fill_rect(
                    left + 3.0,
                    ry,
                    right - 3.0,
                    ry + rowh,
                    [1.0, 1.0, 1.0, 0.04],
                );
            }
            if let Some(bmp) = self.art.general_portrait(k) {
                self.gfx.draw_bitmap(
                    bmp,
                    portrait_x,
                    ry + 2.0,
                    portrait_x + size,
                    ry + 2.0 + size,
                );
            }
            let tx = portrait_x + size + 8.0;
            self.gfx.text(
                crate::lang::tx(d.name),
                tx,
                ry + 1.0,
                right - tx - 5.0,
                20.0,
                Font::Normal,
                if k == id { gold } else { paper },
            );
            let status = self.world.general_status(k);
            let line = if nation == pl && self.world.general_on_field(k) {
                tf!(
                    "{} · 配下 {}/{}",
                    "{} · troops {}/{}",
                    "{} · 部下 {}/{}",
                    d.doctrine.name(),
                    self.world.command_size(k),
                    COMMAND_LIMIT
                )
            } else {
                format!("{} · {}", status, d.doctrine.name())
            };
            self.gfx.text(
                &line,
                tx,
                ry + 19.0,
                right - tx - 5.0,
                rowh - 19.0,
                Font::Small,
                dim,
            );
            if k != id {
                self.buttons.push(Button {
                    x0: left,
                    y0: ry,
                    x1: right,
                    y1: ry + rowh,
                    label: String::new(),
                    key: 0,
                    enabled: true,
                    act: Act::InspectGeneral(k),
                    tip: String::new(),
                });
            }
        }

        let dx = right + 18.0;
        let edge = x + pw - 15.0;
        let width = edge - dx;
        let dy = y + 49.0;
        let portrait = (width * 0.32).min(128.0);
        let text_x = dx + portrait + 13.0;
        let text_w = edge - text_x - 6.0;
        let d = &GENERALS[id];
        self.art
            .draw_inset_box(&self.gfx, dx - 8.0, dy - 2.0, edge, y + ph - 10.0);
        if let Some(bmp) = self.art.general_portrait(id) {
            self.gfx
                .draw_bitmap(bmp, dx, dy + 6.0, dx + portrait, dy + 6.0 + portrait);
            self.gfx
                .stroke_rect(dx, dy + 6.0, dx + portrait, dy + 6.0 + portrait, 1.5, gold);
        }
        self.gfx.text_shadow(
            crate::lang::tx(d.name),
            text_x,
            dy + 5.0,
            text_w,
            58.0,
            Font::Big,
            gold,
        );
        self.gfx.text(
            crate::lang::tx(d.era),
            text_x,
            dy + 65.0,
            text_w,
            36.0,
            Font::Small,
            dim,
        );
        self.gfx.text(
            self.world.general_status(id),
            text_x,
            dy + 98.0,
            text_w,
            24.0,
            Font::Normal,
            paper,
        );
        let bio_y = dy + portrait.max(128.0) + 17.0;
        self.gfx.text(
            crate::lang::tx(d.desc),
            dx,
            bio_y,
            width - 8.0,
            71.0,
            Font::Normal,
            paper,
        );
        let doctrine_y = bio_y + 69.0;
        self.gfx.text(
            d.doctrine.name(),
            dx,
            doctrine_y,
            width - 8.0,
            24.0,
            Font::Normal,
            gold,
        );
        self.gfx.text(
            d.doctrine.description(),
            dx,
            doctrine_y + 24.0,
            width - 8.0,
            44.0,
            Font::Small,
            paper,
        );
        let skill_y = doctrine_y + 63.0;
        self.gfx.text(
            d.skill.name(),
            dx,
            skill_y,
            width - 8.0,
            27.0,
            Font::Big,
            gold,
        );
        self.gfx.text(
            &d.skill.description(),
            dx,
            skill_y + 29.0,
            width - 8.0,
            45.0,
            Font::Normal,
            paper,
        );

        let action_y = skill_y + 69.0;
        if self
            .world
            .captives
            .iter()
            .any(|c| c.general == id && c.captor == pl)
        {
            let price = self.world.ransom_price(id);
            let label = tf!(
                "金貨{:.0}の身代金を請求",
                "Demand {:.0} gold",
                "索要赎金 {:.0} 金币",
                price
            );
            self.add_button(
                dx,
                action_y,
                edge - 8.0,
                action_y + 36.0,
                &label,
                "",
                0,
                self.world.nations[nation].coin >= price,
                Act::DemandRansom(id),
                t!(
                    "敵国が支払うと将軍は自国に帰る。",
                    "The captive returns home if the enemy pays.",
                    "敌国支付后，将军返回本国。"
                ),
            );
        }
        let selection = self.own_sel();
        let (facilities, assigned, matching) =
            self.production_selection()
                .fold((0, 0, 0), |(all, assigned, matching), b| {
                    (
                        all + 1,
                        assigned + usize::from(b.commander != NONE),
                        matching + usize::from(b.commander as usize == id),
                    )
                });
        let recalled = selection
            .iter()
            .filter(|&&h| self.world.unit(h).is_some_and(|u| u.commander != NONE))
            .count();
        if nation == pl {
            let ready = self.world.general_on_field(id);
            let count = self.world.command_size(id);
            let sending = self
                .world
                .delegation_count(id, &selection)
                .min(COMMAND_LIMIT.saturating_sub(count));
            let half = width * 0.5 - 8.0;
            let order_tip = t!("選択中の陸上戦闘部隊をこの将軍に委任する。配下は自動で行動する。部隊に直接移動・攻撃を命じると直轄に戻る。", "Delegate selected land troops to this general. They act on their own. Direct move or attack orders return them to your command.", "将选中的陆战部队委任给这位将军。部队会自主行动。直接下达移动或攻击指令可收归直辖。");
            let label = tf!(
                "{}体を委任　{}/{}",
                "Delegate {}  ·  {}/{}",
                "委任{}个 · {}/{}",
                sending,
                count,
                COMMAND_LIMIT
            );
            if facilities > 0 {
                let label = if matching == facilities {
                    t!("割り当て済み", "Assigned", "已分配").to_string()
                } else if facilities == 1 {
                    t!("この施設を割り当て", "Assign this facility", "分配此设施").to_string()
                } else {
                    tf!(
                        "{}施設を割り当て",
                        "Assign {} facilities",
                        "分配{}个设施",
                        facilities
                    )
                };
                self.add_button(
                    dx, action_y, dx + half, action_y + 37.0,
                    &label, "", 0, ready && matching != facilities, Act::AssignProduction(Some(id)),
                    t!(
                        "この施設で訓練した部隊を将軍の配下に加える。満員なら、空きができるまで出隊を待つ。",
                        "Troops trained here join this general. When command is full, trained troops wait for a free slot.",
                        "此设施训练的部队加入该将军的部下。部下已满时，训练完毕的部队会等候空位。"
                    ),
                );
            } else {
                self.add_button(
                    dx,
                    action_y,
                    dx + half,
                    action_y + 37.0,
                    &label,
                    "",
                    0,
                    ready && sending > 0,
                    Act::DelegateGeneral(id),
                    order_tip,
                );
            }
            self.add_button(
                dx + half + 6.0,
                action_y,
                edge - 8.0,
                action_y + 37.0,
                t!("将軍の位置へ", "Find general", "寻找将军"),
                "",
                0,
                ready,
                Act::LocateGeneral(id),
                "",
            );
            if d.skill.timed {
                let remaining = self.world.skill_remaining(id);
                let label = if remaining > 0.0 {
                    tf!(
                        "発動中　残り{:.0}秒",
                        "Active · {:.0} s left",
                        "生效中 · 剩余{:.0}秒",
                        remaining.ceil()
                    )
                } else if self.world.skill_used(id) {
                    t!("使用済み", "Used", "已使用").to_string()
                } else {
                    t!("固有スキル発動", "Activate skill", "发动专属技能").to_string()
                };
                self.add_button(
                    dx,
                    action_y + 43.0,
                    edge - 8.0,
                    action_y + 80.0,
                    &label,
                    "",
                    0,
                    self.world.can_activate_skill(pl, id),
                    Act::ActivateGeneral(id),
                    t!(
                        "将軍本人と配下が陸上にいる間に発動できる。",
                        "Requires the general and at least one subordinate on the map.",
                        "需要将军及至少一个部下在地图上。"
                    ),
                );
            }
        }
        if assigned > 0 {
            self.add_button(
                dx, action_y + 87.0, edge - 8.0, action_y + 124.0,
                t!("施設の割り当てを解除", "Unassign facility", "取消设施分配"),
                "", 0, true, Act::AssignProduction(None),
                t!(
                    "以後の訓練部隊を直轄に戻す。配属済みの部隊は引き続き将軍に従う。",
                    "Future recruits return to direct command. Troops already deployed stay with their general.",
                    "今后训练的部队归为直辖。已出战的部队继续由原将军指挥。"
                ),
            );
        } else if recalled > 0 {
            let label = tf!(
                "選択中の{}体を直轄へ戻す",
                "Recall {} selected troops",
                "收归选中的{}个部队",
                recalled
            );
            self.add_button(
                dx,
                action_y + 87.0,
                edge - 8.0,
                action_y + 124.0,
                &label,
                "",
                0,
                true,
                Act::RecallCommand,
                "",
            );
        } else if nation == pl && facilities == 0 && selection.is_empty() {
            self.gfx.text(
                t!(
                    "戦場で兵営や戦闘部隊を選び、この画面で将軍に割り当てます。",
                    "Select a barracks or troops on the battlefield and open this panel to assign them.",
                    "先在战场上选中兵营或战斗部队，再打开此界面分配给将军。"
                ),
                dx,
                action_y + 89.0,
                width - 8.0,
                38.0,
                Font::Small,
                dim,
            );
        }
    }

    pub(super) fn skill_notice_visible(&self) -> bool {
        self.world.skill_notice.is_some_and(|(id, at)| {
            self.world.time - at < 4.0
                && (GENERALS[id].nation == self.world.player
                    || self
                        .world
                        .general_unit(id)
                        .and_then(|h| self.world.unit(h))
                        .is_some_and(|u| u.on_map() && self.seen(u.pos)))
        })
    }

    pub(super) fn render_skill_notice(&mut self) {
        let Some((id, _)) = self
            .world
            .skill_notice
            .filter(|_| self.skill_notice_visible())
        else {
            return;
        };
        let d = &GENERALS[id];
        let (x, y, w, size) = (18.0, 85.0, 385.0, 88.0);
        let gold = [1.0, 0.85, 0.5, 1.0];
        self.art
            .draw_stone_panel(&self.gfx, x, y, x + w, y + size + 16.0);
        if let Some(bmp) = self.art.general_portrait(id) {
            self.gfx
                .draw_bitmap(bmp, x + 8.0, y + 8.0, x + 8.0 + size, y + 8.0 + size);
        }
        let tx = x + size + 18.0;
        self.gfx.text(
            crate::lang::tx(d.name),
            tx,
            y + 10.0,
            w - size - 60.0,
            37.0,
            Font::Small,
            [0.95, 0.92, 0.85, 1.0],
        );
        self.gfx.text_shadow(
            d.skill.name(),
            tx,
            y + 47.0,
            w - size - 52.0,
            38.0,
            Font::Big,
            gold,
        );
        self.add_button(
            x + w - 36.0,
            y + 6.0,
            x + w - 6.0,
            y + 34.0,
            "✕",
            "",
            0,
            true,
            Act::DismissSkill,
            "",
        );
    }

    /// 将軍の名札（地図上）
    pub(super) fn render_general_labels(&mut self) {
        let (w, h) = (self.gfx.width as f32, self.gfx.height as f32);
        let pl = self.world.player;
        let z = self.zoom;
        let mut labels = Vec::new();
        for u in self.world.units.iter() {
            if !u.on_map() || (u.nation as usize != pl && !self.seen(u.pos)) {
                continue;
            }
            let name = if (u.general as usize) < GENERALS.len() {
                crate::lang::tx(GENERALS[u.general as usize].name)
            } else if u.ut == UT_GHOST {
                crate::lang::tx(udef(UT_GHOST).name)
            } else {
                continue;
            };
            let (sx, sy) = self.world_to_screen(u.pos);
            if sx < -80.0 || sy < -40.0 || sx > w + 80.0 || sy > h + 40.0 {
                continue;
            }
            labels.push((sx, sy, name, self.world.nations[u.nation as usize].color));
        }
        for (sx, sy, name, c) in labels {
            let ty = sy - (z * 1.3).clamp(14.0, 34.0) - 22.0;
            let tw = (self.gfx.measure(name, Font::Small) + 14.0).max(60.0);
            self.gfx.fill_round(
                sx - tw / 2.0,
                ty,
                sx + tw / 2.0,
                ty + 20.0,
                4.0,
                [0.10, 0.07, 0.02, 0.85],
            );
            self.gfx.stroke_round(
                sx - tw / 2.0,
                ty,
                sx + tw / 2.0,
                ty + 20.0,
                4.0,
                1.4,
                c4(c, 0.95),
            );
            self.gfx.text(
                name,
                sx - tw / 2.0,
                ty + 2.0,
                tw,
                18.0,
                Font::NormalCenter,
                [1.0, 0.92, 0.6, 1.0],
            );
        }
    }
}
