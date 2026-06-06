use crate::event::EventBus;
use eframe::egui;

pub struct NexusApp {
    event_bus: EventBus,
    status: String,
    log_messages: Vec<String>,
}

impl NexusApp {
    pub fn new(event_bus: EventBus) -> Self {
        Self {
            event_bus,
            status: "Nexus Kernel v0.1.0 — Core Online".to_string(),
            log_messages: vec![
                "System initialized".to_string(),
                "Event Bus active".to_string(),
                "Plugin Manager ready".to_string(),
            ],
        }
    }
}

impl eframe::App for NexusApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Nexus Kernel");
            ui.label("AI Mesh Blockchain Orchestration Core");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.colored_label(egui::Color32::GREEN, &self.status);
            });

            ui.separator();
            ui.label("System Log:");

            egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    for msg in &self.log_messages {
                        ui.label(format!("• {}", msg));
                    }
                });

            ui.separator();

            if ui.button("Publish Test Event").clicked() {
                let event = crate::event::Event::new(
                    "test_event",
                    serde_json::json!({"message": "Hello from Nexus UI"}),
                );
                self.event_bus.publish(event);
                self.log_messages.push("Test event published".to_string());
            }

            ui.add_space(20.0);
            ui.label("This is the foundational dashboard for Nexus Kernel.");
            ui.label("Future versions will show mesh status, AI agents, blockchain state, and more.");
        });
    }
}