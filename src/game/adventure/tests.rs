use super::*;
use crate::scores::adventure::Store;
use serde_json::json;

const ADVENTURE: &str = include_str!("../../../config/presets/adventure-classic.json");
const PURE: &str = include_str!("../../../config/presets/minesweeper-pure.json");
const HARDCORE: &str = include_str!("../../../config/presets/hardcore-abyss.json");
const SANDBOX: &str = include_str!("../../../config/presets/sandbox-custom.json");

fn document(preset: &str) -> Value {
    serde_json::from_str(preset).unwrap()
}

fn run(preset: &str) -> Run {
    Configuration::from_json(preset)
        .unwrap()
        .start(Some(37))
        .unwrap()
}

fn custom(doc: &Value) -> Run {
    run(&doc.to_string())
}

fn point(x: u16, y: u16) -> Point {
    Point { x, y }
}

fn explore(run: &mut Run, at: Point) -> Vec<Event> {
    run.apply(Action::Explore { at }).unwrap()
}

fn stairs(run: &Run, stair: Stair) -> Point {
    let board = run.board();
    let i = board
        .tiles
        .iter()
        .position(|t| t.stair == Some(stair))
        .unwrap();
    board.point(i)
}

fn explore_stairs(run: &mut Run, stair: Stair) -> Vec<Event> {
    explore(run, stairs(run, stair))
}

fn buy(run: &mut Run, name: &str) -> Result<Vec<Event>, Error> {
    run.apply(Action::Buy { offer: name.into() })
}

fn tool(run: &mut Run, name: &str, at: Option<Point>) -> Result<Vec<Event>, Error> {
    run.apply(Action::UseTool {
        tool: name.into(),
        at,
    })
}

fn time(run: &mut Run, milliseconds: u64) -> Result<Vec<Event>, Error> {
    run.apply(Action::AdvanceTime { milliseconds })
}

fn entity_count(run: &Run, category: Catalog, id: &str) -> usize {
    run.board()
        .tiles
        .iter()
        .filter(|t| {
            t.entity
                .as_ref()
                .is_some_and(|e| e.catalog == category && &*e.id == id)
        })
        .count()
}

fn fixed_cell(at: Point, catalog: &str, entity: &str) -> Value {
    json!({"at": at, "catalog": catalog, "entity": entity})
}

fn fixture() -> Value {
    let mut doc = document(SANDBOX);
    doc["rules"]["adventurer_movement_required"] = json!(false);
    doc["rules"]["god_mode"] = json!(false);
    doc["rules"]["fog_of_war"] = json!(false);
    doc["rules"]["timer_enabled"] = json!(true);
    doc["rules"]["safe_first_click"] = json!(false);
    doc["rules"]["infinite_tools"] = json!(false);
    doc["tuning"]["flood_reveal"] = json!(false);
    let level = &mut doc["progression"]["levels"]["workshop"];
    level["board"] = json!({
        "width": 9, "height": 9, "seed": null,
        "start": {"x": 0, "y": 0}, "exit": {"x": 8, "y": 8},
        "placements": [
            fixed_cell(point(2, 0), "traps", "spikes"),
            fixed_cell(point(4, 0), "obstacles", "slab"),
            fixed_cell(point(5, 0), "obstacles", "rubble"),
            fixed_cell(point(6, 0), "monsters", "burrower"),
            fixed_cell(point(7, 0), "loot", "nugget"),
        ]
    });
    level["spawns"] = json!({"traps": {}, "obstacles": {}, "monsters": {}, "loot": {}});
    doc
}

fn initialize(run: &mut Run) {
    explore(run, point(0, 0));
}

#[test]
fn four_presets_generate_and_replay_deterministically() {
    for preset in [ADVENTURE, PURE, HARDCORE, SANDBOX] {
        let config = Configuration::from_json(preset).unwrap();
        let mut a = config.start(Some(37)).unwrap();
        let mut b = config.start(Some(37)).unwrap();
        let actions = if preset == PURE {
            vec![
                Action::Explore { at: point(8, 8) },
                Action::Flag { at: point(0, 0) },
            ]
        } else {
            vec![Action::Wait, Action::Wait, Action::Wait]
        };
        for action in actions {
            assert_eq!(a.apply(action.clone()), b.apply(action));
        }
        let save = a.save_json().unwrap();
        assert_eq!(a.view(), b.view());
        assert_eq!(a.view(), config.restore(&save).unwrap().view());
        assert_eq!(save, b.save_json().unwrap());
        assert_eq!(a.scope().seed, 37);
    }
    let sandbox = Configuration::from_json(SANDBOX).unwrap();
    assert_eq!(sandbox.start(None).unwrap().scope().seed, 84201);
    assert!(matches!(
        Configuration::from_json(PURE).unwrap().start(None),
        Err(Error::SeedRequired)
    ));
}

#[test]
fn pure_first_click_is_safe_everywhere_and_exactly_forty_traps() {
    for (seed, at) in [
        (0, point(0, 0)),
        (1, point(15, 15)),
        (u64::MAX, point(8, 8)),
    ] {
        let mut game = Configuration::from_json(PURE)
            .unwrap()
            .start(Some(seed))
            .unwrap();
        explore(&mut game, at);
        assert!(game.view().hearts.is_none());
        assert_eq!(game.view().status, Status::Playing);
        assert_eq!(entity_count(&game, Catalog::Trap, "spikes"), 40);
        for (i, tile) in game.board().tiles.iter().enumerate() {
            if board::square_distance(game.board().point(i), at) <= 1 {
                assert!(tile.entity.is_none());
            }
        }
        assert!(game.board().tiles.iter().filter(|t| t.revealed).count() > 1);
    }
}

#[test]
fn seeds_change_generation_unless_the_board_overrides_them() {
    let mut doc = document(PURE);
    for seed_override in [Value::Null, json!(14)] {
        doc["progression"]["levels"]["grid"]["board"]["seed"] = seed_override.clone();
        let cfg = Configuration::from_json(&doc.to_string()).unwrap();
        let masks: Vec<_> = [4, 5]
            .into_iter()
            .map(|seed| {
                let mut run = cfg.start(Some(seed)).unwrap();
                explore(&mut run, point(4, 4));
                run.board()
                    .tiles
                    .iter()
                    .map(|tile| tile.entity.is_some())
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(masks[0] == masks[1], !seed_override.is_null());
    }
}

#[test]
fn global_and_catalog_flags_remove_fixed_and_random_entities() {
    for (rule, catalog, name) in [
        ("traps_enabled", Catalog::Trap, "spikes"),
        ("walls_enabled", Catalog::Obstacle, "slab"),
        ("boulders_enabled", Catalog::Obstacle, "rubble"),
        ("monsters_enabled", Catalog::Monster, "burrower"),
    ] {
        for global in [true, false] {
            let mut doc = fixture();
            doc["progression"]["levels"]["workshop"]["spawns"][catalog.key()][name] = json!(2);
            let mut enabled = custom(&doc);
            initialize(&mut enabled);
            assert_eq!(entity_count(&enabled, catalog, name), 3);
            if global {
                doc["rules"][rule] = json!(false);
            } else {
                doc[catalog.key()][name]["enabled"] = json!(false);
            }
            let mut disabled = custom(&doc);
            initialize(&mut disabled);
            assert_eq!(entity_count(&disabled, catalog, name), 0);
        }
    }
    let mut doc = fixture();
    doc["loot"]["nugget"]["enabled"] = json!(false);
    let mut run = custom(&doc);
    explore(&mut run, point(7, 0));
    assert_eq!(run.view().currency, 500);
}

#[test]
fn full_map_exposes_traps_and_loot_without_discovering_tiles() {
    let mut doc = fixture();
    doc["rules"]["fog_of_war"] = json!(true);
    doc["rules"]["lantern_fog_enabled"] = json!(false);
    doc["tuning"]["sight_radius"] = json!(1);
    doc["tuning"]["max_full_reveal_cells"] = json!(81);
    let mut run = custom(&doc);
    initialize(&mut run);
    let before = run.save_json().unwrap();
    let full = run.view().board.unwrap();
    assert!(full.full_reveal && !full.lantern_lit);
    assert!(full.cells.iter().all(|cell| cell.visible));
    assert!(matches!(full.cells[2].feature, Some(Feature::Trap { .. })));
    assert!(matches!(full.cells[7].feature, Some(Feature::Loot { .. })));
    assert!(!full.cells[7].revealed);

    let lamp = run.view_with_lantern(true).board.unwrap();
    assert!(!lamp.cells[7].visible);
    assert_eq!(before, run.save_json().unwrap());

    doc["tuning"]["max_full_reveal_cells"] = json!(80);
    let limited = custom(&doc);
    let board = limited.view().board.unwrap();
    assert!(board.full_reveal_limited && board.lantern_lit);
    assert!(!board.cells[7].visible);
}

#[test]
fn fog_obeys_radius_and_wall_occlusion_but_free_clicks_are_unrestricted() {
    let mut doc = fixture();
    doc["rules"]["fog_of_war"] = json!(true);
    doc["tuning"]["sight_radius"] = json!(6);
    let mut game = custom(&doc);
    initialize(&mut game);
    let view = game.view().board.unwrap();
    assert!(view.cells[4].visible);
    assert!(!view.cells[5].visible);
    assert!(!view.cells[8].visible);
    assert!(view.cells[4 * 9 + 4].visible);
    assert!(!view.cells[5 * 9 + 5].visible);
    explore(&mut game, point(7, 0));
    assert_eq!(game.view().currency, 508);
    doc["rules"]["fog_of_war"] = json!(false);
    doc["rules"]["adventurer_movement_required"] = json!(true);
    let mut game = custom(&doc);
    assert!(
        game.view()
            .board
            .unwrap()
            .cells
            .iter()
            .all(|cell| cell.visible)
    );
    assert_eq!(
        game.apply(Action::Explore { at: point(7, 0) }),
        Err(Error::OutOfReach)
    );
    explore(&mut game, point(1, 0));
    assert_eq!(game.view().board.unwrap().adventurer, point(1, 0));
}

#[test]
fn safe_start_can_be_disabled_and_first_free_click_protects_even_fixed_traps() {
    let mut doc = fixture();
    let mut game = custom(&doc);
    assert!(
        explore(&mut game, point(2, 0))
            .iter()
            .any(|e| matches!(e, Event::TrapTriggered { .. }))
    );
    assert_eq!(game.view().hearts, Some(2));
    doc["rules"]["safe_first_click"] = json!(true);
    let mut game = custom(&doc);
    assert!(explore(&mut game, point(2, 0)).is_empty());
    assert_eq!(entity_count(&game, Catalog::Trap, "spikes"), 1);
    assert_eq!(game.view().hearts, Some(3));
}

#[test]
fn chording_flags_and_flood_are_independent() {
    let mut doc = fixture();
    for enabled in [true, false] {
        doc["rules"]["chording_enabled"] = json!(enabled);
        let mut game = custom(&doc);
        explore(&mut game, point(1, 0));
        assert_eq!(game.board().tiles.iter().filter(|t| t.revealed).count(), 1);
        game.apply(Action::Flag { at: point(2, 0) }).unwrap();
        assert_eq!(
            game.apply(Action::Chord { at: point(1, 0) }).is_ok(),
            enabled
        );
        assert_eq!(game.board().tiles[0].revealed, enabled);
    }
    doc["tuning"]["flags_enabled"] = json!(false);
    doc["tuning"]["flood_reveal"] = json!(true);
    let mut game = custom(&doc);
    initialize(&mut game);
    assert_eq!(
        game.apply(Action::Flag { at: point(2, 0) }),
        Err(Error::Disabled)
    );
    assert!(game.board().tiles.iter().filter(|t| t.revealed).count() > 1);
    assert_eq!(game.view().status, Status::Playing);
    for allowed in [false, true] {
        doc["tuning"]["flags_enabled"] = json!(true);
        doc["tuning"]["allow_move_on_flags"] = json!(allowed);
        let mut game = custom(&doc);
        game.apply(Action::Flag { at: point(2, 0) }).unwrap();
        assert_eq!(
            game.apply(Action::Explore { at: point(2, 0) }).is_ok(),
            allowed
        );
    }
}

#[test]
fn hearts_god_mode_instant_death_shields_and_rebirth_obey_precedence() {
    let mut doc = fixture();
    let mut game = custom(&doc);
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().hearts, Some(2));
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().hearts, Some(2));

    doc["rules"]["hearts_enabled"] = json!(false);
    let mut game = custom(&doc);
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().hearts, None);
    assert_eq!(game.view().status, Status::Playing);

    doc["rules"]["instant_death"] = json!(true);
    let mut game = custom(&doc);
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().status, Status::Lost);
    assert_eq!(game.apply(Action::Wait), Err(Error::Finished));

    doc["rules"]["god_mode"] = json!(true);
    let mut game = custom(&doc);
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().status, Status::Playing);

    doc["rules"]["god_mode"] = json!(false);
    doc["rules"]["hearts_enabled"] = json!(true);
    doc["traps"]["spikes"]["single_use"] = json!(false);
    doc["progression"]["levels"]["workshop"]["entry_effects"] = json!([
        {"kind":"grant_shield","amount":1},
        {"kind":"grant_rebirth","amount":2}
    ]);
    let mut game = custom(&doc);
    assert!(explore(&mut game, point(2, 0)).contains(&Event::ShieldAbsorbed { amount: 1 }));
    assert_eq!(game.view().hearts, Some(3));
    assert!(explore(&mut game, point(2, 0)).contains(&Event::Reborn));
    assert_eq!(game.view().hearts, Some(2));
    assert_eq!(game.view().rebirth, None);
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().status, Status::Lost);
}

#[test]
fn tools_validate_targets_charges_and_effects() {
    let mut doc = fixture();
    let complete = document(ADVENTURE);
    doc["tools"] = complete["tools"].clone();
    doc["tuning"]["starting_currency"] = json!(100);
    doc["progression"]["levels"]["workshop"]["entry_effects"] = json!([
        {"kind":"grant_tool","tool":"dart","amount":1},
        {"kind":"grant_tool","tool":"blade","amount":1},
        {"kind":"grant_tool","tool":"clover","amount":1}
    ]);
    let mut game = custom(&doc);
    assert_eq!(
        tool(&mut game, "pick", Some(point(5, 0))),
        Err(Error::FirstRevealRequired)
    );
    initialize(&mut game);
    assert_eq!(
        tool(&mut game, "pick", Some(point(4, 0))),
        Err(Error::InvalidTarget)
    );
    assert_eq!(game.view().tools["pick"].charges, 2);
    tool(&mut game, "pick", Some(point(5, 0))).unwrap();
    assert_eq!(entity_count(&game, Catalog::Obstacle, "rubble"), 0);
    assert_eq!(game.view().tools["pick"].charges, 1);
    tool(&mut game, "survey", Some(point(2, 0))).unwrap();
    assert!(game.view().board.unwrap().cells[2].flagged);
    tool(&mut game, "charge", Some(point(3, 0))).unwrap();
    assert!(!game.view().board.unwrap().cells[2].flagged);
    assert_eq!(entity_count(&game, Catalog::Trap, "spikes"), 0);
    assert_eq!(entity_count(&game, Catalog::Obstacle, "slab"), 0);
    tool(&mut game, "dart", Some(point(6, 0))).unwrap();
    assert_eq!(entity_count(&game, Catalog::Monster, "burrower"), 0);
    assert_eq!(
        tool(&mut game, "blade", Some(point(6, 0))),
        Err(Error::InvalidTarget)
    );
    tool(&mut game, "clover", None).unwrap();
    explore(&mut game, point(7, 0));
    assert_eq!(game.view().currency, 116);
    assert_eq!(
        tool(&mut game, "clover", None),
        Err(Error::InsufficientCharges)
    );

    doc["rules"]["infinite_tools"] = json!(true);
    let mut game = custom(&doc);
    initialize(&mut game);
    for _ in 0..3 {
        tool(&mut game, "clover", None).unwrap();
    }
    assert_eq!(game.view().tools["clover"].charges, 1);
    tool(&mut game, "blade", Some(point(6, 0))).unwrap();
    assert_eq!(game.view().tools["blade"].charges, 1);

    doc["tools"]["clover"]["enabled"] = json!(false);
    let mut game = custom(&doc);
    initialize(&mut game);
    assert_eq!(tool(&mut game, "clover", None), Err(Error::Disabled));
    assert!(!game.view().tools.contains_key("clover"));
    doc["rules"]["tools_enabled"] = json!(false);
    let mut game = custom(&doc);
    initialize(&mut game);
    assert_eq!(
        tool(&mut game, "pick", Some(point(5, 0))),
        Err(Error::Disabled)
    );
    assert!(game.view().tools.is_empty());
}

#[test]
fn bonus_returns_to_same_parent_and_timeout_can_be_disabled() {
    let mut doc = fixture();
    let trial = &mut doc["progression"]["levels"]["trial"];
    trial["timer_seconds"] = json!(1);
    trial["transitions"]["timeout"] = Value::Null;
    let mut game = custom(&doc);
    initialize(&mut game);
    time(&mut game, 500).unwrap();
    let bonus = stairs(&game, Stair::Bonus);
    let obstacles = entity_count(&game, Catalog::Obstacle, "slab");
    explore_stairs(&mut game, Stair::Bonus);
    assert_eq!(game.view().level, "trial");
    assert_eq!(game.view().remaining_ms, Some(1000));
    assert!(time(&mut game, 1999).unwrap().contains(&Event::Returned {
        level: "workshop".into()
    }));
    let resumed = game.view().board.unwrap();
    assert_eq!(resumed.adventurer, bonus);
    assert_eq!(entity_count(&game, Catalog::Obstacle, "slab"), obstacles);
    assert_eq!(game.view().elapsed_ms, Some(1500));
    assert_eq!(game.view().fields_completed, 0);

    doc["rules"]["timer_enabled"] = json!(false);
    let mut game = custom(&doc);
    initialize(&mut game);
    explore_stairs(&mut game, Stair::Bonus);
    assert_eq!(time(&mut game, u64::MAX), Err(Error::Disabled));
    assert_eq!(game.view().remaining_ms, None);
    assert_eq!(game.view().level, "trial");

    doc["rules"]["bonus_levels_enabled"] = json!(false);
    let mut game = custom(&doc);
    initialize(&mut game);
    assert!(
        game.board()
            .tiles
            .iter()
            .all(|tile| tile.stair != Some(Stair::Bonus))
    );
    explore_stairs(&mut game, Stair::Exit);
    assert_eq!(game.view().shop, Some("depot"));
}

#[test]
fn recurring_shop_honors_interval_stock_prices_consumables_and_upgrades() {
    let mut doc = document(ADVENTURE);
    doc["rules"]["adventurer_movement_required"] = json!(false);
    doc["rules"]["god_mode"] = json!(true);
    doc["tuning"]["starting_currency"] = json!(195);
    doc["progression"]["shop_interval"]["every"] = json!(2);
    doc["progression"]["levels"]["cistern"]["transitions"]["complete"] = json!("foothills");
    let mut game = custom(&doc);
    explore(&mut game, point(26, 6));
    assert_eq!(game.view().level, "cistern");
    assert_eq!(game.view().shop, None);
    explore(&mut game, point(32, 7));
    assert_eq!(game.view().fields_completed, 2);
    assert_eq!(game.view().shop, Some("depot"));
    assert!(game.view().board.is_none());
    assert!(buy(&mut game, "pick").unwrap().contains(&Event::Bought {
        offer: "pick".into(),
        price: 12
    }));
    assert!(buy(&mut game, "pick").unwrap().contains(&Event::Bought {
        offer: "pick".into(),
        price: 14
    }));
    buy(&mut game, "belt").unwrap();
    assert_eq!(buy(&mut game, "belt"), Err(Error::OutOfStock));
    buy(&mut game, "amulet").unwrap();
    buy(&mut game, "clover").unwrap();
    buy(&mut game, "shield").unwrap();
    assert_eq!(buy(&mut game, "charge"), Err(Error::InsufficientCurrency));
    let before = game.view().currency;
    game.apply(Action::LeaveShop).unwrap();
    assert_eq!(game.view().level, "foothills");
    assert_eq!(
        game.view().tools["pick"],
        ToolStock {
            charges: 4,
            capacity: 10
        }
    );
    assert_eq!(game.view().tools["clover"].charges, 1);
    assert_eq!(game.view().rebirth, Some(2));
    assert_eq!(game.view().shields, 1);
    assert_eq!(game.view().currency, before);
    explore(&mut game, point(26, 6));
    explore(&mut game, point(32, 7));
    assert_eq!(
        game.view()
            .offers
            .iter()
            .find(|offer| offer.id == "pick")
            .unwrap()
            .price,
        12
    );
}

#[test]
fn shop_and_offer_flags_disable_both_progression_paths() {
    for global in [true, false] {
        let mut doc = fixture();
        if global {
            doc["rules"]["shop_enabled"] = json!(false);
        } else {
            doc["shops"]["depot"]["enabled"] = json!(false);
        }
        let mut game = custom(&doc);
        explore(&mut game, point(8, 8));
        assert_eq!(game.view().level, "workshop");
        assert_eq!(game.view().shop, None);
        assert_eq!(buy(&mut game, "pick"), Err(Error::WrongStage));

        let mut doc = document(ADVENTURE);
        doc["rules"]["adventurer_movement_required"] = json!(false);
        if global {
            doc["rules"]["shop_enabled"] = json!(false);
        } else {
            doc["shops"]["depot"]["enabled"] = json!(false);
        }
        let mut game = custom(&doc);
        explore(&mut game, point(26, 6));
        assert_eq!(game.view().level, "cistern");
        assert_eq!(game.view().shop, None);
    }
    let mut doc = fixture();
    doc["shops"]["depot"]["offers"]["pick"]["enabled"] = json!(false);
    let mut game = custom(&doc);
    explore(&mut game, point(8, 8));
    assert_eq!(buy(&mut game, "pick"), Err(Error::Disabled));
    assert!(game.view().offers.iter().all(|offer| offer.id != "pick"));
}

#[test]
fn hardcore_elapsed_limit_and_explicit_transitions() {
    let mut doc = document(HARDCORE);
    doc["rules"]["adventurer_movement_required"] = json!(false);
    let mut game = custom(&doc);
    assert_eq!(game.view().remaining_ms, Some(240_000));
    time(&mut game, 500).unwrap();
    explore(&mut game, point(30, 7));
    assert_eq!(game.view().level, "deep");
    assert_eq!(game.view().remaining_ms, Some(210_000));
    time(&mut game, 209_999).unwrap();
    assert_eq!(game.view().status, Status::Playing);
    time(&mut game, 2).unwrap();
    assert_eq!(game.view().status, Status::Lost);
    assert_eq!(game.view().elapsed_ms, Some(210_500));

    doc["progression"]["levels"]["rift"]["transitions"]["timeout"] = json!("deep");
    let mut game = custom(&doc);
    time(&mut game, 240_001).unwrap();
    assert_eq!(game.view().level, "deep");
    assert_eq!(game.view().remaining_ms, Some(210_000));
}

#[test]
fn no_guess_uses_a_bounded_proof_and_rejects_unprovable_boards_atomically() {
    let mut doc = document(PURE);
    doc["rules"]["no_guess_mode"] = json!(true);
    doc["tuning"]["no_guess_max_attempts"] = json!(1);
    doc["progression"]["levels"]["grid"]["spawns"]["traps"]["spikes"] = json!(0);
    let mut game = custom(&doc);
    explore(&mut game, point(3, 3));
    assert_eq!(game.view().status, Status::Won);

    let grid = &mut doc["progression"]["levels"]["grid"];
    grid["spawns"]["traps"]["spikes"] = json!(1);
    doc["traps"]["spikes"]["counts_as_clue"] = json!(false);
    let mut game = custom(&doc);
    let saved = game.save_json().unwrap();
    assert_eq!(
        game.apply(Action::Explore { at: point(3, 3) }),
        Err(Error::Generation("grid".into()))
    );
    assert_eq!(game.save_json().unwrap(), saved);
    assert!(game.view().board.unwrap().awaiting_first_reveal);
    doc["rules"]["no_guess_mode"] = json!(false);
    let mut game = custom(&doc);
    explore(&mut game, point(3, 3));
    assert_eq!(entity_count(&game, Catalog::Trap, "spikes"), 1);
}

#[test]
fn saves_and_rankings_are_isolated_by_raw_config_and_full_seed() {
    let mut doc = document(PURE);
    doc["progression"]["levels"]["grid"]["spawns"]["traps"]["spikes"] = json!(0);
    let text = doc.to_string();
    let config = Configuration::from_json(&text).unwrap();
    let spaced = Configuration::from_json(&format!("{text}\n")).unwrap();
    let mut first = config.start(Some(u64::MAX)).unwrap();
    let second = config.start(Some(7)).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let store = Store::at(directory.path().to_owned());
    assert!(!store.record(&first).unwrap());
    store.save(&first).unwrap();
    assert!(store.load(&config, 7).unwrap().is_none());
    assert!(store.load(&spaced, u64::MAX).unwrap().is_none());
    assert!(spaced.restore(&first.save_json().unwrap()).is_err());
    time(&mut first, 17).unwrap();
    explore(&mut first, point(0, 0));
    assert!(store.record(&first).unwrap());
    assert!(!store.record(&first).unwrap());
    store.save(&first).unwrap();
    assert_eq!(
        store.load(&config, u64::MAX).unwrap().unwrap().view(),
        first.view()
    );
    assert!(store.rankings(second.scope()).unwrap().entries().is_empty());
    let scores = store.rankings(first.scope()).unwrap();
    assert_eq!(scores.entries()[0].elapsed_ms, Some(17));
    assert!(persistence::Rankings::from_json(second.scope(), &scores.to_json().unwrap()).is_err());
    for elapsed in (1..=15).rev() {
        let mut attempt = config.start(Some(u64::MAX)).unwrap();
        time(&mut attempt, elapsed).unwrap();
        explore(&mut attempt, point(0, 0));
        store.record(&attempt).unwrap();
    }
    let scores = store.rankings(first.scope()).unwrap();
    assert_eq!(scores.entries().len(), 10);
    assert_eq!(scores.entries()[0].elapsed_ms, Some(1));
    assert_eq!(scores.entries()[9].elapsed_ms, Some(10));
}

#[test]
fn configured_objectives_drive_completion_and_loot_is_level_relative() {
    for (goal, actions) in [
        (
            json!({"kind":"collect_currency","amount":8}),
            vec![Action::Explore { at: point(7, 0) }],
        ),
        (
            json!({"kind":"defeat_all_monsters"}),
            vec![
                Action::Explore { at: point(0, 0) },
                Action::UseTool {
                    tool: "charge".into(),
                    at: Some(point(6, 0)),
                },
            ],
        ),
        (
            json!({"kind":"survive","turns":2}),
            vec![Action::Wait, Action::Wait],
        ),
    ] {
        let mut doc = fixture();
        doc["rules"]["win_condition"] = goal;
        let level = &mut doc["progression"]["levels"]["workshop"];
        level["transitions"]["complete"] = json!("counter");
        level["completion_effects"] = json!([{"kind":"grant_currency","amount":3}]);
        let mut game = custom(&doc);
        assert!(game.view().shop.is_none());
        for action in actions {
            game.apply(action).unwrap();
        }
        assert_eq!(game.view().shop, Some("depot"));
        assert_eq!(game.view().fields_completed, 1);
        assert!(game.view().currency >= 503);
    }
    let mut game = run(PURE);
    explore(&mut game, point(8, 8));
    let safe: Vec<_> = game
        .board()
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, tile)| tile.entity.is_none())
        .map(|(i, _)| game.board().point(i))
        .collect();
    for at in safe {
        if game.view().status == Status::Won {
            break;
        }
        explore(&mut game, at);
    }
    assert_eq!(game.view().status, Status::Won);
    assert_eq!(entity_count(&game, Catalog::Trap, "spikes"), 40);
}

#[test]
fn physical_movement_honors_diagonals_and_blockers() {
    let mut doc = fixture();
    doc["rules"]["adventurer_movement_required"] = json!(true);
    let mut game = custom(&doc);
    assert_eq!(
        game.apply(Action::Explore { at: point(1, 1) }),
        Err(Error::OutOfReach)
    );
    doc["tuning"]["move_neighbors"] = json!(8.0);
    let mut game = custom(&doc);
    explore(&mut game, point(1, 1));
    explore(&mut game, point(2, 1));
    explore(&mut game, point(3, 0));
    assert_eq!(
        game.apply(Action::Explore { at: point(4, 0) }),
        Err(Error::Blocked)
    );
    explore(&mut game, point(4, 1));
    assert_eq!(
        game.apply(Action::Explore { at: point(5, 0) }),
        Err(Error::Blocked)
    );
    tool(&mut game, "pick", Some(point(5, 0))).unwrap();
    explore(&mut game, point(5, 0));
    let events = explore(&mut game, point(6, 0));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MonsterAttacked { .. }))
    );
    assert_eq!(game.view().board.unwrap().adventurer, point(5, 0));
}

#[test]
fn monsters_move_on_their_period_and_pursuit_can_attack() {
    let mut doc = fixture();
    doc["monsters"]["burrower"]["behavior"] = json!("pursue");
    doc["monsters"]["burrower"]["movement_period"] = json!(2);
    let mut game = custom(&doc);
    explore(&mut game, point(7, 0));
    assert!(
        game.apply(Action::Wait)
            .unwrap()
            .iter()
            .any(|e| matches!(e, Event::MonsterAttacked { at, .. } if *at == point(6, 0)))
    );
    assert_eq!(game.view().hearts, Some(2));

    doc["monsters"]["burrower"]["behavior"] = json!("patrol");
    let mut game = custom(&doc);
    initialize(&mut game);
    assert!(game.board().tiles[6].has_monster());
    game.apply(Action::Wait).unwrap();
    assert!(!game.board().tiles[6].has_monster());
    assert_eq!(entity_count(&game, Catalog::Monster, "burrower"), 1);
}

#[test]
fn bonus_pickups_keep_their_rewards_and_restore_parent_level_tools() {
    let mut doc = fixture();
    doc["progression"]["levels"]["workshop"]["entry_effects"] =
        json!([{"kind":"grant_tool","tool":"dart","amount":1}]);
    let pick = fixed_cell(point(2, 2), "loot", "crystal");
    doc["progression"]["levels"]["trial"]["board"]["placements"] = json!([pick]);
    doc["progression"]["levels"]["trial"]["win_condition"] =
        json!({"kind":"collect_currency","amount":1});
    let mut game = custom(&doc);
    initialize(&mut game);
    assert_eq!(game.view().tools["dart"].charges, 1);
    explore_stairs(&mut game, Stair::Bonus);
    assert_eq!(game.view().tools["dart"].charges, 0);
    assert!(
        explore(&mut game, point(2, 2))
            .iter()
            .any(|e| matches!(e, Event::Returned { .. }))
    );
    assert!(game.view().currency > 500);
    assert_eq!(game.view().tools["dart"].charges, 1);
    let restored = game.config.restore(&game.save_json().unwrap()).unwrap();
    assert_eq!(restored.view(), game.view());
}

#[test]
fn shop_local_grants_apply_to_the_next_field_and_disabled_tools_are_not_sold() {
    let mut doc = fixture();
    doc["shops"]["depot"]["offers"]["pick"]["effects"] = json!([
        {"kind":"grant_tool","tool":"dart","amount":2},
        {"kind":"currency_multiplier","amount":2,"duration":"level"}
    ]);
    doc["tools"]["survey"]["enabled"] = json!(false);
    let mut game = custom(&doc);
    explore(&mut game, point(8, 8));
    assert_eq!(buy(&mut game, "survey"), Err(Error::Disabled));
    buy(&mut game, "pick").unwrap();
    game.apply(Action::LeaveShop).unwrap();
    assert_eq!(game.view().tools["dart"].charges, 2);
    explore(&mut game, point(7, 0));
    assert_eq!(game.view().currency, 504);
}

#[test]
fn no_guess_accepts_a_trap_board_with_a_deducible_zero_frontier() {
    let mut doc = fixture();
    doc["rules"]["no_guess_mode"] = json!(true);
    doc["rules"]["safe_first_click"] = json!(true);
    doc["rules"]["monsters_enabled"] = json!(false);
    doc["tuning"]["no_guess_max_attempts"] = json!(1);
    let mut game = custom(&doc);
    explore(&mut game, point(8, 7));
    assert_eq!(entity_count(&game, Catalog::Trap, "spikes"), 1);
}

#[test]
fn an_optional_bonus_does_not_change_the_next_field_layout() {
    let mut doc = document(ADVENTURE);
    doc["rules"]["adventurer_movement_required"] = json!(false);
    doc["rules"]["god_mode"] = json!(true);
    let mut direct = custom(&doc);
    let mut via_bonus = custom(&doc);
    initialize(&mut via_bonus);
    explore_stairs(&mut via_bonus, Stair::Bonus);
    time(&mut via_bonus, 25_000).unwrap();
    for game in [&mut direct, &mut via_bonus] {
        explore(game, point(26, 6));
        game.apply(Action::LeaveShop).unwrap();
        explore(game, point(1, 7));
    }
    assert_eq!(direct.view().board, via_bonus.view().board);
}

#[test]
fn ranking_policy_controls_order_capacity_and_activation() {
    let mut doc = document(PURE);
    doc["rules"]["win_condition"] = json!({"kind":"survive","turns":2});
    doc["tuning"]["ranking"] = json!({"limit":1,"order":["turns_asc","elapsed_asc"]});
    let mut slow = custom(&doc);
    let mut fast = custom(&doc);
    let mut scores = persistence::Rankings::new(slow.scope().clone());
    for (run, elapsed) in [(&mut slow, 8), (&mut fast, 1)] {
        time(run, elapsed).unwrap();
        run.apply(Action::Wait).unwrap();
        run.apply(Action::Wait).unwrap();
        assert!(scores.record(run).unwrap());
    }
    assert_eq!(scores.entries().len(), 1);
    assert_eq!(scores.entries()[0].elapsed_ms, Some(1));

    doc["tuning"].as_object_mut().unwrap().remove("ranking");
    let mut game = custom(&doc);
    game.apply(Action::Wait).unwrap();
    game.apply(Action::Wait).unwrap();
    let mut scores = persistence::Rankings::new(game.scope().clone());
    assert!(!scores.record(&game).unwrap());
}

#[test]
fn protections_can_be_disabled_independently_of_hearts() {
    let mut doc = fixture();
    doc["rules"]["shields_enabled"] = json!(false);
    doc["rules"]["rebirth_enabled"] = json!(false);
    doc["rules"]["instant_death"] = json!(true);
    doc["progression"]["levels"]["workshop"]["entry_effects"] = json!([
        {"kind":"grant_shield","amount":7},
        {"kind":"grant_rebirth","amount":4}
    ]);
    let mut game = custom(&doc);
    assert_eq!(game.view().shields, 0);
    assert_eq!(game.view().rebirth, None);
    explore(&mut game, point(2, 0));
    assert_eq!(game.view().status, Status::Lost);
}

#[test]
fn live_reconfiguration_replays_moves_without_a_disabled_timer() {
    let mut previous = run(ADVENTURE);
    let at = previous.view().board.unwrap().adventurer;
    explore(&mut previous, at);
    time(&mut previous, 2350).unwrap();
    let mut doc = document(ADVENTURE);
    doc["rules"]["timer_enabled"] = json!(false);
    let config = Configuration::from_json(&doc.to_string()).unwrap();
    let next = previous
        .reconfigure(&config, previous.scope().seed)
        .unwrap();

    assert_eq!(next.view().elapsed_ms, None);
    assert_eq!(next.view().turns, previous.view().turns);
    assert_eq!(next.view().board, previous.view().board);
    assert_eq!(previous.view().elapsed_ms, Some(2350));
    assert_eq!(
        config.restore(&next.save_json().unwrap()).unwrap().view(),
        next.view()
    );
}
