use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::debug;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Event {
    pub id: Uuid,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl Event {
    pub fn new(event_type: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_type: event_type.into(),
            payload,
            timestamp: chrono::Utc::now(),
        }
    }
}

pub struct EventBus {
    sender: broadcast::Sender<Event>,
    subscribers: Arc<DashMap<String, broadcast::Sender<Event>>>,
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(1024);
        Self {
            sender,
            subscribers: Arc::new(DashMap::new()),
        }
    }

    pub fn publish(&self, event: Event) {
        debug!("Publishing event: {}", event.event_type);
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self, topic: &str) -> broadcast::Receiver<Event> {
        let receiver = self.sender.subscribe();
        self.subscribers
            .insert(topic.to_string(), self.sender.clone());
        receiver
    }

    pub fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
            subscribers: self.subscribers.clone(),
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}