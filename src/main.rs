use std::error::Error;
use std::fs;

mod app;

fn main() -> Result<(), Box<dyn Error>> {
    let data = fs::read("Path to data")?;

    let mut app = app::App::new();
    app.file_name = Some("Some path to data".to_string());
    app.data = Some(data);
    app.run();

    Ok(())
}