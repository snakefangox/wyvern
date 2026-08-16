mod app;
mod engine;
mod renderer;

use thiserror::Error;
use tracing_subscriber::filter::LevelFilter;
use winit::event_loop::{ControlFlow, EventLoop};

use crate::app::WyvernApp;

fn main() {
    match run() {
        Err(e) => eprintln!("{e:#}"),
        Ok(_) => (),
    }
}

fn run() -> Result<(), WyvError> {
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::INFO)
        .init();

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = WyvernApp::new()?;
    event_loop.run_app(&mut app)?;

    Ok(())
}

#[derive(Error, Debug)]
pub enum WyvError {
    #[error("fatal application error {0}")]
    ApplicationErr(#[from] std::io::Error),
    #[error("Scripting error: {0}")]
    ScriptError(#[from] mlua::Error),
    #[error("Event loop error: {0}")]
    EventLoopError(#[from] winit::error::EventLoopError),
}
