use super::board::{diamond_distance, square_distance};
use super::*;

impl Run {
    pub(super) fn toggle_flag(&mut self, at: Point) -> Result<(), Error> {
        if self.config.tuning("flags_enabled") != true {
            return Err(Error::Disabled);
        }
        let board = self.board();
        let i = board.index(at)?;
        if self.config.rule("adventurer_movement_required") && !board.visible(&self.config, i) {
            return Err(Error::OutOfReach);
        }
        if board.tiles[i].revealed {
            return Err(Error::InvalidTarget);
        }
        let tile = &mut self.board_mut().tiles[i];
        tile.flagged = !tile.flagged;
        Ok(())
    }

    pub(super) fn explore(
        &mut self,
        at: Point,
        level: &Value,
        events: &mut Vec<Event>,
    ) -> Result<Option<Stair>, Error> {
        let config = self.config.clone();
        let board = self.board();
        let i = board.index(at)?;
        if config.rule("adventurer_movement_required")
            && i != board.adventurer
            && !board
                .neighbors(
                    board.adventurer,
                    number(config.tuning("move_neighbors")) == 8,
                )
                .any(|j| i == j)
        {
            return Err(Error::OutOfReach);
        }
        if board.tiles[i].flagged && config.tuning("allow_move_on_flags") != true {
            return Err(Error::Blocked);
        }
        if !board.ready {
            let name = self.progress.stage.id.clone();
            self.board_mut().populate(&config, &name, i)?;
            let start = self.board().adventurer;
            for effect in array(&level["entry_effects"])
                .iter()
                .filter(|e| board_effect(e))
            {
                self.apply_effect(effect, &[start]);
            }
        }
        if self.board().tiles[i].blocked(&config) {
            if self.board().tiles[i].has_monster() {
                self.monster_damage(i, events);
                return Ok(None);
            }
            return Err(Error::Blocked);
        }
        self.board_mut().adventurer = i;
        self.board_mut().tiles[i].flagged = false;
        self.discover(i, true, events);
        Ok(self.board().tiles[i].stair)
    }

    pub(super) fn chord(&mut self, at: Point, events: &mut Vec<Event>) -> Result<(), Error> {
        if !self.config.rule("chording_enabled") {
            return Err(Error::Disabled);
        }
        let board = self.board();
        let i = board.index(at)?;
        if !board.ready {
            return Err(Error::FirstRevealRequired);
        }
        if self.config.rule("adventurer_movement_required")
            && i != board.adventurer
            && !board
                .neighbors(
                    board.adventurer,
                    number(self.config.tuning("move_neighbors")) == 8,
                )
                .any(|j| i == j)
        {
            return Err(Error::OutOfReach);
        }
        let clue = board.clue(&self.config, i);
        if !board.tiles[i].revealed || clue == 0 {
            return Err(Error::InvalidTarget);
        }
        let neighbors: Vec<_> = board.adjacent(&self.config, i).collect();
        let flags = neighbors
            .iter()
            .filter(|&&j| board.tiles[j].flagged)
            .count();
        if usize::from(clue) != flags {
            return Err(Error::InvalidTarget);
        }
        for j in neighbors {
            let tile = &self.board().tiles[j];
            if !tile.revealed && !tile.flagged && !tile.blocked(&self.config) {
                self.discover(j, false, events);
                if self.progress.status == Status::Lost {
                    break;
                }
            }
        }
        Ok(())
    }

    fn discover(&mut self, i: usize, landed: bool, events: &mut Vec<Event>) {
        let config = self.config.clone();
        let board = self.board_mut();
        let at = board.point(i);
        let tile = &mut board.tiles[i];
        let entity = tile.entity.clone();
        tile.revealed = true;
        if let Some(entity) = entity {
            let definition = config.catalog(entity.catalog, &entity.id);
            match entity.catalog {
                Catalog::Trap if !entity.spent => {
                    tile.entity.as_mut().expect("trap").spent = definition["single_use"] == true;
                    events.push(Event::TrapTriggered {
                        at,
                        trap: entity.id.to_string(),
                    });
                    self.damage(number(&definition["damage"]), events);
                    return;
                }
                Catalog::Monster => {
                    if landed {
                        self.monster_damage(i, events);
                    }
                    return;
                }
                Catalog::Loot if landed || !config.rule("adventurer_movement_required") => {
                    tile.entity = None;
                    events.push(Event::Collected {
                        at,
                        loot: entity.id.to_string(),
                    });
                    self.apply_effects(&definition["effects"], &[i]);
                }
                _ => {}
            }
        }
        self.board_mut().reveal_safe(&config, i);
    }

    fn monster_damage(&mut self, i: usize, events: &mut Vec<Event>) {
        let board = self.board();
        let entity = board.tiles[i].entity.as_ref().expect("monster");
        let amount = number(&self.config.catalog(Catalog::Monster, &entity.id)["damage"]);
        events.push(Event::MonsterAttacked {
            at: board.point(i),
            monster: entity.id.to_string(),
        });
        self.damage(amount, events);
    }

    pub(super) fn move_monsters(&mut self, events: &mut Vec<Event>) {
        let config = self.config.clone();
        if !config.rule("monsters_enabled") || !self.board().ready {
            return;
        }
        let turn = self.progress.stage.turns;
        let board = self.board();
        let player = board.adventurer;
        let position = board.point(player);
        let monsters: Vec<_> = board
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| tile.has_monster())
            .map(|(i, _)| i)
            .collect();
        for i in monsters {
            let board = self.board();
            let entity = board.tiles[i].entity.as_ref().expect("scheduled monster");
            let monster = config.catalog(Catalog::Monster, &entity.id);
            let period = number(&monster["movement_period"]);
            if i == player || monster["behavior"] == "stationary" || !turn.is_multiple_of(period) {
                continue;
            }
            let mut candidates: Vec<_> = board
                .neighbors(i, number(config.tuning("move_neighbors")) == 8)
                .filter(|&j| board.tiles[j].entity.is_none() && board.tiles[j].stair.is_none())
                .collect();
            // The player can stand on a spent trap or staircase, so allow attacks
            // against that position separately from empty destination cells.
            if board
                .neighbors(i, number(config.tuning("move_neighbors")) == 8)
                .any(|j| j == player)
                && !candidates.contains(&player)
            {
                candidates.push(player);
            }
            if candidates.is_empty() {
                continue;
            }
            let next = if monster["behavior"] == "pursue" {
                let current = diamond_distance(board.point(i), position);
                let next = candidates
                    .into_iter()
                    .min_by_key(|&j| (diamond_distance(board.point(j), position), j))
                    .expect("candidate");
                if diamond_distance(board.point(next), position) >= current {
                    continue;
                }
                next
            } else {
                let index = ((turn / period) % candidates.len() as u64) as usize;
                candidates[index]
            };
            if next == player {
                self.monster_damage(i, events);
                if self.progress.status == Status::Lost {
                    return;
                }
            } else {
                let board = self.board_mut();
                board.tiles[next].entity = board.tiles[i].entity.take();
            }
        }
    }

    fn damage(&mut self, amount: u64, events: &mut Vec<Event>) {
        if amount == 0 || self.config.rule("god_mode") {
            return;
        }
        let p = &mut self.progress;
        let absorbed = p.shields.min(amount);
        if absorbed > 0 {
            p.shields -= absorbed;
            events.push(Event::ShieldAbsorbed { amount: absorbed });
        }
        let remaining = amount - absorbed;
        let hearts = self.config.rule("hearts_enabled");
        let instant = self.config.rule("instant_death");
        if remaining == 0 || (!hearts && !instant) {
            return;
        }
        events.push(Event::Damaged { amount: remaining });
        if hearts {
            p.hearts = if instant {
                0
            } else {
                p.hearts.saturating_sub(remaining)
            };
        }
        if instant || p.hearts == 0 {
            if let Some(restore) = p.rebirth.take() {
                if hearts {
                    p.hearts = restore.min(p.max_hearts);
                }
                events.push(Event::Reborn);
            } else {
                self.finish(Status::Lost, events);
            }
        }
    }

    pub(super) fn tool_stock(&self, key: &str, tool: &Value) -> ToolStock {
        let charges = if tool["persistence"] == "level" {
            &self.progress.stage.local_charges
        } else {
            &self.progress.run_charges
        };
        ToolStock {
            charges: charges.get(key).copied().unwrap_or_default(),
            capacity: number(&tool["capacity"]).saturating_add(
                self.progress
                    .capacity_upgrades
                    .get(key)
                    .copied()
                    .unwrap_or_default(),
            ),
        }
    }

    fn charges_mut(&mut self, key: &str, tool: &Value) -> &mut u64 {
        let charges = if tool["persistence"] == "level" {
            &mut self.progress.stage.local_charges
        } else {
            &mut self.progress.run_charges
        };
        charges.entry(key.to_owned()).or_default()
    }

    pub(super) fn use_tool(
        &mut self,
        key: &str,
        at: Option<Point>,
        events: &mut Vec<Event>,
    ) -> Result<(), Error> {
        let config = self.config.clone();
        let tool = config.rules["tools"].get(key).ok_or(Error::UnknownTool)?;
        if !config.rule("tools_enabled")
            || tool["enabled"] != true
            || !array(&tool["effects"])
                .iter()
                .any(|effect| self.effect_enabled(effect))
        {
            return Err(Error::Disabled);
        }
        let board = self.board();
        if !board.ready {
            return Err(Error::FirstRevealRequired);
        }
        let origin = board.point(board.adventurer);
        let target_kind = id(&tool["target"]);
        let at = match (target_kind, at) {
            ("self", None) => origin,
            ("self", Some(at)) if at == origin => at,
            ("self", _) | (_, None) => return Err(Error::InvalidTarget),
            (_, Some(at)) => at,
        };
        let target = board.index(at)?;
        if config.rule("adventurer_movement_required")
            && (u64::from(square_distance(at, origin)) > number(&tool["range"])
                || !board.visible(&config, target))
        {
            return Err(Error::OutOfReach);
        }
        let entity = board.tiles[target].entity.as_ref();
        match target_kind {
            "monster" if !board.tiles[target].has_monster() => return Err(Error::InvalidTarget),
            "obstacle" if !entity.is_some_and(|e| e.catalog == Catalog::Obstacle) => {
                return Err(Error::InvalidTarget);
            }
            _ => {}
        }
        if let Some(entity) = entity {
            let tags = &config.catalog(entity.catalog, &entity.id)["tags"];
            if !array(&tool["required_tags"])
                .iter()
                .all(|tag| tags.as_array().is_some_and(|tags| tags.contains(tag)))
            {
                return Err(Error::InvalidTarget);
            }
        }
        let cost = number(&tool["charges_per_use"]);
        let charges = self.tool_stock(key, tool).charges;
        if !config.rule("infinite_tools") && (charges == 0 || charges < cost) {
            return Err(Error::InsufficientCharges);
        }
        let radius = number(&tool["radius"]) as u16;
        let cells: Vec<_> = (0..board.tiles.len())
            .filter(|&i| {
                let p = board.point(i);
                match id(&tool["area"]) {
                    "square" => square_distance(at, p) <= radius,
                    "diamond" => diamond_distance(at, p) <= radius,
                    "cross" => (at.x == p.x || at.y == p.y) && square_distance(at, p) <= radius,
                    _ => unreachable!("validated area"),
                }
            })
            .collect();

        if !config.rule("infinite_tools") && cost > 0 {
            *self.charges_mut(key, tool) -= cost;
        }
        events.push(Event::ToolUsed {
            tool: key.to_owned(),
            at,
        });
        self.apply_effects(&tool["effects"], &cells);
        Ok(())
    }

    pub(super) fn apply_effects(&mut self, effects: &Value, cells: &[usize]) {
        for effect in array(effects) {
            self.apply_effect(effect, cells);
        }
    }

    pub(super) fn apply_effect(&mut self, effect: &Value, cells: &[usize]) {
        let config = self.config.clone();
        let kind = id(&effect["kind"]);
        if board_effect(effect) {
            let Some(board) = self
                .progress
                .stage
                .board
                .as_mut()
                .filter(|board| board.ready)
            else {
                return;
            };
            for &i in cells {
                let tile = &mut board.tiles[i];
                match kind {
                    "reveal" => {
                        tile.revealed = true;
                        tile.flagged = false;
                    }
                    "remove" => {
                        let targets = array(&effect["targets"]);
                        let targets_kind = |key| targets.iter().any(|target| target == key);
                        if tile
                            .entity
                            .as_ref()
                            .is_some_and(|e| targets_kind(e.catalog.key()))
                        {
                            tile.entity = None;
                            tile.flagged = false;
                        }
                        if targets_kind("cover") {
                            tile.revealed = true;
                            tile.flagged = false;
                        }
                    }
                    "mark_traps" if config.tuning("flags_enabled") == true => {
                        if !tile.revealed
                            && tile
                                .entity
                                .as_ref()
                                .is_some_and(|e| e.catalog == Catalog::Trap && !e.spent)
                        {
                            tile.flagged = true;
                        }
                    }
                    "damage_monsters" => {
                        if let Some(monster) = tile
                            .entity
                            .as_mut()
                            .filter(|e| e.catalog == Catalog::Monster)
                        {
                            monster.health =
                                monster.health.saturating_sub(number(&effect["amount"]));
                            if monster.health == 0 {
                                tile.entity = None;
                            }
                        }
                    }
                    _ => {}
                }
            }
            return;
        }
        let amount = number(&effect["amount"]);
        let p = &mut self.progress;
        match kind {
            "heal" if config.rule("hearts_enabled") => {
                p.hearts = p.hearts.saturating_add(amount).min(p.max_hearts)
            }
            "increase_max_hearts" if config.rule("hearts_enabled") => {
                p.max_hearts = p.max_hearts.saturating_add(amount);
            }
            "grant_currency" => {
                let multiplier = p.stage.multiplier.or(p.multiplier).unwrap_or(1);
                let reward = amount.saturating_mul(multiplier);
                p.currency = p.currency.saturating_add(reward);
                p.stage.earned = p.stage.earned.saturating_add(reward);
            }
            "grant_shield" if config.rule("shields_enabled") => {
                p.shields = p.shields.saturating_add(amount);
            }
            "grant_rebirth" if config.rule("rebirth_enabled") => p.rebirth = Some(amount),
            "currency_multiplier" => {
                if effect["duration"] == "level" {
                    p.stage.multiplier = Some(amount);
                } else {
                    p.multiplier = Some(amount);
                }
            }
            "grant_tool" | "increase_tool_capacity" if config.rule("tools_enabled") => {
                let key = id(&effect["tool"]);
                let tool = &config.rules["tools"][key];
                if tool["enabled"] != true {
                    return;
                }
                if kind == "increase_tool_capacity" {
                    let upgrade = p.capacity_upgrades.entry(key.to_owned()).or_default();
                    *upgrade = upgrade.saturating_add(amount);
                } else {
                    let capacity = self.tool_stock(key, tool).capacity;
                    let charges = self.charges_mut(key, tool);
                    *charges = charges.saturating_add(amount).min(capacity);
                }
            }
            _ => {}
        }
    }

    fn effect_enabled(&self, effect: &Value) -> bool {
        match id(&effect["kind"]) {
            "heal" | "increase_max_hearts" => self.config.rule("hearts_enabled"),
            "grant_tool" | "increase_tool_capacity" => {
                self.config.rule("tools_enabled")
                    && self.config.rules["tools"][id(&effect["tool"])]["enabled"] == true
            }
            "grant_shield" => self.config.rule("shields_enabled"),
            "grant_rebirth" => self.config.rule("rebirth_enabled"),
            "mark_traps" => self.config.tuning("flags_enabled") == true,
            _ => true,
        }
    }

    fn offer<'a>(&'a self, key: &'a str, offer: &'a Value) -> Option<Offer<'a>> {
        if offer["enabled"] != true
            || !array(&offer["effects"])
                .iter()
                .any(|e| !board_effect(e) && self.effect_enabled(e))
        {
            return None;
        }
        let bought = self
            .progress
            .stage
            .purchases
            .get(key)
            .copied()
            .unwrap_or_default();
        let remaining =
            (!offer["stock"].is_null()).then(|| number(&offer["stock"]).saturating_sub(bought));
        Some(Offer {
            id: key,
            label: id(&offer["label"]),
            price: number(&offer["price"])
                .saturating_add(number(&offer["price_step"]).saturating_mul(bought)),
            remaining,
            effects: &offer["effects"],
        })
    }

    pub(super) fn offers(&self, shop: &str) -> Vec<Offer<'_>> {
        object(&self.config.rules["shops"][shop]["offers"])
            .iter()
            .filter_map(|(key, value)| self.offer(key, value))
            .collect()
    }

    pub(super) fn buy(
        &mut self,
        shop: &str,
        key: &str,
        events: &mut Vec<Event>,
    ) -> Result<(), Error> {
        let config = self.config.clone();
        let definition = config.rules["shops"][shop]["offers"]
            .get(key)
            .ok_or(Error::UnknownOffer)?;
        let offer = self.offer(key, definition).ok_or(Error::Disabled)?;
        let price = offer.price;
        if offer.remaining == Some(0) {
            return Err(Error::OutOfStock);
        }
        if self.progress.currency < price {
            return Err(Error::InsufficientCurrency);
        }
        self.progress.currency -= price;
        let purchases = self
            .progress
            .stage
            .purchases
            .entry(key.to_owned())
            .or_default();
        *purchases = purchases.saturating_add(1);
        events.push(Event::Bought {
            offer: key.to_owned(),
            price,
        });
        for effect in array(&definition["effects"])
            .iter()
            .filter(|e| !board_effect(e))
        {
            if !self.effect_enabled(effect) {
                continue;
            }
            let kind = id(&effect["kind"]);
            if (kind == "currency_multiplier" && effect["duration"] == "level")
                || (kind == "grant_tool"
                    && config.rules["tools"][id(&effect["tool"])]["persistence"] == "level")
            {
                self.progress.next_field_effects.push(effect.clone());
            } else {
                self.apply_effect(effect, &[]);
            }
        }
        Ok(())
    }
}

fn board_effect(effect: &Value) -> bool {
    matches!(
        id(&effect["kind"]),
        "reveal" | "remove" | "mark_traps" | "damage_monsters"
    )
}
