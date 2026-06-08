pub mod clock;
pub mod cpu_box;
pub mod disk_box;
pub mod gauge;
pub mod graph;
pub mod mem_box;
pub mod net_box;
pub mod proc_box;

pub use clock::render as render_clock;
pub use cpu_box::render as render_cpu_box;
pub use disk_box::render as render_disk_box;
pub use gauge::Gauge;
pub use graph::Graph;
pub use mem_box::render as render_mem_box;
pub use net_box::render as render_net_box;
pub use proc_box::render as render_proc_box;
