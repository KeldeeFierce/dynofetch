use std::{
    error::Error,
    io::stdout,
    time::{Duration, Instant},
};

use crossterm::{
    ExecutableCommand, cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    style::Color,
    terminal::{disable_raw_mode, enable_raw_mode},
};
use sysinfo::{Networks, System};

use crate::{
    fetchers::{
        CpuLoadFetcher, DeFetcher, DistroFetcher, KernelFetcher, ManualTerminalFetcher,
        NetworkFetcher, ShellFetcher, TimeFetcher, UptimeFetcher, UserFetcher,
    },
    renderer::DynamicRenderer,
    state::AppState,
};

pub mod errors;
pub mod fetchers;
pub mod logo;
pub mod renderer;
pub mod state;

fn main() -> Result<(), Box<dyn Error>> {
    // let color = Color::Rgb {
    //     r: 204,
    //     g: 255,
    //     b: 229,
    // };
    let logo = Vec::from(logo::LOGO_DYN);
    let color = Color::DarkGreen;
    let mut state = AppState::new();
    let user_fetcher = UserFetcher;
    let distro_fetcher = DistroFetcher;
    let kernel_fetcher = KernelFetcher;
    let shell_fetcher = ShellFetcher;
    let de_fetcher = DeFetcher;
    let terminal_fetcher = ManualTerminalFetcher;
    let uptime_fetcher = UptimeFetcher;
    let time_fetcher = TimeFetcher;
    let mut net_fetcher = NetworkFetcher;

    let mut sys = System::new();
    let mut net = Networks::new();
    let mut cpu_fetcher = CpuLoadFetcher;
    let renderer = DynamicRenderer::new(color, logo::LOGO_WIDTH, logo::LOGO_HEIGHT);
    let _ = state.populate_user(&user_fetcher);
    let _ = state.populate_distro(&distro_fetcher);
    let _ = state.populate_kernel(&kernel_fetcher);
    let _ = state.populate_shell(&shell_fetcher);
    let _ = state.populate_de(&de_fetcher);
    let _ = state.populate_terminal(&terminal_fetcher);
    let mut logo_iter = logo.iter().cycle();
    let update_rate = Duration::from_millis(100);

    let mut last_time_update = Instant::now();
    let mut last_cpu_update = Instant::now();
    let mut last_uptime_update = Instant::now();
    let mut last_net_update = Instant::now();

    let _ = state.update_cpu_load(&mut cpu_fetcher, &mut sys);
    let _ = state.update_uptime(&uptime_fetcher);
    let _ = state.update_time(&time_fetcher);
    let _ = state.update_network(&mut net_fetcher, &mut net);

    enable_raw_mode()?;
    loop {
        if last_time_update.elapsed() >= Duration::from_secs(1) {
            state.update_time(&time_fetcher)?;
            last_time_update = Instant::now();
        }

        if last_cpu_update.elapsed() >= Duration::from_secs(1) {
            state.update_cpu_load(&mut cpu_fetcher, &mut sys)?;
            last_cpu_update = Instant::now();
        }

        if last_uptime_update.elapsed() >= Duration::from_secs(1) {
            state.update_uptime(&uptime_fetcher)?;
            last_uptime_update = Instant::now();
        }

        if last_net_update.elapsed() >= Duration::from_secs(1) {
            state.update_network(&mut net_fetcher, &mut net)?;
            last_net_update = Instant::now();
        }

        let frame = logo_iter.next().ok_or("no enogh frames for animation")?;
        renderer.render(&state, frame)?;

        // enable_raw_mode().unwrap();
        if event::poll(update_rate)?
            && let Event::Key(key) = event::read()?
            && key.kind.is_press()
        {
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,

                _ => (),
            }
            break;
        }
        // disable_raw_mode().unwrap();

        // thread::sleep(Duration::from_millis(100));
    }

    disable_raw_mode()?;
    stdout().execute(cursor::Show)?;

    Ok(())
}
