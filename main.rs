[package]
name = "shahin_rat"
version = "1.0.0"
edition = "2021"

[dependencies]
tokio = { version = "1", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
chrono = "0.4"
aes-gcm = "0.10"
rand = "0.8"
subprocess = "0.2"
log = "0.4"
env_logger = "0.10"

