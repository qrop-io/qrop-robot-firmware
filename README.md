# qrop-robot-firmware

Embedded firmware for Qrop field robots — written in Rust, targeting ARM-based platforms.

## Robot Types

- **Scout** — Field mapping, weed detection, terrain modeling
- **Weeder** — Precision laser weed elimination
- **Drone** — Aerial multispectral scouting (future)

## Architecture

Each robot runs this firmware as a single binary:

```
┌─────────────────────────────────────┐
│  qrop-robot-firmware                │
│                                     │
│  ┌──────────┐  ┌─────────────────┐  │
│  │ MQTT     │  │ Navigation      │  │
│  │ Client   │  │ (waypoints,     │  │
│  │          │  │  obstacle avoid) │  │
│  └──────────┘  └─────────────────┘  │
│  ┌──────────┐  ┌─────────────────┐  │
│  │ Sensors  │  │ Mission         │  │
│  │ (camera, │  │ Executor        │  │
│  │  GPS,    │  │                 │  │
│  │  IMU)    │  └─────────────────┘  │
│  └──────────┘  ┌─────────────────┐  │
│  ┌──────────┐  │ Telemetry       │  │
│  │ Safety   │  │ Reporter        │  │
│  │ Manager  │  │                 │  │
│  └──────────┘  └─────────────────┘  │
└─────────────────────────────────────┘
         │
         │ MQTT
         ▼
   [Coordinator]
```

## Communication

Communicates with the on-farm coordinator via MQTT. Message schemas defined in [qrop-protocol](https://github.com/qrop-io/qrop-protocol).

## Development

### Prerequisites

- Rust toolchain (`rustup`)
- Cross-compilation target: `rustup target add aarch64-unknown-linux-gnu`

### Build

```bash
cargo build
```

### Cross-compile for ARM64

```bash
cargo build --target aarch64-unknown-linux-gnu
```

### Run (dev mode)

```bash
cargo run -- --coordinator mqtt://localhost:1883 --robot-id scout-001
```
