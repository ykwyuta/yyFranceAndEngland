//! 世界のシミュレーションのテスト

use super::*;

fn town(w: &World, name: &str) -> usize {
    w.town_bld(town_id(name)).unwrap_or_else(|| panic!("{} が無い", name))
}

#[test]
fn large_armies_have_room_to_grow() {
    let mut w = World::new(12345);
    for n in [ENGLAND, FRANCE] {
        assert!(w.nations[n].soldiers >= 12);
        assert!(w.nations[n].workers >= 8);
        assert!(w.nations[n].mil_cap() >= 80);
        let cap = w.nations[n].mil_cap();
        w.nations[n].villages += 1;
        assert_eq!(w.nations[n].mil_cap(), cap + 3);
        w.nations[n].villages = 100;
        assert_eq!(w.nations[n].mil_cap(), 200);
    }
}

/// 年表は昇順で、国の番号と君主家の表が国家データと揃っている
#[test]
fn history_table() {
    assert_eq!(INITIAL_HOUSE.len(), NATIONS.len());
    for w in HISTORY.windows(2) {
        assert!(w[0].ad <= w[1].ad, "{} の後に {}", w[0].title, w[1].title);
    }
    for e in HISTORY {
        assert!(e.nation < NATIONS.len());
        assert!(e.ad >= START_AD as i32 && e.ad <= END_AD as i32);
        for fx in e.fx {
            if let Fx::Cede(name, _) = fx {
                town_id(name);
            }
            if let Fx::DefectIfGeneral(_, _, h) = fx {
                assert_eq!(GENERALS[*h].name, "ジャンヌ・ダルク");
            }
        }
    }
    assert_eq!(GENERALS[JOAN].name, "ジャンヌ・ダルク");
    assert_eq!(GENERALS[JOAN].ransom, 0.0);
    for h in GENERALS {
        assert!(h.from_ad < h.death_ad, "{}", h.name);
        town_id(h.town);
    }
}

/// すべての街が置かれ、それぞれの持ち主の国に属する。都はロンドンとパリ
#[test]
fn towns_placed() {
    let w = World::new(12345);
    for (k, t) in TOWNS.iter().enumerate() {
        let bi = w.town_bld(k).unwrap_or_else(|| panic!("{} が置けない", t.name));
        assert_eq!(w.blds[bi].nation as usize, t.owner, "{}", t.name);
        let (x, y) = ll_to_tile(t.lon, t.lat);
        assert!(w.blds[bi].center().dist(v2(x, y)) < 6.0, "{} が遠くに置かれた", t.name);
    }
    assert_eq!(w.blds[w.nations[ENGLAND].capital.unwrap().idx as usize].town as usize, town_id("ロンドン"));
    assert_eq!(w.blds[w.nations[FRANCE].capital.unwrap().idx as usize].town as usize, town_id("パリ"));
    assert!(w.war[ENGLAND][FRANCE], "最初から戦になっていない");
}

/// ブリテン島と大陸は海で隔てられ、大陸の街どうしは陸でつながる
#[test]
fn geography() {
    let w = World::new(12345);
    let c = |n: &str| w.blds[town(&w, n)].center();
    assert!(!w.same_land(c("ロンドン"), c("パリ")), "ブリテン島が大陸とつながっている");
    assert!(w.same_land(c("ロンドン"), c("ヨーク")) && w.same_land(c("ロンドン"), c("ハーレック")) && w.same_land(c("ロンドン"), c("ベリック")));
    for n in ["ボルドー", "カレー", "ブレスト", "ヘント", "リヨン", "バイヨンヌ", "ニーム", "シェルブール"] {
        assert!(w.same_land(c("パリ"), c(n)), "{} がパリと陸でつながらない", n);
    }
    // 陸路で行ける
    let mut pf = crate::path::PathFinder::new();
    let path = pf.find(&w.cost, c("パリ").tile(), c("ボルドー").tile(), 3, 400000, crate::path::UNIT_WEIGHT);
    assert!(!path.is_empty(), "パリからボルドーへ行けない");
    assert_eq!(w.continental_towns(ENGLAND), 4);
}

/// 街は築けないが、村は自国領内に建てられる
#[test]
fn villages_not_towns() {
    let mut w = World::new(12345);
    let n = FRANCE;
    w.nations[n].res = [9999.0; 3];
    let home = w.nations[n].home;
    let mut built = None;
    'o: for r in 5..12 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (tx, ty) = (home.x as i32 + dx, home.y as i32 + dy);
                assert!(w.can_place(n, BKind::Town, tx, ty).is_err());
                if let Ok(h) = w.place_building(n, BKind::Village, tx, ty) {
                    built = Some(h);
                    break 'o;
                }
            }
        }
    }
    let v = built.expect("村を建てられない");
    let cap0 = w.nations[n].worker_cap();
    w.bld_mut(v).unwrap().progress = 1.0;
    w.update_stats();
    assert_eq!(w.nations[n].worker_cap(), cap0 + 1, "村で上限が上がらない");
    assert!(w.nearest_dropsite(n, w.bld(v).unwrap().center()).is_some());
}

/// 敵の村を壊すと略奪になり、資源と金貨を奪える
#[test]
fn plunder_village() {
    let mut w = World::new(12345);
    let bdx = w.blds[town(&w, "ボルドー")].center();
    // ベルジュラックの近くにフランスの村
    let berg = w.blds[town(&w, "ベルジュラック")].center();
    let mut vill = None;
    'o: for r in 4..12 {
        for dy in -r..=r {
            for dx in -r..=r {
                if w.can_place(FRANCE, BKind::Village, berg.x as i32 + dx, berg.y as i32 + dy).is_ok() {
                    vill = Some(w.spawn_building(FRANCE, BKind::Village, berg.x as i32 + dx, berg.y as i32 + dy, true));
                    break 'o;
                }
            }
        }
    }
    let vill = vill.expect("村が置けない");
    let _ = bdx;
    let r0 = w.nations[ENGLAND].res;
    let c0 = w.nations[ENGLAND].coin;
    let vi = vill.idx as usize;
    w.damage_bld(vi, 99999.0, ENGLAND);
    assert!(w.bld(vill).is_none(), "村が残っている");
    assert!(w.nations[ENGLAND].res[0] > r0[0] + 100.0, "糧を奪えていない");
    assert!(w.nations[ENGLAND].coin > c0, "金貨を奪えていない");
}

/// 諸侯の寝返り：1419年のブルゴーニュ公の同盟でブルゴーニュの街がイングランドに付き、1435年のアラスの和約で戻る
#[test]
fn lords_defect() {
    let mut w = World::new(12345);
    w.player = ENGLAND;
    w.ai_player = true;
    let dijon = town(&w, "ディジョン");
    let ghent = town(&w, "ヘント");
    assert!(w.defect(L_BURGUNDY, ENGLAND).is_some());
    assert!(w.defect(L_FLANDERS, ENGLAND).is_some());
    assert_eq!(w.blds[dijon].nation as usize, ENGLAND);
    assert_eq!(w.blds[ghent].nation as usize, ENGLAND);
    // もう付いている諸侯は動かない
    assert!(w.defect(L_BURGUNDY, ENGLAND).is_none());
    // パリが寝返ると、フランスは都を移す
    assert!(w.defect(L_PARIS, ENGLAND).is_some());
    let cap = w.nations[FRANCE].capital.expect("フランスの都が無い");
    assert_ne!(cap.idx as usize, town(&w, "パリ"));
    assert!(w.nations[FRANCE].alive);
    w.defect(L_PARIS, FRANCE);
    assert_eq!(w.blds[town(&w, "パリ")].nation as usize, FRANCE);
}

/// 史実の年表どおりに諸侯が動く（年を飛ばして確かめる）
#[test]
fn history_runs() {
    let mut w = World::new(777);
    w.player = FRANCE;
    w.ai_player = true;
    w.hist_skip_to(1340.5 - START_AD);
    assert_eq!(w.blds[town(&w, "ヘント")].nation as usize, ENGLAND, "1340年にフランドルがイングランドに付いていない");
    w.hist_skip_to(1420.5 - START_AD);
    assert_eq!(w.blds[town(&w, "ディジョン")].nation as usize, ENGLAND, "ブルゴーニュが寝返っていない");
    assert_eq!(w.blds[town(&w, "パリ")].nation as usize, ENGLAND, "トロワ条約でパリが渡っていない");
    w.hist_skip_to(1436.5 - START_AD);
    assert_eq!(w.blds[town(&w, "ディジョン")].nation as usize, FRANCE, "アラスの和約で戻っていない");
    assert_eq!(w.blds[town(&w, "パリ")].nation as usize, FRANCE, "パリが戻っていない");
    assert_eq!(w.nations[ENGLAND].house, "ランカスター家");
}

/// 将軍は史実の年に現れ、没年を越えて生きない。討たれると捕虜になり、身代金で戻る。ジャンヌは身代金で救えない
#[test]
fn generals_and_ransom() {
    let mut w = World::new(4242);
    w.player = ENGLAND;
    w.hist_skip_to(1357.2 - START_AD);
    w.general_year = 0;
    w.yearly_generals();
    let dg = GENERALS.iter().position(|h| h.name == "ベルトラン・デュ・ゲクラン").unwrap();
    assert!(w.general_on_field(dg), "デュ・ゲクランが現れない");
    // 討たれて捕虜に
    let i = (0..w.units.len()).find(|&i| w.units[i].alive && w.units[i].general as usize == dg).unwrap();
    w.damage_unit(i, 99999.0, None, ENGLAND);
    assert!(!w.general_on_field(dg));
    assert!(w.captives.iter().any(|c| c.general == dg && c.captor == ENGLAND));
    // フランスに金貨があれば身代金を払う
    w.nations[FRANCE].coin = 0.0;
    assert!(w.demand_ransom(dg).is_err());
    w.nations[FRANCE].coin = 5000.0;
    let e0 = w.nations[ENGLAND].coin;
    let paid = w.demand_ransom(dg).expect("身代金を取れない");
    assert!(w.nations[ENGLAND].coin >= e0 + paid - 0.1);
    assert!(w.general_on_field(dg), "身代金を払っても戻らない");
    // 没年を越えて生きない
    w.hist_skip_to(1380.2 - START_AD);
    w.general_year = 0;
    w.yearly_generals();
    assert!(!w.general_on_field(dg), "デュ・ゲクランが没年を越えて生きている");
    // ジャンヌ
    w.hist_skip_to(1429.2 - START_AD);
    w.general_year = 0;
    w.yearly_generals();
    assert!(w.general_on_field(JOAN), "ジャンヌが現れない");
    let j = (0..w.units.len()).find(|&i| w.units[i].alive && w.units[i].general as usize == JOAN).unwrap();
    w.damage_unit(j, 99999.0, None, ENGLAND);
    assert!(!w.general_on_field(JOAN));
    assert!(!w.captives.iter().any(|c| c.general == JOAN), "ジャンヌが身代金の対象になっている");
}

#[test]
fn delegation_is_exclusive_and_capture_releases_the_troops() {
    let mut w = World::new(4242);
    w.player = FRANCE;
    w.years = 1357.2 - START_AD;
    w.yearly_generals();
    let du_guesclin = GENERALS.iter().position(|d| d.name == "ベルトラン・デュ・ゲクラン").unwrap();
    let leader = w.general_unit(du_guesclin).unwrap();
    let pos = w.unit(leader).unwrap().pos;
    let worker = w.spawn_unit(FRANCE, UT_WORKER, pos, 1.0);
    let enemy = w.spawn_unit(ENGLAND, UT_LONGBOW, pos, 1.0);
    let troops: Vec<_> = (0..COMMAND_LIMIT + 1).map(|_| w.spawn_unit(FRANCE, UT_CROSSBOW, pos, 1.0)).collect();
    let mut selection = vec![worker, enemy, leader];
    selection.extend(troops.iter().copied());
    assert_eq!(w.delegate(ENGLAND, du_guesclin, &selection), 0);
    assert_eq!(w.delegate(FRANCE, du_guesclin, &selection), COMMAND_LIMIT);
    assert_eq!(w.command_size(du_guesclin), COMMAND_LIMIT);
    assert!(w.command_bonus(w.unit(troops[0]).unwrap()).siege > 1.0);
    assert_eq!(w.command_bonus(w.unit(troops[COMMAND_LIMIT]).unwrap()).siege, 1.0);
    w.rebuild_grid();
    w.update_commands();
    assert_eq!(w.unit(troops[0]).unwrap().order, Order::Attack(Target::Unit(enemy)));
    w.order_move(&troops[..1], pos, false);
    assert_eq!(w.unit(troops[0]).unwrap().commander, NONE);
    assert_eq!(w.delegate(FRANCE, du_guesclin, &troops[COMMAND_LIMIT..]), 1);
    w.damage_unit(leader.idx as usize, 99999.0, None, ENGLAND);
    assert!(troops.iter().all(|&h| w.unit(h).unwrap().commander == NONE));
    assert!(w.captives.iter().any(|c| c.general == du_guesclin));
}

#[test]
fn ai_delegates_and_uses_a_skill_only_once() {
    let mut w = World::new(4242);
    w.player = FRANCE;
    w.years = 1.2;
    w.yearly_generals();
    let edward = GENERALS.iter().position(|d| d.name == "エドワード3世").unwrap();
    let pos = w.unit(w.general_unit(edward).unwrap()).unwrap().pos;
    for _ in 0..12 {
        w.spawn_unit(ENGLAND, UT_LONGBOW, pos, 1.0);
    }
    assert!(!w.activate_skill(ENGLAND, edward));
    w.recruit_ai_commands(ENGLAND);
    assert!(w.command_size(edward) > 0);
    w.spawn_unit(FRANCE, UT_CROSSBOW, pos, 1.0);
    w.rebuild_grid();
    w.update_commands();
    assert!(w.skill_used(edward));
    let soldier = w.units.iter().position(|u| u.alive && u.commander as usize == edward).map(|i| w.uh(i)).unwrap();
    assert!(w.command_bonus(w.unit(soldier).unwrap()).volley > 1.0);
    let orders = [soldier];
    assert_eq!(w.recall_command(ENGLAND, &orders), 1);
    assert_eq!(w.command_bonus(w.unit(soldier).unwrap()).volley, 1.0);
    assert_eq!(w.delegate(ENGLAND, edward, &orders), 1);
    w.time += 31.0;
    assert_eq!(w.command_bonus(w.unit(soldier).unwrap()).volley, 1.0);
    assert!(!w.activate_skill(ENGLAND, edward));
}

#[test]
fn assigned_barracks_train_reinforcements_and_wait_for_capacity() {
    use crate::save::{Reader, Writer};

    let seed = 4242;
    let mut w = World::new(seed);
    w.player = FRANCE;
    let philip = GENERALS.iter().position(|d| d.name == "フィリップ6世").unwrap();
    let leader = w.general_unit(philip).unwrap();
    let pos = w.unit(leader).unwrap().pos;
    let (x, y) = w.nations[FRANCE].home.tile();
    let (bx, by) = (-8..=8).flat_map(|dx| (-8..=8).map(move |dy| (x + dx, y + dy)))
        .find(|&(tx, ty)| w.can_place(FRANCE, BKind::Barracks, tx, ty).is_ok()).unwrap();
    let barracks = w.spawn_building(FRANCE, BKind::Barracks, bx, by, true);
    let capital = w.nations[FRANCE].capital.unwrap();
    assert!(!w.assign_production(FRANCE, capital, Some(philip)));
    assert!(!w.assign_production(ENGLAND, barracks, Some(philip)));

    let troops: Vec<_> = (0..COMMAND_LIMIT - 1).map(|_| w.spawn_unit(FRANCE, UT_CROSSBOW, pos, 1.0)).collect();
    assert_eq!(w.delegate(FRANCE, philip, &troops), COMMAND_LIMIT - 1);
    let rally = w.nations[FRANCE].home;
    w.bld_mut(barracks).unwrap().rally = Some(rally);
    w.enqueue(barracks, UT_CROSSBOW).unwrap();
    assert!(w.assign_production(FRANCE, barracks, Some(philip)));
    w.enqueue(barracks, UT_CROSSBOW).unwrap();
    let train_time = udef(UT_CROSSBOW).time;
    w.update_buildings(train_time);
    let recruit = w.units.last().unwrap();
    assert_eq!(recruit.commander as usize, philip);
    assert_eq!(recruit.order, Order::Idle);
    assert_eq!(w.command_size(philip), COMMAND_LIMIT);

    w.update_buildings(train_time);
    assert!(w.reinforcement_waiting(w.bld(barracks).unwrap()));
    assert_eq!(w.bld(barracks).unwrap().queue.len(), 1);
    let mut save = Writer::new();
    w.save_to(&mut save);
    let mut w = World::load_from(seed, &mut Reader::new(&save.buf)).unwrap();
    assert_eq!(w.bld(barracks).unwrap().commander as usize, philip);
    assert!(w.reinforcement_waiting(w.bld(barracks).unwrap()));
    assert_eq!(w.recall_command(FRANCE, &troops[..1]), 1);
    w.update_buildings(DT);
    assert!(w.bld(barracks).unwrap().queue.is_empty());
    assert_eq!(w.command_size(philip), COMMAND_LIMIT);

    w.enqueue(barracks, UT_CROSSBOW).unwrap();
    assert!(w.assign_production(FRANCE, barracks, None));
    assert_eq!(w.command_size(philip), COMMAND_LIMIT);
    w.update_buildings(train_time);
    assert_eq!(w.units.last().unwrap().commander, NONE);
    assert_eq!(w.units.last().unwrap().order, Order::AttackMove(rally));

    assert!(w.assign_production(FRANCE, barracks, Some(philip)));
    w.enqueue(barracks, UT_CROSSBOW).unwrap();
    w.update_buildings(train_time);
    w.damage_unit(leader.idx as usize, 99999.0, None, ENGLAND);
    assert_eq!(w.bld(barracks).unwrap().commander, NONE);
    w.update_buildings(DT);
    assert!(w.bld(barracks).unwrap().queue.is_empty());
}

/// 勝敗：大陸からイングランドを追い出せばフランスの勝ち、フランスの街をすべて取ればイングランドの勝ち
#[test]
fn victory_conditions() {
    let mut w = World::new(12345);
    w.player = FRANCE;
    for n in ["ボルドー", "バイヨンヌ", "モン＝ド＝マルサン", "アブヴィル"] {
        let bi = town(&w, n);
        w.capture_city(bi, FRANCE);
    }
    assert_eq!(w.continental_towns(ENGLAND), 0);
    w.check_victory();
    assert!(matches!(&w.game_over, Some((true, _))), "フランスが勝っていない");

    let mut w = World::new(12345);
    w.player = ENGLAND;
    let fr: Vec<usize> = (0..w.blds.len()).filter(|&i| w.blds[i].alive && w.blds[i].kind.city() && w.blds[i].nation as usize == FRANCE).collect();
    for bi in fr {
        if w.blds[bi].alive && w.blds[bi].nation as usize == FRANCE {
            w.capture_city(bi, ENGLAND);
        }
    }
    assert!(!w.nations[FRANCE].alive);
    assert!(matches!(&w.game_over, Some((true, _))), "イングランドが勝っていない");
}

/// 1453年が暮れても決着がつかなければ、ジャンヌの亡霊が両国を滅ぼす
#[test]
fn ghost_of_joan() {
    let mut w = World::new(12345);
    w.player = FRANCE;
    w.ai_player = true;
    w.years = END_AD - START_AD + 1.0;
    w.yearly();
    assert!(w.descent.is_some(), "亡霊が現れない");
    assert!(w.units.iter().any(|u| u.alive && u.ut == UT_GHOST));
    // 天使は傷つかない
    let a = (0..w.units.len()).find(|&i| w.units[i].alive && w.units[i].ut == UT_ANGEL).unwrap();
    let hp = w.units[a].hp;
    w.damage_unit(a, 9999.0, None, FRANCE);
    assert_eq!(w.units[a].hp, hp);
    for _ in 0..6 {
        w.years += 1.0;
        w.yearly();
        if w.game_over.is_some() {
            break;
        }
    }
    assert!(!w.nations[ENGLAND].alive && !w.nations[FRANCE].alive, "両国が滅びていない");
    assert!(matches!(&w.game_over, Some((false, _))));
}

/// イングランドはコグ船を造れ、フランスは港を築けないがガレー船を雇える
#[test]
fn ships_and_galleys() {
    let mut w = World::new(12345);
    assert!(w.can_build_ships(ENGLAND) && !w.can_build_ships(FRANCE));
    let galley = TRIBES.iter().position(|t| t.name == "ジェノヴァのガレー船").unwrap();
    assert!(w.can_hire(ENGLAND, galley).is_err());
    w.nations[FRANCE].coin = 2000.0;
    let (hs, _) = w.hire_mercs(FRANCE, galley).expect("ガレー船を雇えない");
    assert_eq!(hs.len(), 2);
    for h in hs.iter() {
        let u = w.unit(*h).unwrap();
        assert!(u.kind.naval() && w.passable_l(u.pos, true), "ガレー船が海の上にいない");
    }
    // フランスの兵を船でイングランドへ
    assert!(w.has_ships(FRANCE));
    let rouen = w.blds[town(&w, "ルーアン")].center();
    let land = w.land_near(rouen, 4);
    let mut troops = Vec::new();
    for k in 0..4 {
        troops.push(w.spawn_unit(FRANCE, UT_KNIGHT_F, land[(k + 8) % land.len()], 1.0));
    }
    // ヘースティングズの浜（街の弓の届かない所）
    let (hx, hy) = ll_to_tile(0.40, 50.95);
    let dover = w.land_near(v2(hx, hy), 5)[0];
    w.order_move(&troops, dover, false);
    for _ in 0..(160.0 / DT) as usize {
        w.step();
        if troops.iter().all(|&h| w.unit(h).map_or(true, |u| u.aboard.is_none() && w.same_land(u.pos, dover))) {
            break;
        }
    }
    let across = troops.iter().filter(|&&h| w.unit(h).map_or(false, |u| u.aboard.is_none() && w.same_land(u.pos, dover))).count();
    assert!(across >= 4, "フランスの兵が海峡を渡れない（{}人）", across);
}

/// スコットランド軍はイングランドを襲う（フランスは襲わない）
#[test]
fn scots_raid_england() {
    let mut w = World::new(12345);
    w.player = FRANCE;
    w.ai_player = true;
    assert!(w.tribe_raid(0, true), "スコットランド軍が出ない");
    let b = w.trade.bands.last().unwrap();
    assert_eq!(b.target, ENGLAND);
    assert!(TRIBES[0].hire == 0, "スコットランドが雇えてしまう");
}

#[test]
fn long_sim() {
    let seed = std::env::var("SIM_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(12345u32);
    let mut w = World::new(seed);
    w.player = FRANCE;
    w.ai_player = true;
    let t0 = std::time::Instant::now();
    let years = std::env::var("SIM_YEARS").ok().and_then(|s| s.parse().ok()).unwrap_or(130.0f32);
    let mut next_report = 0.0;
    let mut seen_t = -1.0f32;
    let mut steps = 0usize;
    let mut peak_soldiers = [0; NATIONS.len()];
    let mut peak_active = [0; NATIONS.len()];
    let continent = w.land_region_at(w.nations[FRANCE].home);
    let mut peak_english_continental = 0;
    let mut peak_english_continental_active = 0;
    while w.years < years + 1.0 {
        steps += 1;
        w.step();
        let english_land: Vec<_> = w.units.iter().filter(|u| u.on_map() && u.nation as usize == ENGLAND && u.kind.military() && !u.kind.naval() && w.land_region_at(u.pos) == continent).collect();
        peak_english_continental = peak_english_continental.max(english_land.len());
        peak_english_continental_active = peak_english_continental_active.max(english_land.iter().filter(|u| matches!(u.order, Order::AttackMove(_) | Order::Attack(_))).count());
        for n in 0..NATIONS.len() {
            peak_soldiers[n] = peak_soldiers[n].max(w.nations[n].soldiers);
            let active = w.units.iter().filter(|u| u.alive && u.nation as usize == n && u.kind.military() && !u.kind.naval() && matches!(u.order, Order::AttackMove(_) | Order::Attack(_) | Order::Ferry(..) | Order::Board(_))).count();
            peak_active[n] = peak_active[n].max(active);
        }
        if w.years >= next_report {
            next_report += 5.0;
            let alive: Vec<String> = (0..NATIONS.len())
                .map(|i| &w.nations[i])
                .filter(|n| n.alive)
                .map(|n| format!("{}(街{} 村{} 民{} 兵{} 力{:.0} 糧{:.0}木{:.0}鉄{:.0} 金{:.0})", n.name, n.cities, n.villages, n.workers, n.soldiers, n.strength, n.res[0], n.res[1], n.res[2], n.coin))
                .collect();
            let units = w.units.iter().filter(|u| u.alive).count();
            let ships = w.units.iter().filter(|u| u.alive && u.kind.naval()).count();
            println!("AD{} t={:.1}s units={} ships={} 大陸の英={} 捕虜={} :: {}", w.year_ad(), t0.elapsed().as_secs_f32(), units, ships, w.continental_towns(ENGLAND), w.captives.len(), alive.join(" "));
        }
        for m in w.msgs.iter().filter(|m| m.time > seen_t) {
            println!("  [msg] {}", m.text);
        }
        seen_t = w.time;
        if w.game_over.is_some() {
            println!("決着：{:?}", w.game_over);
            break;
        }
    }
    println!("elapsed {:.1}s for {} steps", t0.elapsed().as_secs_f32(), steps);
    println!("peak regular soldiers={peak_soldiers:?}, advancing/fighting (incl. mercenaries/generals)={peak_active:?} (England, France)");
    println!("English continental peak={peak_english_continental}, advancing/fighting={peak_english_continental_active} (excludes ships and ferry waiting)");
}


#[test]
#[ignore]
fn dump_map() {
    let w = World::new(12345);
    let mut out = format!("P6 {} {} 255\n", MAP_W, MAP_H).into_bytes();
    let (lx, ly) = ll_to_tile(TOWNS[0].lon, TOWNS[0].lat);
    let lr = w.land_region_at(v2(lx, ly));
    for i in 0..MAP_W * MAP_H {
        let c: [u8; 3] = match w.map.terrain[i] {
            Terrain::Sea => [20, 50, 110],
            Terrain::Lake => [60, 110, 200],
            Terrain::River => [70, 130, 220],
            Terrain::Plain => if w.land_region[i] == lr { [150, 190, 90] } else { [120, 170, 80] },
            Terrain::Steppe => [200, 190, 120],
            Terrain::Forest => [40, 100, 40],
            Terrain::Hill => [160, 140, 90],
            Terrain::Mountain => [120, 110, 100],
            Terrain::Desert => [220, 200, 140],
        };
        out.extend_from_slice(&c);
    }
    for b in w.blds.iter().filter(|b| b.alive) {
        let (x, y) = b.center().tile();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let i = Map::idx(x + dx, y + dy) * 3 + out.len() - MAP_W * MAP_H * 3;
                let col = if b.nation as usize == ENGLAND { [255, 40, 40] } else { [255, 255, 255] };
                out[i..i + 3].copy_from_slice(&col);
            }
        }
    }
    std::fs::write(std::env::var("MAP_OUT").unwrap(), out).unwrap();
}

#[test]
#[ignore]
fn dump_regions() {
    let w = World::new(12345);
    for (k, t) in TOWNS.iter().enumerate() {
        let bi = w.town_bld(k).unwrap();
        let c = w.blds[bi].center();
        println!("{} {:?} reg={}", t.name, c, w.land_region_at(c));
    }
}
