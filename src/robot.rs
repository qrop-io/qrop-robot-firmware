use std::fmt;
use std::str::FromStr;
use tracing::{info, error};

use crate::mqtt::MqttClient;
use crate::telemetry::TelemetryReporter;

#[derive(Debug, Clone)]
pub enum RobotType {
    Scout,
    Weeder,
    Drone,
}

impl fmt::Display for RobotType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RobotType::Scout => write!(f, "scout"),
            RobotType::Weeder => write!(f, "weeder"),
            RobotType::Drone => write!(f, "drone"),
        }
    }
}

impl FromStr for RobotType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "scout" => Ok(RobotType::Scout),
            "weeder" => Ok(RobotType::Weeder),
            "drone" => Ok(RobotType::Drone),
            _ => Err(format!("Unknown robot type: {}", s)),
        }
    }
}

pub struct Robot {
    pub id: String,
    pub robot_type: RobotType,
    broker_url: String,
}

impl Robot {
    pub fn new(id: String, robot_type: RobotType, broker_url: String) -> Self {
        Self {
            id,
            robot_type,
            broker_url,
        }
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut mqtt = MqttClient::connect(&self.id, &self.broker_url).await?;
        let telemetry = TelemetryReporter::new(self.id.clone(), self.robot_type.clone());

        // Subscribe to command topics for this robot
        let command_topic = format!("qrop/robots/{}/commands/#", self.id);
        mqtt.subscribe(&command_topic).await?;
        info!("Subscribed to {}", command_topic);

        // Announce presence
        let announce = telemetry.heartbeat();
        mqtt.publish(
            &format!("qrop/robots/{}/status", self.id),
            &serde_json::to_string(&announce)?,
        ).await?;
        info!("Announced presence on MQTT");

        // Main loop: process commands and send telemetry
        let mut heartbeat_interval = tokio::time::interval(std::time::Duration::from_secs(5));

        loop {
            tokio::select! {
                event = mqtt.poll() => {
                    match event {
                        Ok(Some(msg)) => {
                            info!(topic = %msg.topic, "Received command");
                            // TODO: dispatch to mission executor
                        }
                        Ok(None) => continue,
                        Err(e) => {
                            error!("MQTT error: {}", e);
                            break;
                        }
                    }
                }
                _ = heartbeat_interval.tick() => {
                    let hb = telemetry.heartbeat();
                    if let Err(e) = mqtt.publish(
                        &format!("qrop/robots/{}/status", self.id),
                        &serde_json::to_string(&hb)?,
                    ).await {
                        error!("Failed to send heartbeat: {}", e);
                    }
                }
            }
        }

        Ok(())
    }
}
