//! Deterministic adventure engine shared by frontends.

mod board;
mod effects;
pub mod persistence;

use self::board::{Board, Catalog, Tile};
use crate::config::{self, array, id, number, object};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Configuration {
    rules: Arc<Value>,
    fingerprint: String,
}

impl Configuration {
    pub fn from_json(json: &str) -> Result<Self, String> {
        Ok(Self {
            rules: Arc::new(config::validate(json)?),
            fingerprint: blake3::hash(json.as_bytes()).to_hex().to_string(),
        })
    }

    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    pub fn document(&self) -> &Value {
        &self.rules
    }

    pub fn start(&self, seed: Option<u64>) -> Result<Run, Error> {
        let seed = seed
            .or_else(|| {
                let default = &self.rules["tuning"]["default_seed"];
                (!default.is_null()).then(|| number(default))
            })
            .ok_or(Error::SeedRequired)?;
        Run::new(self.clone(), seed)
    }

    pub fn restore(&self, json: &str) -> Result<Run, Error> {
        let save: Save<Vec<Action>> =
            serde_json::from_str(json).map_err(|e| Error::Save(e.to_string()))?;
        if save.version != SAVE_VERSION || save.scope.fingerprint != self.fingerprint {
            return Err(Error::Save("save version or configuration mismatch".into()));
        }
        let mut run = self.start(Some(save.scope.seed))?;
        for action in save.actions {
            run.apply(action)?;
        }
        Ok(run)
    }

    pub fn lantern_fog_enabled(&self) -> bool {
        self.rules["rules"]["lantern_fog_enabled"] != false
    }

    fn max_full_reveal_cells(&self) -> u64 {
        let limit = self.tuning("max_full_reveal_cells");
        if limit.is_null() { 1200 } else { number(limit) }
    }

    fn rule(&self, key: &str) -> bool {
        self.rules["rules"][key] == true
    }

    fn tuning(&self, key: &str) -> &Value {
        &self.rules["tuning"][key]
    }

    fn level(&self, name: &str) -> &Value {
        &self.rules["progression"]["levels"][name]
    }

    fn catalog(&self, catalog: Catalog, name: &str) -> &Value {
        &self.rules[catalog.key()][name]
    }

    fn goal<'a>(&'a self, level: &'a Value) -> &'a Value {
        level["win_condition"]
            .as_object()
            .map_or(
                &self.rules["rules"]["win_condition"],
                |_| &level["win_condition"],
            )
    }

    fn shop_enabled(&self, shop: &str) -> bool {
        self.rule("shop_enabled") && self.rules["shops"][shop]["enabled"] == true
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub fingerprint: String,
    #[serde(with = "seed_text")]
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

impl Point {
    fn from_json(value: &Value) -> Option<Self> {
        (!value.is_null()).then(|| Self {
            x: number(&value["x"]) as u16,
            y: number(&value["y"]) as u16,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Explore { at: Point },
    Flag { at: Point },
    Chord { at: Point },
    UseTool { tool: String, at: Option<Point> },
    Buy { offer: String },
    LeaveShop,
    Wait,
    AdvanceTime { milliseconds: u64 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    SeedRequired,
    Finished,
    Disabled,
    WrongStage,
    OutOfBounds,
    OutOfReach,
    Blocked,
    InvalidTarget,
    FirstRevealRequired,
    InsufficientCharges,
    UnknownTool,
    UnknownOffer,
    OutOfStock,
    InsufficientCurrency,
    Generation(String),
    ShopCycle(String),
    Save(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Generation(level) => write!(f, "cannot generate a valid board for {level:?}"),
            Self::ShopCycle(level) => write!(f, "disabled shops cycle through {level:?}"),
            Self::Save(message) => f.write_str(message),
            other => write!(f, "{other:?}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Entered { level: String },
    Returned { level: String },
    ShopOpened { shop: String },
    Bought { offer: String, price: u64 },
    Collected { at: Point, loot: String },
    TrapTriggered { at: Point, trap: String },
    MonsterAttacked { at: Point, monster: String },
    ToolUsed { tool: String, at: Point },
    ShieldAbsorbed { amount: u64 },
    Damaged { amount: u64 },
    Reborn,
    Finished { status: Status },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stair {
    Exit,
    Bonus,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Feature<'a> {
    Trap { id: &'a str, spent: bool },
    Obstacle { id: &'a str },
    Monster { id: &'a str, health: u64 },
    Loot { id: &'a str },
    Stair { stair: Stair },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CellView<'a> {
    pub visible: bool,
    pub revealed: bool,
    pub flagged: bool,
    pub clue: Option<u8>,
    pub feature: Option<Feature<'a>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BoardView<'a> {
    pub width: u16,
    pub height: u16,
    pub adventurer: Point,
    pub awaiting_first_reveal: bool,
    pub full_reveal: bool,
    pub full_reveal_limited: bool,
    pub lantern_lit: bool,
    /// Row-major order.
    pub cells: Vec<CellView<'a>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ToolStock {
    pub charges: u64,
    pub capacity: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Offer<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub price: u64,
    pub remaining: Option<u64>,
    pub effects: &'a Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct View<'a> {
    pub scope: &'a Scope,
    pub status: Status,
    pub level: &'a str,
    pub theme: &'a str,
    pub board: Option<BoardView<'a>>,
    pub shop: Option<&'a str>,
    pub offers: Vec<Offer<'a>>,
    pub hearts: Option<u64>,
    pub max_hearts: Option<u64>,
    pub shields: u64,
    pub rebirth: Option<u64>,
    pub currency: u64,
    pub tools: BTreeMap<&'a str, ToolStock>,
    pub elapsed_ms: Option<u64>,
    pub remaining_ms: Option<u64>,
    pub turns: u64,
    pub fields_completed: u64,
}

const SAVE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Save<Actions> {
    version: u32,
    scope: Scope,
    actions: Actions,
}

#[derive(Clone, Debug, Default)]
struct Stage {
    id: String,
    board: Option<Board>,
    local_charges: BTreeMap<String, u64>,
    multiplier: Option<u64>,
    earned: u64,
    elapsed_ms: u64,
    turns: u64,
    purchases: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, Default)]
struct Progress {
    stage: Stage,
    bonus_parent: Option<Stage>,
    interlude: Option<(String, String)>,
    visits: BTreeMap<String, u64>,
    next_field_effects: Vec<Value>,
    status: Status,
    hearts: u64,
    max_hearts: u64,
    shields: u64,
    rebirth: Option<u64>,
    currency: u64,
    run_charges: BTreeMap<String, u64>,
    capacity_upgrades: BTreeMap<String, u64>,
    multiplier: Option<u64>,
    elapsed_ms: u64,
    turns: u64,
    fields_completed: u64,
}

pub struct Run {
    config: Configuration,
    scope: Scope,
    progress: Progress,
    actions: Vec<Action>,
}

impl Run {
    fn new(config: Configuration, seed: u64) -> Result<Self, Error> {
        let mut run = Self {
            scope: Scope {
                fingerprint: config.fingerprint.clone(),
                seed,
            },
            progress: Progress {
                hearts: if config.rule("hearts_enabled") {
                    number(config.tuning("starting_hearts"))
                } else {
                    0
                },
                max_hearts: if config.rule("hearts_enabled") {
                    number(config.tuning("max_hearts"))
                } else {
                    0
                },
                currency: number(config.tuning("starting_currency")),
                ..Progress::default()
            },
            config,
            actions: Vec::new(),
        };
        if run.config.rule("tools_enabled") {
            for (key, tool) in object(&run.config.rules["tools"]) {
                if tool["enabled"] == true && tool["persistence"] == "run" {
                    run.progress
                        .run_charges
                        .insert(key.clone(), number(&tool["starting_charges"]));
                }
            }
        }
        let start = id(&run.config.rules["progression"]["start"]).to_owned();
        run.enter(start, &mut Vec::new())?;
        Ok(run)
    }

    /// Rebuild the expedition under a candidate configuration. A failed
    /// replay leaves the original run intact.
    pub fn reconfigure(&self, config: &Configuration, seed: u64) -> Result<Self, Error> {
        let mut candidate = config.start(Some(seed))?;
        for (index, action) in self.actions.iter().enumerate() {
            if matches!(action, Action::AdvanceTime { .. }) && !config.rule("timer_enabled") {
                continue;
            }
            candidate.apply(action.clone()).map_err(|error| {
                Error::Save(format!("Action {} cannot be replayed: {error}", index + 1))
            })?;
        }
        Ok(candidate)
    }

    pub fn scope(&self) -> &Scope {
        &self.scope
    }

    pub fn save_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(&Save {
            version: SAVE_VERSION,
            scope: self.scope.clone(),
            actions: self.actions.as_slice(),
        })
    }

    pub fn view(&self) -> View<'_> {
        self.view_with_lantern(self.config.lantern_fog_enabled())
    }

    /// Display override for the interactive terminal toggle.
    pub fn view_with_lantern(&self, lantern_enabled: bool) -> View<'_> {
        let p = &self.progress;
        let level = self.config.level(&p.stage.id);
        let shop = self.shop();
        let tools = object(&self.config.rules["tools"])
            .iter()
            .filter(|(_, tool)| self.config.rule("tools_enabled") && tool["enabled"] == true)
            .map(|(key, tool)| (key.as_str(), self.tool_stock(key, tool)))
            .collect();
        View {
            scope: &self.scope,
            status: p.status,
            level: &p.stage.id,
            theme: id(&level["theme"]),
            board: shop
                .is_none()
                .then(|| {
                    p.stage
                        .board
                        .as_ref()
                        .map(|b| b.view(&self.config, p.status, lantern_enabled))
                })
                .flatten(),
            shop,
            offers: shop.map(|key| self.offers(key)).unwrap_or_default(),
            hearts: self.config.rule("hearts_enabled").then_some(p.hearts),
            max_hearts: self.config.rule("hearts_enabled").then_some(p.max_hearts),
            shields: p.shields,
            rebirth: p.rebirth,
            currency: p.currency,
            tools,
            elapsed_ms: self.config.rule("timer_enabled").then_some(p.elapsed_ms),
            remaining_ms: self
                .limit_ms()
                .map(|limit| limit.saturating_sub(p.stage.elapsed_ms)),
            turns: p.turns,
            fields_completed: p.fields_completed,
        }
    }

    /// Rejected actions leave the state and replay unchanged.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, Error> {
        if self.progress.status != Status::Playing {
            return Err(Error::Finished);
        }
        let may_transition = match action {
            Action::Flag { .. } | Action::Buy { .. } => false,
            Action::AdvanceTime { milliseconds } => self.limit_ms().is_some_and(|limit| {
                self.progress.stage.elapsed_ms.saturating_add(milliseconds) >= limit
            }),
            _ => true,
        };
        let previous = may_transition.then(|| self.progress.clone());
        let mut events = Vec::new();
        if let Err(error) = self.dispatch(&action, &mut events) {
            if let Some(previous) = previous {
                self.progress = previous;
            }
            return Err(error);
        }
        self.actions.push(action);
        Ok(events)
    }

    fn dispatch(&mut self, action: &Action, events: &mut Vec<Event>) -> Result<(), Error> {
        if let Some(shop) = self.shop().map(str::to_owned) {
            return match action {
                Action::Buy { offer } => self.buy(&shop, offer, events),
                Action::LeaveShop => {
                    if let Some((_, next)) = self.progress.interlude.take() {
                        self.enter(next, events)
                    } else {
                        self.complete("complete", events)
                    }
                }
                _ => Err(Error::WrongStage),
            };
        }
        let config = self.config.clone();
        let level = config.level(&self.progress.stage.id);
        let mut stair = None;
        match action {
            Action::Buy { .. } | Action::LeaveShop => return Err(Error::WrongStage),
            Action::AdvanceTime { milliseconds } => {
                return self.advance_time(*milliseconds, events);
            }
            Action::Flag { at } => return self.toggle_flag(*at),
            Action::Explore { at } => stair = self.explore(*at, level, events)?,
            Action::Chord { at } => self.chord(*at, events)?,
            Action::UseTool { tool, at } => self.use_tool(tool, *at, events)?,
            Action::Wait => {}
        }
        self.progress.turns = self.progress.turns.saturating_add(1);
        self.progress.stage.turns = self.progress.stage.turns.saturating_add(1);
        if self.progress.status == Status::Lost {
            return Ok(());
        }
        if stair == Some(Stair::Bonus) {
            return self.enter_bonus(level, events);
        }
        self.move_monsters(events);
        if self.progress.status == Status::Lost {
            return Ok(());
        }
        if stair == Some(Stair::Exit) && level["transitions"].get("exit").is_some() {
            return self.complete("exit", events);
        }
        let goal = config.goal(level);
        let stage = &self.progress.stage;
        let reached = match id(&goal["kind"]) {
            "reach_exit" => stair == Some(Stair::Exit),
            "reveal_safe" => self.board().ready && self.board().all_safe_revealed(&config),
            "defeat_all_monsters" => {
                self.board().ready && !self.board().tiles.iter().any(Tile::has_monster)
            }
            "collect_currency" => stage.earned >= number(&goal["amount"]),
            "survive" => stage.turns >= number(&goal["turns"]),
            "disabled" => false,
            _ => unreachable!("validated goal"),
        };
        if reached {
            self.complete("complete", events)?;
        }
        Ok(())
    }

    fn adventurer_cell(&self) -> Option<usize> {
        self.progress
            .stage
            .board
            .as_ref()
            .map(|board| board.adventurer)
    }

    fn board(&self) -> &Board {
        self.progress.stage.board.as_ref().expect("field")
    }

    fn board_mut(&mut self) -> &mut Board {
        self.progress.stage.board.as_mut().expect("field")
    }

    fn shop(&self) -> Option<&str> {
        self.progress
            .interlude
            .as_ref()
            .map(|(shop, _)| shop.as_str())
            .or_else(|| {
                self.config.level(&self.progress.stage.id)["shop"]
                    .as_str()
                    .filter(|shop| self.config.shop_enabled(shop))
            })
    }

    fn enter(&mut self, mut name: String, events: &mut Vec<Event>) -> Result<(), Error> {
        let config = self.config.clone();
        let mut skipped = BTreeSet::new();
        loop {
            let level = config.level(&name);
            if let Some(shop) = level["shop"].as_str()
                && !config.shop_enabled(shop)
            {
                if !skipped.insert(name.clone()) {
                    return Err(Error::ShopCycle(name));
                }
                if let Some(next) = level["transitions"]["complete"].as_str() {
                    name = next.to_owned();
                    continue;
                }
                self.progress.stage = Stage {
                    id: name,
                    ..Stage::default()
                };
                self.finish(Status::Won, events);
                return Ok(());
            }
            let visits = self.progress.visits.entry(name.clone()).or_default();
            *visits = visits.saturating_add(1);
            let mut stage = Stage {
                id: name.clone(),
                ..Stage::default()
            };
            if !level["board"].is_null() {
                let mut board = Board::layout(&config, &name, self.scope.seed, *visits);
                if config.rule("adventurer_movement_required") {
                    let start = board.adventurer;
                    board.populate(&config, &name, start)?;
                    board.tiles[start].revealed = true;
                    if config.tuning("flood_reveal") == true && board.clue(&config, start) == 0 {
                        board.reveal_safe(&config, start);
                    }
                }
                stage.board = Some(board);
            }
            if config.rule("tools_enabled") {
                for (key, tool) in object(&config.rules["tools"]) {
                    if tool["enabled"] == true && tool["persistence"] == "level" {
                        stage
                            .local_charges
                            .insert(key.clone(), number(&tool["starting_charges"]));
                    }
                }
            }
            self.progress.stage = stage;
            events.push(Event::Entered { level: name });
            let start_cell = self.adventurer_cell();
            self.apply_effects(&level["entry_effects"], start_cell.as_slice());
            if start_cell.is_some() {
                for effect in std::mem::take(&mut self.progress.next_field_effects) {
                    self.apply_effect(&effect, &[]);
                }
            }
            if let Some(shop) = level["shop"].as_str() {
                events.push(Event::ShopOpened {
                    shop: shop.to_owned(),
                });
            }
            return Ok(());
        }
    }

    fn enter_bonus(&mut self, level: &Value, events: &mut Vec<Event>) -> Result<(), Error> {
        let target = id(&level["transitions"]["bonus"]).to_owned();
        let board = self.board_mut();
        board.tiles[board.adventurer].stair = None;
        self.progress.bonus_parent = Some(std::mem::take(&mut self.progress.stage));
        self.enter(target, events)
    }

    fn complete(&mut self, event: &str, events: &mut Vec<Event>) -> Result<(), Error> {
        let config = self.config.clone();
        let level = config.level(&self.progress.stage.id);
        let at = self.adventurer_cell();
        self.apply_effects(&level["completion_effects"], at.as_slice());
        match id(&level["kind"]) {
            "bonus" => {
                if let Some(next) = level["transitions"][event].as_str() {
                    if config.level(next)["kind"] != "bonus" {
                        self.progress.bonus_parent = None;
                    }
                    self.enter(next.to_owned(), events)
                } else {
                    self.return_from_bonus(events);
                    Ok(())
                }
            }
            kind => {
                if kind == "field" && event != "timeout" {
                    self.progress.fields_completed =
                        self.progress.fields_completed.saturating_add(1);
                }
                let Some(next) = level["transitions"][event].as_str() else {
                    self.finish(Status::Won, events);
                    return Ok(());
                };
                if kind == "field" && event != "timeout" && config.level(next)["kind"] == "field" {
                    let cadence = &config.rules["progression"]["shop_interval"];
                    if let Some(shop) = cadence["shop"].as_str()
                        && config.shop_enabled(shop)
                        && self
                            .progress
                            .fields_completed
                            .is_multiple_of(number(&cadence["every"]))
                    {
                        self.progress.stage.purchases.clear();
                        self.progress.interlude = Some((shop.to_owned(), next.to_owned()));
                        events.push(Event::ShopOpened {
                            shop: shop.to_owned(),
                        });
                        return Ok(());
                    }
                }
                self.enter(next.to_owned(), events)
            }
        }
    }

    fn finish(&mut self, status: Status, events: &mut Vec<Event>) {
        self.progress.status = status;
        events.push(Event::Finished { status });
    }

    fn return_from_bonus(&mut self, events: &mut Vec<Event>) {
        if let Some(parent) = self.progress.bonus_parent.take() {
            self.progress.stage = parent;
            events.push(Event::Returned {
                level: self.progress.stage.id.clone(),
            });
        } else {
            self.finish(Status::Lost, events);
        }
    }

    fn limit_ms(&self) -> Option<u64> {
        let limit = &self.config.level(&self.progress.stage.id)["timer_seconds"];
        (self.config.rule("timer_enabled") && !limit.is_null()).then(|| number(limit) * 1000)
    }

    fn advance_time(&mut self, milliseconds: u64, events: &mut Vec<Event>) -> Result<(), Error> {
        if !self.config.rule("timer_enabled") {
            return Err(Error::Disabled);
        }
        let limit = self.limit_ms();
        let stage = &mut self.progress.stage;
        let delta = limit.map_or(milliseconds, |limit| {
            milliseconds.min(limit.saturating_sub(stage.elapsed_ms))
        });
        stage.elapsed_ms = stage.elapsed_ms.saturating_add(delta);
        self.progress.elapsed_ms = self.progress.elapsed_ms.saturating_add(delta);
        if limit != Some(stage.elapsed_ms) {
            return Ok(());
        }
        let level = self.config.level(&stage.id);
        if level["transitions"].get("timeout").is_some() {
            return self.complete("timeout", events);
        }
        match id(self.config.tuning("timer_expiry")) {
            "lose" => self.finish(Status::Lost, events),
            "complete" => return self.complete("complete", events),
            "return" => self.return_from_bonus(events),
            _ => unreachable!("validated expiry policy"),
        }
        Ok(())
    }
}

mod seed_text {
    use serde::{Deserialize, Deserializer, Serializer, de};

    pub(super) fn serialize<S: Serializer>(seed: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(seed)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(de::Error::custom)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
