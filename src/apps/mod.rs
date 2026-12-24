//! Every app lives in its own folder here and is switched on in `client.toml`.
//! This file is the only place that connects them to the rest of the program.

pub mod slides;

use crate::auth::Role;
use crate::config::Config;
use crate::db::Writer;
use crate::error::Result;
use crate::{App};
use axum::Router;

/// What the apps keep in memory while the program runs.
pub struct Running {
    pub slides: slides::Engine,
}

impl Running {
    pub fn new(config: &Config) -> std::result::Result<Self, String> {
        Ok(Self {
            slides: slides::Engine::new(config),
        })
    }
}

pub fn create_tables(w: &Writer) -> Result<()> {
    slides::create_tables(w)?;
    Ok(())
}

pub fn routes(config: &Config) -> Router<App> {
    let mut router = Router::new();
    if config.apps.slides {
        router = router.merge(slides::routes());
    }
    router
}

/// Menu entries of the enabled apps: address, label and the role that sees it.
/// The first one a person may see is their start page.
pub fn menu(config: &Config) -> Vec<(&'static str, &'static str, Role)> {
    let mut menu = Vec::new();
    if config.apps.slides {
        menu.extend(slides::MENU);
    }
    menu
}

pub fn start_jobs(app: &App) {
    if app.config.apps.slides {
        if let Err(e) = slides::after_restart(app) { eprintln!("presentations: {}", e.message); }
    }
}

