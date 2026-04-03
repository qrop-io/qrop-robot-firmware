use serde::Serialize;

use crate::robot::RobotType;

#[derive(Debug, Serialize)]
pub struct Heartbeat {
    pub robot_id: String,
    pub robot_type: String,
    pub status: String,
    pub timestamp: u64,
    pub battery_pct: u8,
    pub position: Option<GeoPosition>,
}

#[derive(Debug, Serialize)]
pub struct GeoPosition {
    pub lat: f64,
    pub lon: f64,
    pub altitude_m: f32,
    pub heading_deg: f32,
    pub accuracy_m: f32,
}

pub struct TelemetryReporter {
    robot_id: String,
    robot_type: RobotType,
}

impl TelemetryReporter {
    pub fn new(robot_id: String, robot_type: RobotType) -> Self {
        Self { robot_id, robot_type }
    }

    pub fn heartbeat(&self) -> Heartbeat {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Heartbeat {
            robot_id: self.robot_id.clone(),
            robot_type: self.robot_type.to_string(),
            status: "online".to_string(),
            timestamp: now,
            battery_pct: 100, // TODO: read from hardware
            position: None,   // TODO: read from GPS
        }
    }
}
