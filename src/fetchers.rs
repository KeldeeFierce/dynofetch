use std::{
    env,
    error::Error,
    ffi::CStr,
    fs::{self},
    io, mem,
    process::Command,
};

use chrono::Local;
use libc::passwd;
use sysinfo::{Networks, System};
use whoami::hostname;

use crate::{
    errors::UserError,
    state::{StaticFetcher, SysInfoFetcher},
};

pub struct UserFetcher;

impl StaticFetcher<String> for UserFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let user = whoami::username()?;
        let hostname = whoami::hostname()?;
        Ok(user + "@" + &hostname)
    }
}

pub struct UserFetcherLibc;

impl UserFetcherLibc {
    fn get_username(&self) -> Result<String, Box<dyn Error>> {
        let passwd = unsafe {
            let uid = libc::getuid();
            const BUF_SIZE: usize = 16_384;
            let mut buffer = mem::MaybeUninit::<[u8; BUF_SIZE]>::uninit();
            let mut passwd = mem::MaybeUninit::<libc::passwd>::uninit();
            let mut result = mem::MaybeUninit::<*mut libc::passwd>::uninit();

            let ret = libc::getpwuid_r(
                uid,
                passwd.as_mut_ptr(),
                buffer.as_mut_ptr().cast(),
                BUF_SIZE,
                result.as_mut_ptr(),
            );

            if ret != 0 {
                return Err(Box::new(UserError::SystemError(ret)));
            }

            let result = result.assume_init();

            if result.is_null() {
                return Err(Box::new(UserError::NotFound));
            }

            let passwd = passwd.assume_init();

            CStr::from_ptr(passwd.pw_name).to_string_lossy().to_string()
        };

        Ok(passwd)
    }

    fn get_hostname(&self) -> Result<String, Box<dyn Error>> {
        let mut buffer = vec![0u8; 256];

        let ret =
            unsafe { libc::gethostname(buffer.as_mut_ptr() as *mut libc::c_char, buffer.len()) };

        if ret != 0 {
            return Err(Box::new(std::io::Error::last_os_error()));
        }

        let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Ok(String::from_utf8_lossy(&buffer[..len]).to_string())
    }
}

impl StaticFetcher<String> for UserFetcherLibc {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let username = self.get_username().unwrap_or("unknown".to_owned());
        let hostname = self.get_hostname().unwrap_or("unknown".to_owned());

        Ok(format!("{}@{}", username, hostname))
    }
}

pub struct DistroFetcher;

impl StaticFetcher<String> for DistroFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        Ok(whoami::distro()?)
    }
}

pub struct KernelFetcher;

impl StaticFetcher<String> for KernelFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let output = Command::new("uname").arg("-r").output()?;
        let kernel = String::from_utf8_lossy(&output.stdout);
        Ok(kernel.trim().to_string())
    }
}

pub struct ShellFetcher;

impl StaticFetcher<String> for ShellFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let shell = env::var("SHELL")?;
        let shell = shell.split("/").last().ok_or("incorrect shell path")?;
        Ok(shell.to_owned())
    }
}

pub struct DeFetcher;

impl StaticFetcher<String> for DeFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        Ok(whoami::desktop_env().ok_or("Unknown DE")?.to_string())
    }
}

pub struct ManualTerminalFetcher;

//TODO: Refactor this
impl StaticFetcher<String> for ManualTerminalFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let stat = fs::read_to_string("/proc/self/stat")?;
        let stat: Vec<&str> = stat.split_whitespace().collect();

        let shell = stat.get(3).ok_or("wrong stat format")?;

        let stat = fs::read_to_string(format!("/proc/{shell}/stat"))?;
        let stat: Vec<&str> = stat.split_whitespace().collect();

        let term = stat.get(3).ok_or("wrong stat format")?;
        let term_name = fs::read_to_string(format!("/proc/{term}/comm"))?;

        if term_name.contains("tmux") {
            let client_pid = Command::new("tmux")
                .arg("display-message")
                .arg("-p")
                .arg("'#{client_pid}'")
                .output()?;
            let client_pid = String::from_utf8_lossy(&client_pid.stdout).to_string();
            let client_pid = client_pid.trim().replace("'", "");

            let stat = fs::read_to_string(format!("/proc/{client_pid}/stat"))?;
            let stat: Vec<&str> = stat.split_whitespace().collect();

            let shell = stat.get(4).ok_or("wrong stat format")?;

            let stat = fs::read_to_string(format!("/proc/{shell}/stat"))?;
            let stat: Vec<&str> = stat.split_whitespace().collect();

            let term = stat.get(3).ok_or("wrong stat format")?;
            let term_name = fs::read_to_string(format!("/proc/{term}/comm"))?;

            return Ok(term_name.trim().to_owned() + "(tmux)");
        }

        Ok(term_name)
    }
}

pub struct TimeFetcher;

impl StaticFetcher<String> for TimeFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let now = Local::now();
        Ok(now.format("%H:%M:%S").to_string())
    }
}

// pub struct CpuLoadFetcher<'a> {
//     sys: &'a mut System,
// }
//
// impl<'a> CpuLoadFetcher<'a> {
//     pub fn new(sys: &'a mut System) -> Self {
//         Self { sys }
//     }
// }
//
// impl<'a> DynamicFetcher<f32> for CpuLoadFetcher<'a> {
//     fn fetch(&mut self) -> Result<f32, Box<dyn Error>> {
//         self.sys.refresh_cpu_usage();
//         Ok(self.sys.global_cpu_usage())
//     }
// }

pub struct CpuLoadFetcher;

impl SysInfoFetcher<f32, System> for CpuLoadFetcher {
    fn fetch(&mut self, sys: &mut System) -> Result<f32, Box<dyn Error>> {
        sys.refresh_cpu_usage();
        Ok(sys.global_cpu_usage())
    }
}

pub struct UptimeFetcher;

impl UptimeFetcher {
    fn get_uptime(&self) -> Result<usize, Box<dyn Error>> {
        let uptime = fs::read_to_string("/proc/uptime")?;
        Ok(uptime
            .split(" ")
            .next()
            .ok_or("Unknown file format")?
            .split(".")
            .next()
            .ok_or("Unknown file format")?
            .parse::<usize>()?)
    }
}

impl StaticFetcher<String> for UptimeFetcher {
    fn fetch(&self) -> Result<String, Box<dyn Error>> {
        let uptime = self.get_uptime()?;
        let days = uptime / 60 / 60 / 24;
        let hours = uptime / 60 / 60 % 24;
        let minutes = uptime / 60 % 60;
        let seconds = uptime % 60;
        let days_str = match days {
            1 => "1 day, ".to_owned(),
            0 => "".to_owned(),
            _ => format!("{days} days, "),
        };

        let hours_str = match hours {
            1 => "1 hour, ".to_owned(),
            0 => "".to_owned(),
            _ => format!("{hours} hours, "),
        };

        let minutes_str = match minutes {
            1 => "1 minute, ".to_owned(),
            _ => format!("{minutes} minutes, ").to_owned(),
        };

        let seconds_str = match seconds {
            1 => "1 second".to_owned(),
            _ => format!("{seconds} seconds").to_owned(),
        };

        Ok(days_str + &hours_str + &minutes_str + &seconds_str)
    }
}

#[derive(Clone)]
pub struct NetworkSpeed {
    pub up: u64,
    pub down: u64,
}

pub struct NetworkFetcher;

impl SysInfoFetcher<NetworkSpeed, Networks> for NetworkFetcher {
    fn fetch(&mut self, sys: &mut Networks) -> Result<NetworkSpeed, Box<dyn Error>> {
        sys.refresh(true);
        let mut up = 0;
        let mut down = 0;
        for (_, data) in sys.iter() {
            up += data.transmitted();
            down += data.received();
        }

        Ok(NetworkSpeed { up, down })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_static_fetcher {
        ($name: ident, $fetcher: expr, $message: expr) => {
            #[test]
            fn $name() {
                let fetcher = $fetcher;
                let output = fetcher.fetch();
                assert!(output.is_ok());
                println!("{}: {}", $message, output.unwrap());
            }
        };
    }

    test_static_fetcher!(test_fetch_user_libc, UserFetcherLibc, "User_with_libc");
    test_static_fetcher!(test_fetch_user, UserFetcher, "User");
    test_static_fetcher!(test_fetch_distro, DistroFetcher, "Distro");
    test_static_fetcher!(test_fetch_kernel, KernelFetcher, "Kernel");
    test_static_fetcher!(test_fetch_shell, ShellFetcher, "Shell");
    test_static_fetcher!(test_fetch_de, DeFetcher, "DE");
    test_static_fetcher!(test_fetch_terminal, ManualTerminalFetcher, "Terminal");
    test_static_fetcher!(test_fetch_uptime, UptimeFetcher, "Uptime");
    test_static_fetcher!(test_fetch_time, TimeFetcher, "Time");

    fn get_system() -> System {
        sysinfo::System::new()
    }

    macro_rules! test_dynamic_fetcher {
        ($name: ident, $fetcher: ident) => {
            #[test]
            fn $name() {
                let mut system = get_system();
                let mut fetcher = $fetcher;
                let output = fetcher.fetch(&mut system);
                println!("{output:?}");
                assert!(output.is_ok());
            }
        };
    }

    test_dynamic_fetcher!(test_cpu_load_fetcher, CpuLoadFetcher);
}
