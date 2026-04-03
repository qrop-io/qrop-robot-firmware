use clap::Parser;
use tracing::{info, warn};

mod mqtt;
mod robot;
mod telemetry;

#[derive(Parser, Debug)]
#[command(name = "qrop-robot", about = "Qrop autonomous farming robot firmware")]
struct Args {
    /// MQTT broker URL
    #[arg(long, default_value = "mqtt://localhost:1883")]
    coordinator: String,

    /// Unique robot identifier
    #[arg(long)]
    robot_id: String,

    /// Robot type: scout, weeder, drone
    #[arg(long, default_value = "scout")]
    robot_type: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    info!(
        robot_id = %args.robot_id,
        robot_type = %args.robot_type,
        coordinator = %args.coordinator,
        "Starting Qrop robot firmware"
    );

    let robot = robot::Robot::new(
        args.robot_id.clone(),
        args.robot_type.parse()?,
        args.coordinator.clone(),
    );

    info!("Connecting to coordinator at {}", args.coordinator);
    robot.run().await?;

    warn!("Robot main loop exited");
    Ok(())
}
