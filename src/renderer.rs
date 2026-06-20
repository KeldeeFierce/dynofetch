use std::cmp;
use std::error::Error;
use std::io::Write;
use std::io::stdout;

use crossterm::cursor;
use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::Color;
use crossterm::style::Print;
use crossterm::style::Stylize;
use crossterm::terminal::Clear;
use crossterm::terminal::ClearType;

use crate::state::AppState;

pub struct StaticRenderer {
    delimeter: String,
    color: Color,
}

impl StaticRenderer {
    pub fn new(color: Color) -> Self {
        Self {
            delimeter: "-".to_owned(),
            color,
        }
    }
}

impl StaticRenderer {
    pub fn render(&self, app_state: &AppState) {
        match app_state.get_user() {
            Some(user) => println!("{}", user.with(self.color).bold()),
            None => println!("unknown"),
        }

        let delimeter_len = match app_state.get_user() {
            Some(user) => user.len(),
            None => 7,
        };

        let delimeter = self.delimeter.repeat(delimeter_len);

        println!("{}", delimeter);

        match app_state.get_distro() {
            Some(distro) => println!("{} {}", "Distro:".with(self.color).bold(), distro),
            None => println!("{} unknown", "Distro:".with(self.color).bold()),
        }

        match app_state.get_kernel() {
            Some(kernel) => println!("{} {}", "Kernel:".with(self.color).bold(), kernel),
            None => println!("{} unknown", "Kernel:".with(self.color).bold()),
        }

        match app_state.get_shell() {
            Some(shell) => println!("{} {}", "Shell:".with(self.color).bold(), shell),
            None => println!("{} unknown", "Shell:".with(self.color).bold()),
        }

        match app_state.get_de() {
            Some(de) => println!("{} {}", "DE:".with(self.color).bold(), de),
            None => println!("{} unknown", "DE:".with(self.color).bold()),
        }

        match app_state.get_terminal() {
            Some(term) => println!("{} {}", "Terminal:".with(self.color).bold(), term),
            None => println!("{} unknown", "Termimal:".with(self.color).bold()),
        }

        match app_state.get_cpu_load() {
            Some(cpu_load) => println!("{} {}", "CPU load:".with(self.color).bold(), cpu_load),
            None => println!("{} unknown", "CPU load:".with(self.color).bold()),
        }
    }
}

pub struct DynamicRenderer {
    delimeter: String,
    color: Color,
    // logo: String,
    logo_width: u16,
    logo_height: u16,
}

impl DynamicRenderer {
    pub fn new(color: Color, logo_width: u16, logo_height: u16) -> Self {
        Self {
            delimeter: "-".to_owned(),
            color,
            logo_width,
            logo_height,
        }
    }

    pub fn render(&self, app_state: &AppState, logo: &str) -> Result<(), Box<dyn Error>> {
        let mut stdout = stdout();
        queue!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;
        queue!(stdout, cursor::Hide)?;

        let text_start = self.logo_width + 1;
        let mut top_line = 1;

        let logo_lines = logo.split("\n");

        for (i, line) in logo_lines.enumerate() {
            queue!(stdout, MoveTo(0, i as u16), Print(line.with(self.color)))?;
        }

        // queue!(stdout, MoveTo(0, 0), Print(logo))?;

        match app_state.get_user() {
            Some(user) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{}", user.with(self.color).bold()))
                )?;
                top_line += 1;
            }
            None => {
                queue!(stdout, MoveTo(text_start, top_line), Print("unknown"))?;
                top_line += 1;
            }
        }

        let delimeter_len = match app_state.get_user() {
            Some(user) => user.len(),
            None => 7,
        };

        let delimeter = self.delimeter.repeat(delimeter_len);

        queue!(stdout, MoveTo(text_start, top_line), Print(&delimeter))?;
        top_line += 1;

        match app_state.get_distro() {
            Some(distro) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} {}", "Distro:".with(self.color).bold(), distro))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Distro:".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_kernel() {
            Some(kernel) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} {}", "Kernel:".with(self.color).bold(), kernel))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Kernel:".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_shell() {
            Some(shell) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} {}", "Shell:".with(self.color).bold(), shell))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Shell:".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_de() {
            Some(de) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} {}", "DE:".with(self.color).bold(), de))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "DE:".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_terminal() {
            Some(terminal) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!(
                        "{} {}",
                        "Terminal:".with(self.color).bold(),
                        terminal
                    ))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Terminal:".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        // Dynamic Part
        // CPU
        // TIME
        // UPTIME
        // BATTERY
        // NETWORK
        queue!(stdout, MoveTo(text_start, top_line), Print(&delimeter))?;
        top_line += 1;

        match app_state.get_time() {
            Some(time) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!(
                        "{} {}",
                        "Time: \u{e641}".with(self.color).bold(),
                        time
                    ))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Time: ".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_cpu_load() {
            Some(cpu_load) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!(
                        "{} {}%",
                        "CPU load: \u{f4bc}".with(self.color).bold(),
                        (cpu_load * 100.0).round() / 100.0 //round to 2 decimal places
                    ))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "CPU load:".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_uptime() {
            Some(uptime) => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!(
                        "{} {}",
                        "Uptime: \u{f1ad2}".with(self.color).bold(),
                        uptime
                    ))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Uptime: ".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        match app_state.get_network() {
            Some(network) => {
                let mut up = 0.0;
                let mut down = 0.0;
                let mut up_size = "b";
                let mut down_size = "b";

                // TODO Rewrite it with some bitwise bullshit
                if network.up as f32 / 1024.0 > 1.0 {
                    up = network.up as f32 / 1024.0;
                    up = (up * 100.0).round() / 100.0;
                    up_size = "KiB"
                }

                if network.up as f32 / 1024.0 / 1024.0 > 1.0 {
                    up = network.up as f32 / 1024.0 / 1024.0;
                    up = (up * 100.0).round() / 100.0;
                    up_size = "MiB"
                }

                if network.down as f32 / 1024.0 > 1.0 {
                    down = network.down as f32 / 1024.0;
                    down = (down * 100.0).round() / 100.0;
                    down_size = "KiB"
                }

                if network.down as f32 / 1024.0 / 1024.0 > 1.0 {
                    down = network.down as f32 / 1024.0 / 1024.0;
                    down = (down * 100.0).round() / 100.0;
                    down_size = "MiB"
                }

                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!(
                        "{}{}{}{} {}{}{}",
                        "Network: \u{f06f3} ".with(self.color).bold(),
                        "↑ ".with(self.color),
                        down,
                        down_size,
                        "↓ ".with(self.color),
                        up,
                        up_size,
                    ))
                )?;
                top_line += 1;
            }
            None => {
                queue!(
                    stdout,
                    MoveTo(text_start, top_line),
                    Print(format!("{} unknown", "Network: ".with(self.color).bold()))
                )?;
                top_line += 1;
            }
        }

        top_line += 1;
        queue!(
            stdout,
            MoveTo(text_start, top_line),
            Print(format!(
                "{}{}{}{}{}{}{}{}",
                "███".with(Color::Black),
                "███".with(Color::DarkRed),
                "███".with(Color::DarkGreen),
                "███".with(Color::DarkYellow),
                "███".with(Color::DarkBlue),
                "███".with(Color::DarkMagenta),
                "███".with(Color::DarkCyan),
                "███".with(Color::Grey),
            ))
        )?;
        top_line += 1;

        queue!(
            stdout,
            MoveTo(text_start, top_line),
            Print(format!(
                "{}{}{}{}{}{}{}{}",
                "███".with(Color::DarkGrey),
                "███".with(Color::Red),
                "███".with(Color::Green),
                "███".with(Color::Yellow),
                "███".with(Color::Blue),
                "███".with(Color::Magenta),
                "███".with(Color::Cyan),
                "███".with(Color::White),
            ))
        )?;
        top_line += 1;

        let end_line = cmp::max(self.logo_height, top_line);
        queue!(stdout, MoveTo(0, end_line))?;

        stdout.flush()?;

        Ok(())
    }
}
