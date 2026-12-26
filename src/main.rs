mod dir_reader;
mod config;
mod db;
mod ui;

use config::Config;
use std::fs;
use ui::App;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Reading configs and creating a books dir if not exists
    // TODO: Capability to edit it from the app directly
    let cfg = Config::load_or_create()?;
    fs::create_dir_all(&cfg.books_dir)?;

    let _books_paths = dir_reader::get_files(&cfg.books_dir)?;

    // DB init
    let mut conn = db::init_db()?;
    db::sync_books(&mut conn, &_books_paths)?;
    let _books = db::get_all_books(&conn)?;

    // TUI
    let mut terminal = ratatui::init();
    let res = App::new(_books).run(&mut terminal);
    ratatui::restore();

    res?;
    Ok(())
}
