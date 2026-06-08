pub mod common;

use btop_core::collector::SystemCollector;

#[cfg(target_os = "freebsd")]
pub mod freebsd;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "netbsd")]
pub mod netbsd;
#[cfg(target_os = "openbsd")]
pub mod openbsd;

pub fn create_collector() -> Box<dyn SystemCollector> {
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxCollector::new())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacosCollector::new())
    }
    #[cfg(target_os = "freebsd")]
    {
        Box::new(freebsd::FreeBsdCollector::new())
    }
    #[cfg(target_os = "netbsd")]
    {
        Box::new(netbsd::NetBsdCollector::new())
    }
    #[cfg(target_os = "openbsd")]
    {
        Box::new(openbsd::OpenBsdCollector::new())
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        panic!("Unsupported platform")
    }
}
