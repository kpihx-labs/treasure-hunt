use super::*;
use rand_chacha::ChaCha8Rng;
use rand_core::{RngCore, SeedableRng};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Catalog {
    Trap,
    Obstacle,
    Monster,
    Loot,
}

impl Catalog {
    const ALL: [Self; 4] = [Self::Trap, Self::Obstacle, Self::Monster, Self::Loot];

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Trap => "traps",
            Self::Obstacle => "obstacles",
            Self::Monster => "monsters",
            Self::Loot => "loot",
        }
    }

    fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|c| c.key() == key)
            .expect("validated catalog")
    }

    fn enabled(self, config: &Configuration, name: &str) -> bool {
        let entity = config.catalog(self, name);
        entity["enabled"] == true
            && match self {
                Self::Trap => config.rule("traps_enabled"),
                Self::Monster => config.rule("monsters_enabled"),
                Self::Obstacle => match id(&entity["category"]) {
                    "wall" => config.rule("walls_enabled"),
                    "boulder" => config.rule("boulders_enabled"),
                    "other" => true,
                    _ => unreachable!("validated category"),
                },
                Self::Loot => true,
            }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Entity {
    pub(super) catalog: Catalog,
    pub(super) id: Arc<str>,
    // Used only by monsters and traps respectively.
    pub(super) health: u64,
    pub(super) spent: bool,
}

impl Entity {
    fn new(config: &Configuration, catalog: Catalog, id: &str) -> Self {
        Self {
            catalog,
            id: Arc::from(id),
            health: if catalog == Catalog::Monster {
                number(&config.catalog(catalog, id)["health"])
            } else {
                0
            },
            spent: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Tile {
    pub(super) revealed: bool,
    pub(super) flagged: bool,
    pub(super) stair: Option<Stair>,
    pub(super) entity: Option<Entity>,
}

impl Tile {
    pub(super) fn has_monster(&self) -> bool {
        self.entity
            .as_ref()
            .is_some_and(|e| e.catalog == Catalog::Monster)
    }

    fn active_trap(&self) -> bool {
        self.entity
            .as_ref()
            .is_some_and(|e| e.catalog == Catalog::Trap && !e.spent)
    }

    pub(super) fn blocked(&self, config: &Configuration) -> bool {
        self.entity.as_ref().is_some_and(|e| {
            matches!(e.catalog, Catalog::Obstacle | Catalog::Monster)
                && config.catalog(e.catalog, &e.id)["blocks_movement"] == true
        })
    }

    fn blocks_sight(&self, config: &Configuration) -> bool {
        self.entity.as_ref().is_some_and(|e| {
            e.catalog == Catalog::Obstacle
                && config.catalog(e.catalog, &e.id)["blocks_sight"] == true
        })
    }
}

#[derive(Clone, Debug)]
pub(super) struct Board {
    width: u16,
    height: u16,
    seed: [u8; 32],
    pub(super) ready: bool,
    pub(super) adventurer: usize,
    pub(super) tiles: Vec<Tile>,
}

impl Board {
    pub(super) fn layout(config: &Configuration, name: &str, seed: u64, visit: u64) -> Self {
        let layout = &config.level(name)["board"];
        let width = number(&layout["width"]) as u16;
        let height = number(&layout["height"]) as u16;
        let mut hasher = blake3::Hasher::new();
        if layout["seed"].is_null() {
            hasher.update(&seed.to_le_bytes());
            hasher.update(&visit.to_le_bytes());
        } else {
            hasher.update(&number(&layout["seed"]).to_le_bytes());
        }
        hasher.update(name.as_bytes());
        let seed = *hasher.finalize().as_bytes();
        let mut board = Self {
            width,
            height,
            seed,
            ready: false,
            adventurer: 0,
            tiles: vec![Tile::default(); usize::from(width) * usize::from(height)],
        };
        board.adventurer = Point::from_json(&layout["start"]).map_or_else(
            || {
                // Pick a start independently of the generation attempts and fixed placements.
                let mut rng = ChaCha8Rng::from_seed(seed);
                let mut reserved: BTreeSet<_> = array(&layout["placements"])
                    .iter()
                    .filter(|p| {
                        let catalog = Catalog::from_key(id(&p["catalog"]));
                        catalog.enabled(config, id(&p["entity"]))
                    })
                    .filter_map(|p| Point::from_json(&p["at"]))
                    .collect();
                reserved.extend(Point::from_json(&layout["exit"]));
                let candidates: Vec<_> = (0..board.tiles.len())
                    .filter(|&i| !reserved.contains(&board.point(i)))
                    .collect();
                candidates[sample(&mut rng, candidates.len())]
            },
            |at| board.index(at).expect("validated start"),
        );
        board
    }

    pub(super) fn populate(
        &mut self,
        config: &Configuration,
        name: &str,
        first: usize,
    ) -> Result<(), Error> {
        let no_guess = config.rule("no_guess_mode");
        let attempts = if no_guess {
            number(config.tuning("no_guess_max_attempts"))
        } else {
            1
        };
        let mut rng = ChaCha8Rng::from_seed(self.seed);
        // Keep the content stream distinct from the stream used to choose the start.
        rng.set_stream(1);
        for _ in 0..attempts {
            self.tiles.iter_mut().for_each(|tile| {
                *tile = Tile {
                    flagged: tile.flagged,
                    ..Tile::default()
                };
            });
            if self.generate(config, name, first, &mut rng)
                && (!no_guess || self.prove(config, first))
            {
                self.ready = true;
                return Ok(());
            }
        }
        Err(Error::Generation(name.to_owned()))
    }

    fn generate(
        &mut self,
        config: &Configuration,
        name: &str,
        first: usize,
        rng: &mut ChaCha8Rng,
    ) -> bool {
        let level = config.level(name);
        let layout = &level["board"];
        let first = self.point(first);
        let radius = number(config.tuning("safe_start_radius")) as u16;
        let safe =
            |p: Point| config.rule("safe_first_click") && square_distance(p, first) <= radius;
        let mut relocated = Vec::new();
        let exit = Point::from_json(&layout["exit"]);
        if let Some(at) = exit {
            let i = self.index(at).expect("validated exit");
            self.tiles[i].stair = Some(Stair::Exit);
        }
        for placement in array(&layout["placements"]) {
            let catalog = Catalog::from_key(id(&placement["catalog"]));
            let name = id(&placement["entity"]);
            if !catalog.enabled(config, name) {
                continue;
            }
            let at = Point::from_json(&placement["at"]).expect("validated placement");
            let entity = Entity::new(config, catalog, name);
            if catalog == Catalog::Trap && safe(at) {
                relocated.push(entity);
            } else {
                let i = self.index(at).expect("validated placement");
                self.tiles[i].entity = Some(entity);
            }
        }

        let mut available: Vec<_> = (0..self.tiles.len())
            .filter(|&i| {
                i != self.adventurer
                    && self.tiles[i].entity.is_none()
                    && self.tiles[i].stair.is_none()
            })
            .collect();
        for end in (1..available.len()).rev() {
            available.swap(end, sample(rng, end + 1));
        }
        // Place traps first, while all cells outside the protection square are available.
        let mut outside = Vec::new();
        let mut inside = Vec::new();
        for i in available {
            if safe(self.point(i)) {
                inside.push(i);
            } else {
                outside.push(i);
            }
        }
        for (name, count) in object(&level["spawns"]["traps"]) {
            if Catalog::Trap.enabled(config, name) {
                if number(count) > outside.len() as u64 {
                    return false;
                }
                relocated
                    .extend((0..number(count)).map(|_| Entity::new(config, Catalog::Trap, name)));
            }
        }
        if relocated.len() > outside.len() {
            return false;
        }
        for entity in relocated {
            let i = outside.pop().expect("trap cells counted");
            self.tiles[i].entity = Some(entity);
        }
        // Shuffle again to avoid biasing non-trap placements toward the safe area.
        let mut free = inside;
        free.extend(outside);
        for end in (1..free.len()).rev() {
            free.swap(end, sample(rng, end + 1));
        }
        if exit.is_none()
            && (config.goal(level)["kind"] == "reach_exit"
                || level["transitions"].get("exit").is_some())
        {
            let Some(i) = free.pop() else { return false };
            self.tiles[i].stair = Some(Stair::Exit);
        }
        if config.rule("bonus_levels_enabled") && level["transitions"]["bonus"].is_string() {
            let Some(i) = free.pop() else { return false };
            self.tiles[i].stair = Some(Stair::Bonus);
        }

        // Preserve passage to stairs when randomly placing movement blockers.
        // Authored barriers can still deliberately require a tool.
        let protected = if config.rule("adventurer_movement_required") {
            self.stair_routes(config)
        } else if config.rule("safe_first_click") || config.rule("no_guess_mode") {
            BTreeSet::from([self.index(first).expect("first reveal")])
        } else {
            BTreeSet::new()
        };
        let mut deferred = Vec::new();
        let mut passable_spawns = Vec::new();
        for catalog in [Catalog::Obstacle, Catalog::Monster, Catalog::Loot] {
            for (name, count) in object(&level["spawns"][catalog.key()]) {
                if !catalog.enabled(config, name) {
                    continue;
                }
                if config.catalog(catalog, name)["blocks_movement"] != true {
                    passable_spawns.push((catalog, name, number(count)));
                    continue;
                }
                for _ in 0..number(count) {
                    let Some(mut i) = free.pop() else {
                        return false;
                    };
                    while protected.contains(&i) {
                        deferred.push(i);
                        let Some(next) = free.pop() else { return false };
                        i = next;
                    }
                    self.tiles[i].entity = Some(Entity::new(config, catalog, name));
                }
            }
        }
        free.extend(deferred);
        for (catalog, name, count) in passable_spawns {
            for _ in 0..count {
                let Some(i) = free.pop() else { return false };
                self.tiles[i].entity = Some(Entity::new(config, catalog, name));
            }
        }
        true
    }

    fn stair_routes(&self, config: &Configuration) -> BTreeSet<usize> {
        let mut parent = vec![None; self.tiles.len()];
        parent[self.adventurer] = Some(self.adventurer);
        let mut queue = VecDeque::from([self.adventurer]);
        while let Some(i) = queue.pop_front() {
            for j in self.neighbors(i, number(config.tuning("move_neighbors")) == 8) {
                if parent[j].is_none() && !self.tiles[j].blocked(config) {
                    parent[j] = Some(i);
                    queue.push_back(j);
                }
            }
        }
        let mut protected = BTreeSet::new();
        for (mut i, _) in self
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| tile.stair.is_some())
        {
            while let Some(previous) = parent[i] {
                if !protected.insert(i) || i == previous {
                    break;
                }
                i = previous;
            }
        }
        protected
    }

    pub(super) fn point(&self, index: usize) -> Point {
        let width = usize::from(self.width);
        Point {
            x: (index % width) as u16,
            y: (index / width) as u16,
        }
    }

    pub(super) fn index(&self, p: Point) -> Result<usize, Error> {
        if p.x >= self.width || p.y >= self.height {
            return Err(Error::OutOfBounds);
        }
        Ok(usize::from(p.y) * usize::from(self.width) + usize::from(p.x))
    }

    pub(super) fn neighbors(
        &self,
        center: usize,
        diagonals: bool,
    ) -> impl Iterator<Item = usize> + use<> {
        let c = self.point(center);
        let width = self.width;
        let height = self.height;
        (c.y.saturating_sub(1)..=(c.y + 1).min(height - 1)).flat_map(move |y| {
            (c.x.saturating_sub(1)..=(c.x + 1).min(width - 1))
                .filter(move |&x| (x != c.x || y != c.y) && (diagonals || x == c.x || y == c.y))
                .map(move |x| usize::from(y) * usize::from(width) + usize::from(x))
        })
    }

    pub(super) fn adjacent(
        &self,
        config: &Configuration,
        center: usize,
    ) -> impl Iterator<Item = usize> + use<> {
        self.neighbors(center, number(config.tuning("clue_neighbors")) == 8)
    }

    fn clue_trap(&self, config: &Configuration, i: usize) -> bool {
        self.tiles[i].entity.as_ref().is_some_and(|entity| {
            entity.catalog == Catalog::Trap
                && !entity.spent
                && config.catalog(Catalog::Trap, &entity.id)["counts_as_clue"] == true
        })
    }

    pub(super) fn clue(&self, config: &Configuration, center: usize) -> u8 {
        self.adjacent(config, center)
            .filter(|&i| self.clue_trap(config, i))
            .count() as u8
    }

    pub(super) fn reveal_safe(&mut self, config: &Configuration, start: usize) {
        let mut queue = VecDeque::from([start]);
        let mut expanded = vec![false; self.tiles.len()];
        while let Some(i) = queue.pop_front() {
            if expanded[i]
                || self.tiles[i].flagged
                || self.tiles[i].blocked(config)
                || self.tiles[i].active_trap()
                || self.tiles[i].has_monster()
            {
                continue;
            }
            expanded[i] = true;
            self.tiles[i].revealed = true;
            if config.tuning("flood_reveal") == true && self.clue(config, i) == 0 {
                queue.extend(
                    self.adjacent(config, i)
                        .filter(|&n| !self.tiles[n].revealed),
                );
            }
        }
    }

    pub(super) fn all_safe_revealed(&self, config: &Configuration) -> bool {
        self.tiles
            .iter()
            .all(|tile| tile.revealed || tile.active_trap() || tile.blocked(config))
    }

    // Local clue deductions only. Unproved boards exhaust the configured attempt budget.
    // In physical mode a tile must also be reachable from the confirmed safe region.
    fn prove(&self, config: &Configuration, first: usize) -> bool {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Proof {
            Unknown,
            Safe,
            Open,
            Trap,
            Blocked,
        }
        use Proof::*;
        let physical = config.rule("adventurer_movement_required");
        if self.tiles[first].active_trap()
            || self.tiles[first].blocked(config)
            || self
                .tiles
                .iter()
                .enumerate()
                .any(|(i, t)| t.active_trap() && !self.clue_trap(config, i))
        {
            return false;
        }
        let mut proof: Vec<_> = self
            .tiles
            .iter()
            .map(|t| if t.blocked(config) { Blocked } else { Unknown })
            .collect();
        let mut pending = BTreeSet::new();
        proof[first] = Open;
        pending.insert(first);

        while let Some(i) = pending.pop_first() {
            if proof[i] == Safe {
                let reachable = !physical
                    || self
                        .neighbors(i, number(config.tuning("move_neighbors")) == 8)
                        .any(|j| proof[j] == Open);
                if !reachable {
                    continue;
                }
                proof[i] = Open;
            }
            if proof[i] != Open {
                continue;
            }
            if physical {
                // The physical start exposes the same zero frontier as the game.
                for j in self.neighbors(i, number(config.tuning("move_neighbors")) == 8) {
                    if proof[j] == Safe {
                        pending.insert(j);
                    }
                }
            }
            let neighbors = self.adjacent(config, i);
            let mut hidden = Vec::new();
            let mut traps = 0;
            for j in neighbors {
                match proof[j] {
                    Unknown => hidden.push(j),
                    Trap => traps += 1,
                    _ => {}
                }
            }
            let remaining = usize::from(self.clue(config, i)).saturating_sub(traps);
            let inferred = if remaining == 0 {
                Safe
            } else if remaining == hidden.len() {
                Trap
            } else {
                continue;
            };
            for j in hidden {
                proof[j] = inferred;
                if inferred == Safe {
                    if config.tuning("flood_reveal") == true && self.clue(config, i) == 0 {
                        proof[j] = Open;
                    }
                    pending.insert(j);
                }
                pending.extend(self.adjacent(config, j).filter(|&n| proof[n] == Open));
            }
        }
        proof.iter().all(|p| matches!(p, Open | Trap | Blocked))
    }

    pub(super) fn visible(&self, config: &Configuration, i: usize) -> bool {
        if !config.rule("fog_of_war") {
            return true;
        }
        let origin = self.point(self.adventurer);
        let target = self.point(i);
        let radius = number(config.tuning("sight_radius"));
        let dx = u64::from(origin.x.abs_diff(target.x));
        let dy = u64::from(origin.y.abs_diff(target.y));
        if dx * dx + dy * dy > radius * radius {
            return false;
        }
        let (mut x, mut y) = (i32::from(origin.x), i32::from(origin.y));
        let (tx, ty) = (i32::from(target.x), i32::from(target.y));
        let (dx, dy) = ((tx - x).abs(), -(ty - y).abs());
        let (sx, sy) = ((tx - x).signum(), (ty - y).signum());
        let mut error = dx + dy;
        while (x, y) != (tx, ty) {
            let twice = 2 * error;
            if twice >= dy {
                error += dy;
                x += sx;
            }
            if twice <= dx {
                error += dx;
                y += sy;
            }
            if (x, y) != (tx, ty)
                && self.tiles[y as usize * usize::from(self.width) + x as usize]
                    .blocks_sight(config)
            {
                return false;
            }
        }
        true
    }

    pub(super) fn view(
        &self,
        config: &Configuration,
        status: Status,
        lantern_enabled: bool,
    ) -> BoardView<'_> {
        let full_reveal_limited =
            !lantern_enabled && self.tiles.len() as u64 > config.max_full_reveal_cells();
        let full_reveal = !lantern_enabled && !full_reveal_limited;
        let lantern_lit = !full_reveal && config.rule("fog_of_war") && status == Status::Playing;
        let cells = self
            .tiles
            .iter()
            .enumerate()
            .map(|(i, tile)| {
                let visible = !lantern_lit || self.visible(config, i);
                let exposed = (full_reveal && self.ready) || (visible && tile.revealed);
                let revealed = visible && tile.revealed;
                let feature = if visible {
                    tile.entity
                        .as_ref()
                        .and_then(|entity| match entity.catalog {
                            Catalog::Trap if exposed || status == Status::Lost => {
                                Some(Feature::Trap {
                                    id: &entity.id,
                                    spent: entity.spent,
                                })
                            }
                            Catalog::Obstacle => Some(Feature::Obstacle { id: &entity.id }),
                            Catalog::Monster => Some(Feature::Monster {
                                id: &entity.id,
                                health: entity.health,
                            }),
                            Catalog::Loot if exposed => Some(Feature::Loot { id: &entity.id }),
                            _ => None,
                        })
                        .or_else(|| tile.stair.map(|stair| Feature::Stair { stair }))
                } else {
                    None
                };
                CellView {
                    visible,
                    revealed,
                    flagged: visible && tile.flagged,
                    clue: (exposed && !tile.active_trap() && !tile.blocked(config))
                        .then(|| self.clue(config, i)),
                    feature,
                }
            })
            .collect();
        BoardView {
            width: self.width,
            height: self.height,
            adventurer: self.point(self.adventurer),
            awaiting_first_reveal: !self.ready,
            full_reveal,
            full_reveal_limited,
            lantern_lit,
            cells,
        }
    }
}

pub(super) fn square_distance(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

pub(super) fn diamond_distance(a: Point, b: Point) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

fn sample(rng: &mut ChaCha8Rng, count: usize) -> usize {
    let count = u32::try_from(count).expect("board fits u32");
    let threshold = count.wrapping_neg() % count;
    loop {
        let value = rng.next_u32();
        if value >= threshold {
            return (value % count) as usize;
        }
    }
}
