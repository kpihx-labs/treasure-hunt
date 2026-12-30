//! Browser bridge. The only interface is the engine action and view protocol.
use crate::game::adventure::{Action, Configuration, Run};
use serde::Deserialize;
use serde_json::{Value, json};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[derive(Default)]
struct Bridge {
    run: Option<Run>,
}

thread_local! {
    static BRIDGE: RefCell<Bridge> = RefCell::default();
}

#[derive(Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
enum Request {
    Configure {
        config: String,
        seed: String,
        replay: bool,
    },
    Play {
        action: Action,
    },
}

impl Bridge {
    fn dispatch(&mut self, request: Request) -> Result<Value, String> {
        match request {
            Request::Configure {
                config,
                seed,
                replay,
            } => {
                let seed = seed
                    .parse()
                    .map_err(|_| "Seed must be an unsigned 64-bit integer")?;
                let config = Configuration::from_json(&config)?;
                let run = match (replay, &self.run) {
                    (true, Some(previous)) => previous.reconfigure(&config, seed),
                    _ => config.start(Some(seed)),
                }
                .map_err(|error| error.to_string())?;
                self.run = Some(run);
                Ok(json!({ "view": self.run.as_ref().map(Run::view), "events": [] }))
            }
            Request::Play { action } => {
                let run = self.run.as_mut().ok_or("Start an expedition first")?;
                let events = run.apply(action).map_err(|error| error.to_string())?;
                Ok(json!({ "view": run.view(), "events": events }))
            }
        }
    }
}

#[wasm_bindgen]
pub fn exchange(request: &str) -> String {
    BRIDGE.with_borrow_mut(|bridge| {
        serde_json::from_str(request)
            .map_err(|error| error.to_string())
            .and_then(|request| bridge.dispatch(request))
            .unwrap_or_else(|error| json!({ "error": error }))
            .to_string()
    })
}
