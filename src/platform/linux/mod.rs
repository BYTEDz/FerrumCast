// src/platform/linux/mod.rs
// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2025 AZHAR ZOUHIR / BYTEDz

pub mod display;
pub mod portal;

use anyhow::Result;
use gstreamer as gst;
use std::sync::Arc;
use tokio::sync::broadcast::Sender;
use tracing::{error, info, warn};

use crate::config::StreamConfig;
use crate::input::MouseInput;
use crate::ipc::OutboundMessage;
use crate::loc;
use crate::pipeline::encoders::VideoEncoder;
use crate::platform::{DisplayServer, PlatformBackend, VideoSourceDescriptor};
use display::LinuxDisplayEnvironment;

pub struct LinuxBackend {
    display_env: LinuxDisplayEnvironment,
    pub portal_capture: Option<Arc<portal::PortalCapture>>,
}

impl LinuxBackend {
    pub async fn new(
        initial_token: Option<String>,
        outbound_tx: Sender<OutboundMessage>,
        audio_only: bool,
    ) -> Result<Self> {
        let display_env = LinuxDisplayEnvironment::probe();

        let portal_capture = if display_env == LinuxDisplayEnvironment::Wayland && !audio_only {
            let token_path = Self::resolve_token_file_path();
            let effective_token = initial_token.or_else(|| {
                std::fs::read_to_string(&token_path)
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            });

            let had_token = effective_token.is_some();
            let capture_result =
                portal::request_screencast(effective_token, Some(outbound_tx.clone())).await;

            let capture_result = match capture_result {
                Ok(c) => Ok(c),
                Err(ref e) if had_token => {
                    warn!(
                        "{}: {}. Purging cached token and requesting fresh permission.",
                        loc::MSG_SAVED_TOKEN_INVALID,
                        e
                    );
                    let _ = std::fs::remove_file(&token_path);
                    portal::request_screencast(None, Some(outbound_tx.clone())).await
                }
                Err(e) => Err(e),
            };

            match capture_result {
                Ok(c) => {
                    if let Some(ref t) = c.restore_token {
                        info!("{}: {:?}", loc::MSG_SAVED_TOKEN_PERSISTING, token_path);
                        if let Some(parent) = token_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = std::fs::write(&token_path, t);
                        let _ = outbound_tx
                            .send(OutboundMessage::PortalTokenGenerated { token: t.clone() });
                        println!("PORTAL_TOKEN_SAVED: {}", t);
                    }
                    Some(Arc::new(c))
                }
                Err(e) => {
                    error!("{}: {}", loc::MSG_PORTAL_FAILED, e);
                    None
                }
            }
        } else {
            None
        };

        info!("{}", loc::MSG_BACKEND_INITIALIZED);
        Ok(Self {
            display_env,
            portal_capture,
        })
    }

    pub fn resolve_token_file_path() -> std::path::PathBuf {
        if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
            std::path::PathBuf::from(config_home).join("ferrumcast.token")
        } else if let Ok(home) = std::env::var("HOME") {
            std::path::PathBuf::from(home)
                .join(".config")
                .join("ferrumcast.token")
        } else {
            std::path::PathBuf::from("/tmp/ferrumcast.token")
        }
    }
}

impl PlatformBackend for LinuxBackend {
    fn detect_display_server(&self) -> DisplayServer {
        self.display_env.to_display_server()
    }

    fn build_video_source(
        &self,
        cfg: &StreamConfig,
        encoder: &dyn VideoEncoder,
    ) -> VideoSourceDescriptor {
        let is_nvenc = encoder.is_nvenc();

        let (preferred_converter, preferred_memory_feature) = if is_nvenc {
            (
                "glupload ! glcolorconvert".to_string(),
                Some("video/x-raw(memory:GLMemory)"),
            )
        } else {
            ("videoconvert n-threads=0".to_string(), None)
        };

        let queue_cap = if encoder.is_zero_latency_capable() {
            "queue max-size-buffers=1 max-size-bytes=0 max-size-time=0 leaky=downstream"
        } else {
            "queue max-size-buffers=3 max-size-bytes=0 max-size-time=33000000"
        };

        let pipeline_fragment = if let Some(ref portal) = self.portal_capture {
            format!(
                "pipewiresrc fd={} path={} do-timestamp=true always-copy=true keepalive-time=1000 ! {}",
                portal.fd, portal.node_id, queue_cap
            )
        } else if self.display_env == LinuxDisplayEnvironment::Wayland {
            format!("videotestsrc is-live=true ! {}", queue_cap)
        } else {
            format!(
                "ximagesrc use-damage=true show-pointer={} do-timestamp=true ! {}",
                if cfg.show_cursor { "true" } else { "false" },
                queue_cap
            )
        };

        VideoSourceDescriptor {
            pipeline_fragment,
            preferred_memory_feature,
            preferred_converter,
            raw_caps_filter: None,
        }
    }

    fn build_audio_source(&self, _cfg: &StreamConfig) -> String {
        match resolve_audio_monitor_device() {
            Some(device) => {
                info!("Resolved Linux audio monitor device: {}", device);
                let escaped = device.replace('\\', "\\\\").replace('"', "\\\"");
                format!(
                    "pulsesrc device=\"{}\" buffer-time=10000 latency-time=10000",
                    escaped
                )
            }
            None => {
                warn!("Could not resolve a PulseAudio/PipeWire sink monitor; falling back to default pulsesrc");
                "pulsesrc buffer-time=10000 latency-time=10000".to_string()
            }
        }
    }

    fn handle_mouse_input(&self, input: &MouseInput) {
        tracing::debug!(
            "Linux mouse input received for kernel uinput dispatcher: {:?}",
            input
        );
    }

    fn post_pipeline_start(&self, _pipeline: &gst::Pipeline) -> Result<()> {
        Ok(())
    }

    fn pre_pipeline_stop(&self) {}
}

fn query_command_stdout(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn resolve_default_sink() -> Option<String> {
    if let Some(sink) = query_command_stdout("pactl", &["get-default-sink"]) {
        if !sink.is_empty() && sink != "@DEFAULT_SINK@" {
            return Some(sink);
        }
    }
    let info = query_command_stdout("pactl", &["info"])?;
    for line in info.lines() {
        if let Some(rest) = line.strip_prefix("Default Sink:") {
            let sink = rest.trim();
            if !sink.is_empty() && sink != "@DEFAULT_SINK@" {
                return Some(sink.to_string());
            }
        }
    }
    None
}

fn resolve_audio_monitor_device() -> Option<String> {
    let preferred_monitor = resolve_default_sink().map(|sink| {
        if sink.ends_with(".monitor") {
            sink
        } else {
            format!("{}.monitor", sink)
        }
    });

    if let Some(sources_out) = query_command_stdout("pactl", &["list", "short", "sources"]) {
        let monitors: Vec<String> = sources_out
            .lines()
            .filter_map(|line| line.split_whitespace().nth(1))
            .filter(|name| name.ends_with(".monitor"))
            .map(|name| name.to_string())
            .collect();

        if let Some(ref pref) = preferred_monitor {
            if monitors.iter().any(|m| m == pref) {
                return Some(pref.clone());
            }
            warn!(
                "Default sink monitor '{}' not found in active sources; falling back to detected monitor",
                pref
            );
        }

        if let Some(real_monitor) = monitors.iter().find(|m| *m != "auto_null.monitor") {
            return Some(real_monitor.clone());
        }
        if let Some(any_monitor) = monitors.into_iter().next() {
            return Some(any_monitor);
        }
    }

    preferred_monitor
}