use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fmt;
use std::sync::LazyLock;

pub const SCHEMA: &str = include_str!("../config/schema.json");

const SPAWN_CATALOGS: [&str; 4] = ["traps", "obstacles", "monsters", "loot"];

static VALIDATOR: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    let schema = serde_json::from_str(SCHEMA).expect("configuration schema must be JSON");
    jsonschema::validator_for(&schema).expect("configuration schema must be valid")
});

/// Validates a complete v1 document without external schema or asset lookups.
pub fn validate(input: &str) -> Result<Value, String> {
    let mut parser = serde_json::Deserializer::from_str(input);
    de::Deserializer::deserialize_any(&mut parser, UniqueKeys)
        .map_err(|error| error.to_string())?;
    parser.end().map_err(|error| error.to_string())?;

    let config = serde_json::from_str(input).map_err(|error| error.to_string())?;
    VALIDATOR.validate(&config).map_err(|error| {
        let path = error.instance_path().to_string();
        format!("{}: {error}", if path.is_empty() { "/" } else { &path })
    })?;
    validate_links(&config)?;
    Ok(config)
}

struct UniqueKeys;

impl<'de> Visitor<'de> for UniqueKeys {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("JSON without duplicate keys")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut keys = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key.clone()) {
                return Err(de::Error::custom(format!("duplicate key {key:?}")));
            }
            map.next_value_seed(UniqueKeys)?;
        }
        Ok(())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<(), A::Error> {
        while sequence.next_element_seed(UniqueKeys)?.is_some() {}
        Ok(())
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<(), E> {
        Ok(())
    }
    fn visit_i64<E: de::Error>(self, _: i64) -> Result<(), E> {
        Ok(())
    }
    fn visit_u64<E: de::Error>(self, _: u64) -> Result<(), E> {
        Ok(())
    }
    fn visit_f64<E: de::Error>(self, _: f64) -> Result<(), E> {
        Ok(())
    }
    fn visit_str<E: de::Error>(self, _: &str) -> Result<(), E> {
        Ok(())
    }
    fn visit_unit<E: de::Error>(self) -> Result<(), E> {
        Ok(())
    }
}

impl<'de> de::DeserializeSeed<'de> for UniqueKeys {
    type Value = ();

    fn deserialize<D: de::Deserializer<'de>>(self, parser: D) -> Result<(), D::Error> {
        parser.deserialize_any(self)
    }
}

pub(crate) fn object(value: &Value) -> &Map<String, Value> {
    value.as_object().expect("checked by schema")
}

pub(crate) fn array(value: &Value) -> &[Value] {
    value.as_array().expect("checked by schema")
}

pub(crate) fn id(value: &Value) -> &str {
    value.as_str().expect("checked by schema")
}

pub(crate) fn number(value: &Value) -> u64 {
    // All integer fields used here are schema-bounded and exactly representable.
    value
        .as_u64()
        .unwrap_or_else(|| value.as_f64().expect("checked by schema") as u64)
}

fn reference(catalog: &Value, value: &Value, path: &str) -> Result<(), String> {
    let key = id(value);
    catalog
        .get(key)
        .map(|_| ())
        .ok_or_else(|| format!("{path}: unknown ID {key:?}"))
}

fn effects(tools: &Value, list: &Value, path: &str) -> Result<(), String> {
    for (index, effect) in array(list).iter().enumerate() {
        if let Some(tool) = effect.get("tool") {
            reference(tools, tool, &format!("{path}/{index}/tool"))?;
        }
    }
    Ok(())
}

fn validate_links(config: &Value) -> Result<(), String> {
    let tools = &config["tools"];
    let tuning = &config["tuning"];
    if number(&tuning["starting_hearts"]) > number(&tuning["max_hearts"]) {
        return Err("/tuning/starting_hearts: exceeds max_hearts".into());
    }
    for (key, tool) in object(tools) {
        if number(&tool["starting_charges"]) > number(&tool["capacity"]) {
            return Err(format!("/tools/{key}/starting_charges: exceeds capacity"));
        }
        if number(&tool["charges_per_use"]) > number(&tool["capacity"]) {
            return Err(format!("/tools/{key}/charges_per_use: exceeds capacity"));
        }
        effects(tools, &tool["effects"], &format!("/tools/{key}/effects"))?;
    }
    for (key, loot) in object(&config["loot"]) {
        effects(tools, &loot["effects"], &format!("/loot/{key}/effects"))?;
    }
    for (key, shop) in object(&config["shops"]) {
        for (offer_id, offer) in object(&shop["offers"]) {
            effects(
                tools,
                &offer["effects"],
                &format!("/shops/{key}/offers/{offer_id}/effects"),
            )?;
        }
    }

    let progression = &config["progression"];
    if let Some(cadence) = progression.get("shop_interval") {
        reference(
            &config["shops"],
            &cadence["shop"],
            "/progression/shop_interval/shop",
        )?;
    }
    let levels = &progression["levels"];
    let start = &progression["start"];
    reference(levels, start, "/progression/start")?;
    if levels[id(start)]["kind"] == "bonus" {
        return Err("/progression/start: a bonus needs an entry field".into());
    }
    for (key, level) in object(levels) {
        validate_level(config, key, level)?;
    }
    let mut pending = vec![id(start)];
    let mut reached = BTreeSet::new();
    while let Some(key) = pending.pop() {
        if reached.insert(key) {
            pending.extend(
                object(&levels[key]["transitions"])
                    .values()
                    .filter_map(Value::as_str),
            );
        }
    }
    if let Some(key) = object(levels)
        .keys()
        .find(|key| !reached.contains(key.as_str()))
    {
        return Err(format!("/progression/levels/{key}: unreachable from start"));
    }
    Ok(())
}

fn validate_level(config: &Value, key: &str, level: &Value) -> Result<(), String> {
    let base = format!("/progression/levels/{key}");
    reference(&config["themes"], &level["theme"], &format!("{base}/theme"))?;
    if !level["shop"].is_null() {
        reference(&config["shops"], &level["shop"], &format!("{base}/shop"))?;
    }
    for field in ["entry_effects", "completion_effects"] {
        effects(&config["tools"], &level[field], &format!("{base}/{field}"))?;
    }
    let levels = &config["progression"]["levels"];
    for (event, target) in object(&level["transitions"]) {
        if !target.is_null() {
            let path = format!("{base}/transitions/{event}");
            reference(levels, target, &path)?;
            let target_is_bonus = levels[id(target)]["kind"] == "bonus";
            if (event == "bonus" && !target_is_bonus)
                || (event != "bonus" && target_is_bonus && level["kind"] != "bonus")
            {
                return Err(format!(
                    "{path}: a bonus branch must enter through a bonus transition"
                ));
            }
        }
    }
    if !level["board"].is_null() {
        validate_board(config, level, &base)?;
    }
    Ok(())
}

fn validate_board(config: &Value, level: &Value, base: &str) -> Result<(), String> {
    let board = &level["board"];
    let width = number(&board["width"]);
    let height = number(&board["height"]);
    let mut occupied = BTreeSet::new();
    let mut occupy = |point: &Value, path: &str| {
        let (x, y) = (number(&point["x"]), number(&point["y"]));
        if x >= width || y >= height {
            return Err(format!("{path}: coordinates outside the board"));
        }
        if !occupied.insert((x, y)) {
            return Err(format!("{path}: coordinates already occupied"));
        }
        Ok(())
    };
    for name in ["start", "exit"] {
        if !board[name].is_null() {
            occupy(&board[name], &format!("{base}/board/{name}"))?;
        }
    }
    for (index, placement) in array(&board["placements"]).iter().enumerate() {
        let path = format!("{base}/board/placements/{index}");
        reference(
            &config[id(&placement["catalog"])],
            &placement["entity"],
            &format!("{path}/entity"),
        )?;
        occupy(&placement["at"], &format!("{path}/at"))?;
    }
    let goal =
        level["win_condition"].as_object().map_or(
            &config["rules"]["win_condition"],
            |_| &level["win_condition"],
        );
    let exit_needed = goal["kind"] == "reach_exit" || level["transitions"].get("exit").is_some();
    let reserved = u64::from(board["start"].is_null())
        + u64::from(exit_needed && board["exit"].is_null())
        + u64::from(level["transitions"].get("bonus").is_some());
    let mut available = (width * height)
        .checked_sub(occupied.len() as u64 + reserved)
        .ok_or_else(|| format!("{base}/board: no space for required entrances and exits"))?;
    let mut traps = 0;
    for catalog in SPAWN_CATALOGS {
        for (entity, count) in object(&level["spawns"][catalog]) {
            let path = format!("{base}/spawns/{catalog}/{entity}");
            if config[catalog].get(entity).is_none() {
                return Err(format!("{path}: unknown ID {entity:?}"));
            }
            let count = number(count);
            available = available.checked_sub(count).ok_or_else(|| {
                format!("{path}: placements and spawn counts exceed available board cells")
            })?;
            if catalog == "traps" {
                traps += count;
            }
        }
    }
    if config["rules"]["safe_first_click"] == true
        && config["rules"]["adventurer_movement_required"] == true
    {
        let radius = number(&config["tuning"]["safe_start_radius"]);
        let safe_axis = |size, axis: &str| {
            if board["start"].is_null() {
                return std::cmp::min(2 * radius + 1, size);
            }
            let start = number(&board["start"][axis]);
            std::cmp::min(start + radius + 1, size) - start.saturating_sub(radius)
        };
        let safe_area = safe_axis(width, "x") * safe_axis(height, "y");
        let mut maximum = width * height - safe_area;
        if !board["start"].is_null() {
            let start = &board["start"];
            let safe = |x: u64, y: u64| {
                number(&start["x"]).abs_diff(x) <= radius
                    && number(&start["y"]).abs_diff(y) <= radius
            };
            maximum -= occupied.iter().filter(|&&(x, y)| !safe(x, y)).count() as u64;
            for (index, placement) in array(&board["placements"]).iter().enumerate() {
                let at = &placement["at"];
                if placement["catalog"] == "traps" && safe(number(&at["x"]), number(&at["y"])) {
                    return Err(format!(
                        "{base}/board/placements/{index}/at: trap inside the safe start"
                    ));
                }
            }
        } else if array(&board["placements"])
            .iter()
            .any(|placement| placement["catalog"] == "traps")
        {
            return Err(format!(
                "{base}/board/start: safe start with fixed traps requires a fixed start"
            ));
        }
        if traps > maximum {
            return Err(format!(
                "{base}/spawns/traps: trap count exceeds cells outside the safe start"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const ADVENTURE: &str = include_str!("../config/presets/adventure-classic.json");
    const SANDBOX: &str = include_str!("../config/presets/sandbox-custom.json");

    #[test]
    fn bundled_presets_are_valid() {
        for preset in [
            ADVENTURE,
            include_str!("../config/presets/minesweeper-pure.json"),
            include_str!("../config/presets/hardcore-abyss.json"),
            SANDBOX,
        ] {
            validate(preset).expect("preset must validate");
        }
    }

    #[test]
    fn rejects_invalid_shape_and_duplicate_fields() {
        let duplicate = ADVENTURE.replacen(
            "\"schema_version\": 1",
            "\"schema_version\": 2, \"schema_version\": 1",
            1,
        );
        assert!(validate(&duplicate).unwrap_err().contains("duplicate key"));
        let mut preset = validate(ADVENTURE).unwrap();
        preset["schema_version"] = json!(2);
        assert!(
            validate(&preset.to_string())
                .unwrap_err()
                .contains("/schema_version")
        );
        preset["schema_version"] = json!(1);
        preset["rules"]["unknown_rule"] = json!(true);
        assert!(
            validate(&preset.to_string())
                .unwrap_err()
                .contains("unknown_rule")
        );
        assert!(validate("{} trailing").is_err());
    }

    #[test]
    fn rejects_broken_links_and_unsafe_placements() {
        let mut preset = validate(ADVENTURE).unwrap();
        preset["shops"]["depot"]["offers"]["pick"]["effects"][0]["tool"] = json!("unknown");
        assert!(
            validate(&preset.to_string())
                .unwrap_err()
                .contains("/shops/depot/offers/pick/effects/0/tool")
        );

        let mut preset = validate(ADVENTURE).unwrap();
        preset["progression"]["levels"]["foothills"]["transitions"]["bonus"] = json!("cistern");
        assert!(
            validate(&preset.to_string())
                .unwrap_err()
                .contains("/transitions/bonus")
        );

        let mut preset = validate(SANDBOX).unwrap();
        preset["progression"]["levels"]["workshop"]["board"]["placements"][0]["at"] =
            json!({"x": 3, "y": 2});
        assert!(
            validate(&preset.to_string())
                .unwrap_err()
                .contains("trap inside the safe start")
        );
    }
}
