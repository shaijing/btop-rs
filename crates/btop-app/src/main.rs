mod cli;

fn main() {
    use std::{process, sync::Arc, sync::RwLock, sync::atomic::{AtomicBool, Ordering}, thread, time::Duration};
    use tracing::{info, error};

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn"))
        )
        .init();

    let args = cli::parse_args();

    let config = match btop_core::config::Config::load(args.config) {
        Ok(c) => c,
        Err(e) => { error!("Failed to load config: {}", e); process::exit(1); }
    };

    info!("Starting btop v{}", env!("CARGO_PKG_VERSION"));

    let snapshot = Arc::new(RwLock::new(btop_core::types::SystemSnapshot::default()));
    let collector = btop_collect::create_collector();

    // Background data collection thread
    let snap_ref = snapshot.clone();
    let update_ms = config.update_ms;
    let collector_name = collector.name().to_string();
    let running = Arc::new(AtomicBool::new(true));
    let running_ref = running.clone();
    thread::spawn(move || {
        while running_ref.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(update_ms));
            match collector.collect() {
                Ok(new_snapshot) => {
                    if let Ok(mut guard) = snap_ref.write() {
                        *guard = new_snapshot;
                    }
                }
                Err(e) => {
                    tracing::warn!("Collection error in {}: {}", collector_name, e);
                }
            }
        }
    });

    let result = btop_ui::App::run(config, snapshot);
    running.store(false, Ordering::SeqCst);

    match result {
        Ok(()) => info!("btop exited normally"),
        Err(e) => {
            error!("Application error: {}", e);
            process::exit(1);
        }
    }
}