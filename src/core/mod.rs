use crate::event::EventBus;
use crate::plugin::PluginManager;
use crate::ui::NexusApp;
use tracing::info;

pub struct Nexus {
    pub event_bus: EventBus,
    plugin_manager: PluginManager,
}

impl Nexus {
    pub async fn new() -> eyre::Result<Self> {
        let event_bus = EventBus::new();
        let plugin_manager = PluginManager::new(event_bus.clone());

        Ok(Self {
            event_bus,
            plugin_manager,
        })
    }

    pub async fn run(&mut self) -> eyre::Result<()> {
        info!("Nexus Kernel initialized. Loading plugins...");

        self.plugin_manager.load_plugins().await?;

        info!("Starting Nexus UI...");

        let app = NexusApp::new(self.event_bus.clone());
        let native_options = eframe::NativeOptions::default();

        eframe::run_native(
            "Nexus Kernel",
            native_options,
            Box::new(|_cc| Ok(Box::new(app))),
        )?;

        Ok(())
    }
}