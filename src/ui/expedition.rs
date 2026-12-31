//! Terminal adapter for the same adventure views and actions as the browser.
use super::{Frame, Screen, TerminalGuard};
use crate::game::adventure::{Action, Configuration, Feature, Point, Run, Stair, Status};
use crate::scores::adventure::Store;
use crossterm::{
    event::{
        self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
    },
    style::{Color, Stylize},
    terminal,
};
use serde_json::Value;
use std::io;
use std::time::{Duration, Instant};

pub fn run(path: &str, seed: Option<u64>, resume: bool) -> io::Result<()> {
    let source = std::fs::read_to_string(path)?;
    let envelope: Value = serde_json::from_str(&source).map_err(io::Error::other)?;
    let (source, embedded_seed) = if envelope["format"] == "treasure-hunt-config-v1" {
        let config = envelope["config"]
            .as_str()
            .ok_or_else(|| io::Error::other("Missing config"))?;
        let seed = envelope["seed"]
            .as_str()
            .and_then(|seed| seed.parse().ok())
            .ok_or_else(|| io::Error::other("Invalid export seed"))?;
        (config, Some(seed))
    } else {
        (source.as_str(), None)
    };
    let config = Configuration::from_json(source).map_err(io::Error::other)?;
    let seed = seed
        .or(embedded_seed)
        .or_else(|| config.document()["tuning"]["default_seed"].as_u64());
    if resume && seed.is_none() {
        return Err(io::Error::other("--resume requires the original --seed"));
    }
    let seed = seed.unwrap_or_else(rand::random);
    let store = Store::platform();
    let run = if resume {
        store
            .as_ref()
            .map_err(|error| io::Error::other(error.to_string()))?
            .load(&config, seed)?
            .ok_or_else(|| {
                io::Error::other("No saved expedition for this configuration and seed")
            })?
    } else {
        config.start(Some(seed)).map_err(io::Error::other)?
    };
    let mut expedition = Expedition {
        aim: run
            .view()
            .board
            .map(|board| board.adventurer)
            .unwrap_or(Point { x: 0, y: 0 }),
        run,
        lantern_enabled: config.lantern_fog_enabled(),
        config,
        store: store.ok(),
        tool: None,
        offer: 0,
        notice: String::new(),
        origin: Point { x: 0, y: 0 },
        visible: (0, 0),
        cell_width: 2,
    };
    let mut out = io::stdout();
    let _guard = TerminalGuard::enter(&mut out)?;
    let mut screen = Screen::default();
    let interval = Duration::from_secs(1);
    let mut tick = Instant::now();
    let mut timed = false;
    let mut dirty = true;
    loop {
        if timed && tick.elapsed() >= interval {
            expedition.apply(Action::AdvanceTime {
                milliseconds: tick.elapsed().as_millis() as u64,
            });
            tick = Instant::now();
            dirty = true;
        }
        if dirty {
            let (frame, running) = expedition.draw()?;
            if !timed && running {
                tick = Instant::now();
            }
            timed = running;
            screen.present(&mut out, frame)?;
            dirty = false;
        }
        if timed && !event::poll(interval.saturating_sub(tick.elapsed()))? {
            continue;
        }
        match event::read()? {
            Event::Resize(..) => {
                screen.invalidate();
                dirty = true;
            }
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if !expedition.keyboard(key) {
                    break;
                }
                dirty = true;
            }
            Event::Mouse(mouse) if mouse.row >= 3 && mouse.column >= 1 => {
                let x = (mouse.column - 1) / expedition.cell_width;
                let y = mouse.row - 3;
                if x < expedition.visible.0 && y < expedition.visible.1 {
                    let at = Point {
                        x: expedition.origin.x + x,
                        y: expedition.origin.y + y,
                    };
                    dirty = at != expedition.aim;
                    expedition.aim = at;
                    match mouse.kind {
                        MouseEventKind::Down(MouseButton::Left) => {
                            expedition.activate();
                            dirty = true;
                        }
                        MouseEventKind::Down(MouseButton::Right) => {
                            expedition.apply(Action::Flag { at });
                            dirty = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

struct Expedition {
    lantern_enabled: bool,
    run: Run,
    config: Configuration,
    store: Option<Store>,
    aim: Point,
    tool: Option<String>,
    offer: usize,
    notice: String,
    origin: Point,
    visible: (u16, u16),
    cell_width: u16,
}

impl Expedition {
    fn apply(&mut self, action: Action) {
        use crate::game::adventure::Event::*;
        let timer = matches!(action, Action::AdvanceTime { .. });
        match self.run.apply(action) {
            Ok(events) => {
                let mut lines = Vec::new();
                for event in events {
                    let text = match event {
                        Entered { level } | Returned { level } => {
                            if let Some(board) = self.run.view().board {
                                self.aim = board.adventurer;
                            }
                            self.offer = 0;
                            self.tool = None;
                            format!("Entered {}", self.label(&level))
                        }
                        ShopOpened { .. } => "Trading post reached".into(),
                        Bought { price, .. } => format!("Paid {price} gold"),
                        Collected { loot, .. } => format!(
                            "Collected {}",
                            self.config.document()["loot"][loot]["label"]
                                .as_str()
                                .unwrap_or("loot")
                        ),
                        TrapTriggered { trap, .. } => format!("Trap triggered ({trap})"),
                        MonsterAttacked { monster, .. } => format!("Attacked by {monster}"),
                        ToolUsed { tool, .. } => format!("Used {tool}"),
                        ShieldAbsorbed { amount } => format!("Shield absorbed {amount} damage"),
                        Damaged { amount } => format!("Lost {amount} hearts"),
                        Reborn => "Amulet restored your hearts".into(),
                        Finished { status } => {
                            if let Some(store) = &self.store {
                                let _ = store.record(&self.run);
                            }
                            format!("Expedition {status:?}")
                        }
                    };
                    lines.push(text);
                }
                if !timer || !lines.is_empty() {
                    self.notice = lines.join(" · ");
                }
            }
            Err(error) => self.notice = error.to_string(),
        }
    }

    fn label<'a>(&'a self, level: &'a str) -> &'a str {
        self.config.document()["progression"]["levels"][level]["label"]
            .as_str()
            .unwrap_or(level)
    }

    fn activate(&mut self) {
        let action = self
            .tool
            .take()
            .map_or(Action::Explore { at: self.aim }, |tool| Action::UseTool {
                tool,
                at: Some(self.aim),
            });
        self.apply(action);
    }

    fn keyboard(&mut self, key: KeyEvent) -> bool {
        if key.code == KeyCode::Char('q') {
            return false;
        }
        if key.code == KeyCode::Char('v') && key.kind == KeyEventKind::Press {
            self.lantern_enabled = !self.lantern_enabled;
            return true;
        }
        let view = self.run.view();
        if view.shop.is_some() {
            match key.code {
                KeyCode::Up => self.offer = self.offer.saturating_sub(1),
                KeyCode::Down => {
                    self.offer = (self.offer + 1).min(view.offers.len().saturating_sub(1))
                }
                KeyCode::Enter => {
                    if let Some(offer) = view.offers.get(self.offer) {
                        self.apply(Action::Buy {
                            offer: offer.id.into(),
                        });
                    }
                }
                KeyCode::Esc | KeyCode::Char('l') => self.apply(Action::LeaveShop),
                KeyCode::Char('s') => self.save(),
                _ => {}
            }
            return true;
        }
        if let Some(board) = &view.board {
            let delta = match key.code {
                KeyCode::Up => Some((0, -1)),
                KeyCode::Down => Some((0, 1)),
                KeyCode::Left => Some((-1, 0)),
                KeyCode::Right => Some((1, 0)),
                _ => None,
            };
            if let Some((dx, dy)) = delta {
                let targeting = key.modifiers.contains(KeyModifiers::SHIFT)
                    || self.tool.is_some()
                    || self.config.document()["rules"]["adventurer_movement_required"] != true;
                let origin = if targeting {
                    self.aim
                } else {
                    board.adventurer
                };
                let at = Point {
                    x: origin.x.saturating_add_signed(dx).min(board.width - 1),
                    y: origin.y.saturating_add_signed(dy).min(board.height - 1),
                };
                self.aim = at;
                if !targeting && at != origin {
                    self.apply(Action::Explore { at });
                }
                return true;
            }
        }
        match key.code {
            KeyCode::Esc => self.tool = None,
            KeyCode::Enter | KeyCode::Char(' ') => self.activate(),
            KeyCode::Char('f') => self.apply(Action::Flag { at: self.aim }),
            KeyCode::Char('c') => self.apply(Action::Chord { at: self.aim }),
            KeyCode::Char('s') => self.save(),
            KeyCode::Char(k @ '1'..='9') => {
                if let Some(id) = view.tools.keys().nth((k as usize) - ('1' as usize)) {
                    if self.config.document()["tools"][id]["target"] == "self" {
                        self.apply(Action::UseTool {
                            tool: (*id).into(),
                            at: None,
                        });
                    } else {
                        self.tool = Some((*id).into());
                    }
                }
            }
            _ => {}
        }
        true
    }

    fn save(&mut self) {
        self.notice = self.store.as_ref().map_or_else(
            || "Platform storage unavailable".into(),
            |store| {
                store
                    .save(&self.run)
                    .map_or_else(|e| e.to_string(), |()| "Expedition saved".into())
            },
        );
    }

    fn draw(&mut self) -> io::Result<(Frame, bool)> {
        let (width, height) = terminal::size()?;
        let view = self.run.view_with_lantern(self.lantern_enabled);
        let theme = &self.config.document()["themes"][view.theme];
        let mut frame = Frame::new((width, height));
        let line = |frame: &mut Frame, y, text: &str| frame.put(1, y, text, *"".white().style());
        frame.put(
            1,
            0,
            &format!("TREASURE HUNT  /  {}", self.label(view.level)),
            *"".yellow().style(),
        );
        let time = view
            .remaining_ms
            .map(|ms| format!("   {}s left", ms.div_ceil(1000)))
            .unwrap_or_default();
        let hearts = view
            .hearts
            .map(|hp| format!("   Hearts {hp}/{}", view.max_hearts.unwrap_or(hp)))
            .unwrap_or_default();
        line(
            &mut frame,
            1,
            &format!(
                "Floor {}   Gold {}{hearts}{time}   Seed {}",
                view.fields_completed + 1,
                view.currency,
                view.scope.seed
            ),
        );

        if let Some(shop) = view.shop {
            self.visible = (0, 0);
            let label = self.config.document()["shops"][shop]["label"]
                .as_str()
                .unwrap_or(shop);
            line(&mut frame, 3, label);
            let rows = usize::from(height.saturating_sub(7));
            let start = self.offer.saturating_sub(rows.saturating_sub(1));
            for (row, offer) in view.offers.iter().enumerate().skip(start).take(rows) {
                let marker = if row == self.offer { ">" } else { " " };
                let stock = offer
                    .remaining
                    .map_or_else(|| "∞".into(), |n| n.to_string());
                line(
                    &mut frame,
                    4 + (row - start) as u16,
                    &format!(
                        "{marker} {} · {} gold · {stock} in stock",
                        offer.label, offer.price
                    ),
                );
            }
            line(
                &mut frame,
                height.saturating_sub(1),
                "↑↓ select  Enter buy  Esc continue  S save  Q quit",
            );
        } else if let Some(board) = view.board {
            self.cell_width = if board.full_reveal && board.width > width.saturating_sub(2) / 2 {
                1
            } else {
                2
            };
            let cols = (width.saturating_sub(2) / self.cell_width).min(board.width);
            let mode = if board.full_reveal {
                "Full map"
            } else if board.full_reveal_limited {
                "Full map exceeds cell limit"
            } else if board.lantern_lit {
                "Lantern fog"
            } else {
                "Map visibility"
            };
            line(&mut frame, 2, &format!("V view · {mode}"));
            let rows = height.saturating_sub(7).min(board.height);
            let left = self.aim.x.saturating_sub(cols / 2).min(board.width - cols);
            let top = self.aim.y.saturating_sub(rows / 2).min(board.height - rows);
            self.origin = Point { x: left, y: top };
            self.visible = (cols, rows);
            for y in 0..rows {
                for x in 0..cols {
                    let at = Point {
                        x: left + x,
                        y: top + y,
                    };
                    let cell = &board.cells
                        [usize::from(at.y) * usize::from(board.width) + usize::from(at.x)];
                    let tiles = &theme["tiles"];
                    let base =
                        if cell.revealed || (board.full_reveal && !board.awaiting_first_reveal) {
                            &tiles["floor"]
                        } else {
                            &tiles["covered"]
                        };
                    let visual = if at == board.adventurer {
                        &tiles["player"]
                    } else if cell.flagged {
                        &tiles["flag"]
                    } else if let Some(feature) = &cell.feature {
                        match feature {
                            Feature::Stair { stair: Stair::Exit } => &tiles["exit"],
                            Feature::Stair {
                                stair: Stair::Bonus,
                            } => &tiles["bonus_exit"],
                            feature => {
                                let (category, id) = match feature {
                                    Feature::Trap { id, .. } => ("traps", id),
                                    Feature::Obstacle { id } => ("obstacles", id),
                                    Feature::Monster { id, .. } => ("monsters", id),
                                    Feature::Loot { id } => ("loot", id),
                                    Feature::Stair { .. } => unreachable!(),
                                };
                                let visual = self.config.document()[category][*id]["visual"]
                                    .as_str()
                                    .unwrap_or("");
                                theme["visuals"].get(visual).unwrap_or(&tiles["fallback"])
                            }
                        }
                    } else {
                        base
                    };
                    let clue = cell.clue.filter(|value| {
                        *value > 0 && at != board.adventurer && cell.feature.is_none()
                    });
                    let glyph = clue.map_or_else(
                        || {
                            if cell.visible {
                                visual["glyph"]
                                    .as_str()
                                    .unwrap_or(" ")
                                    .chars()
                                    .next()
                                    .unwrap_or(' ')
                            } else {
                                ' '
                            }
                        },
                        |value| char::from(b'0' + value),
                    );
                    let bg = if at == self.aim {
                        Color::DarkCyan
                    } else if !cell.visible {
                        Color::Black
                    } else {
                        color(&base["background"], Color::DarkGrey)
                    };
                    let fg = if clue.is_some() {
                        color(&theme["palette"]["reward"], Color::Yellow)
                    } else {
                        color(&visual["foreground"], Color::White)
                    };
                    frame.put(
                        1 + x * self.cell_width,
                        y + 3,
                        &format!("{glyph:<width$}", width = usize::from(self.cell_width)),
                        *"".with(fg).on(bg).style(),
                    );
                }
            }
            let tools = view
                .tools
                .iter()
                .take(9)
                .enumerate()
                .map(|(i, (id, stock))| {
                    format!(
                        "{}{} {id} {}/{}",
                        if self.tool.as_deref() == Some(id) {
                            "*"
                        } else {
                            ""
                        },
                        i + 1,
                        stock.charges,
                        stock.capacity
                    )
                })
                .collect::<Vec<_>>()
                .join("  ");
            line(&mut frame, height.saturating_sub(3), &tools);
            line(
                &mut frame,
                height.saturating_sub(1),
                "Arrows move  Shift+arrows aim  Enter use  F flag  C chord  S save  Q quit",
            );
        }
        line(&mut frame, height.saturating_sub(2), &self.notice);
        Ok((
            frame,
            view.elapsed_ms.is_some() && view.shop.is_none() && view.status == Status::Playing,
        ))
    }
}

fn color(value: &Value, fallback: Color) -> Color {
    value
        .as_str()
        .and_then(|hex| u32::from_str_radix(hex.strip_prefix('#')?, 16).ok())
        .map_or(fallback, |rgb| Color::Rgb {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
        })
}
