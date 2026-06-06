use crate::event::EventBus;
use async_trait::async_trait;
use std::sync::Arc;
use tracing::info;

#[async_trait]
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    async fn initialize(&mut self, event_bus: EventBus) -> eyre::Result<()>;
    async fn shutdown(&mut self) -> eyre::Result<()>;
}

pub struct PluginManager {
    event_bus: EventBus,
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    pub fn new(event_bus: EventBus) -> Self {
        Self {
            event_bus,
            plugins: Vec::new(),
        }
    }

    pub async fn load_plugins(&mut self) -> eyre::Result<()> {
        info!("Loading core plugins...");

        // Placeholder: In future we will dynamically load plugins here
        // For now we just log that the system is ready

        info!("Plugin system initialized (0 plugins loaded in skeleton)");
        Ok(())
    }

    pub fn register_plugin(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }
}