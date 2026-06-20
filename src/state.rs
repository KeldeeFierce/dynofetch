use std::error::Error;

use sysinfo::{Networks, System};

use crate::fetchers::NetworkSpeed;

pub trait StaticFetcher<T> {
    fn fetch(&self) -> Result<T, Box<dyn Error>>;
}

pub trait DynamicFetcher<T> {
    fn fetch(&mut self) -> Result<T, Box<dyn Error>>;
}

pub trait SysInfoFetcher<T, S> {
    fn fetch(&mut self, sys: &mut S) -> Result<T, Box<dyn Error>>;
}

pub struct AppState {
    user: Option<String>,
    distro: Option<String>,
    kernel: Option<String>,
    shell: Option<String>,
    de: Option<String>,
    terminal: Option<String>,
    //
    // uptime: Duration,
    // cpu_usage: f32,
    // mem_usage: f32,
    // net_usage: f32,
    cpu_load: Option<f32>,
    uptime: Option<String>,
    time: Option<String>,
    network: Option<NetworkSpeed>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            user: None,
            distro: None,
            kernel: None,
            shell: None,
            de: None,
            terminal: None,

            cpu_load: None,
            uptime: None,
            time: None,
            network: None,
        }
    }

    pub fn populate_user<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.user = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_user(&self) -> Option<&str> {
        self.user.as_deref()
    }

    pub fn populate_distro<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.distro = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_distro(&self) -> Option<&str> {
        self.distro.as_deref()
    }

    pub fn populate_kernel<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.kernel = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_kernel(&self) -> Option<&str> {
        self.kernel.as_deref()
    }

    pub fn populate_shell<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.shell = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_shell(&self) -> Option<&str> {
        self.shell.as_deref()
    }

    pub fn populate_de<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.de = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_de(&self) -> Option<&str> {
        self.de.as_deref()
    }

    pub fn populate_terminal<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.terminal = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_terminal(&self) -> Option<&str> {
        self.terminal.as_deref()
    }

    // pub fn update_cpu_load<F>(&mut self, fetcher: &mut F) -> Result<(), Box<dyn Error>>
    // where
    //     F: DynamicFetcher<f32>,
    // {
    //     self.cpu_load = Some(fetcher.fetch()?);
    //     Ok(())
    // }

    pub fn update_cpu_load<F>(
        &mut self,
        fetcher: &mut F,
        sys: &mut System,
    ) -> Result<(), Box<dyn Error>>
    where
        F: SysInfoFetcher<f32, System>,
    {
        self.cpu_load = Some(fetcher.fetch(sys)?);
        Ok(())
    }

    pub fn get_cpu_load(&self) -> Option<f32> {
        self.cpu_load
    }

    pub fn get_cpu_load_human_readable(&self) -> Option<String> {
        if let Some(cpu_load) = self.cpu_load {
            return Some(format!("{}%", (cpu_load * 100.0).round() / 100.0));
        }
        None
    }

    pub fn update_uptime<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.uptime = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_uptime(&self) -> Option<&str> {
        self.uptime.as_deref()
    }

    pub fn update_time<F>(&mut self, fetcher: &F) -> Result<(), Box<dyn Error>>
    where
        F: StaticFetcher<String>,
    {
        self.time = Some(fetcher.fetch()?);
        Ok(())
    }

    pub fn get_time(&self) -> Option<&str> {
        self.time.as_deref()
    }

    pub fn update_network<F>(
        &mut self,
        fetcher: &mut F,
        net: &mut Networks,
    ) -> Result<(), Box<dyn Error>>
    where
        F: SysInfoFetcher<NetworkSpeed, Networks>,
    {
        self.network = Some(fetcher.fetch(net)?);
        Ok(())
    }

    pub fn get_network(&self) -> Option<NetworkSpeed> {
        self.network.clone()
    }
}

impl Default for AppState {
    fn default() -> Self {
        AppState::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::fetchers;

    use super::*;

    #[test]
    fn test_get_user() {
        let fetcher = fetchers::UserFetcher;
        let mut state = AppState::new();
        let _ = state.populate_user(&fetcher);
        println!("{:?}", state.user);
        assert!(state.user.is_some())
    }
}
