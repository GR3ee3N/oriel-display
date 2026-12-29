//! Serve control client requests as one JSON object per packet.
//! The client controls windows and receives remote actions and window events
//! through the protocol in docs/protocol.md.

use crate::kodi::error;
use crate::sockets::{self, Protocol, Server};
use crate::windows::{self, VideoRect, Which};
use oriel_display_protocol as protocol;
use serde_json::{Value, json};
use std::os::fd::{AsRawFd, RawFd};

static SERVER: Server = Server::new(Protocol {
    name: "control client",
    socket: protocol::CONTROL_SOCKET,
    thread: "oriel-display-ctl",
    hello,
    serve,
    gone,
});

pub fn connected() -> bool {
    SERVER.connected()
}

pub fn send(message: Value) {
    if let Some(client) = SERVER.client() {
        sockets::send(client.as_raw_fd(), message.to_string().as_bytes());
    }
}

pub fn start() {
    SERVER.start();
}

pub fn stop() {
    SERVER.stop();
}

fn serve(fd: RawFd) {
    while let Some((bytes, _)) = sockets::receive(fd) {
        match serde_json::from_slice::<Value>(&bytes) {
            Ok(message) => {
                if let Err(why) = handle(&message) {
                    error!("oriel-display: control: {why}: {message}");
                    send(json!({"error": why, "message": message}));
                }
            }
            Err(e) => error!("oriel-display: control: not JSON: {e}"),
        }
    }
}

fn gone() {
    // Close disconnected client windows so they cannot retain Kodi input.
    if !windows::unloading() {
        windows::request_close();
    }
}

fn hello(fd: RawFd) -> bool {
    let version = sockets::receive(fd)
        .and_then(|(bytes, _)| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|m| m.get("hello").and_then(Value::as_u64));
    if version == Some(u64::from(protocol::CONTROL_VERSION)) {
        // Each client starts drawing; an earlier client's draw setting ends with it.
        windows::set_draw(true);
        return sockets::send(fd, json!({"hello": protocol::CONTROL_VERSION}).to_string().as_bytes());
    }
    error!("oriel-display: control client speaks version {version:?}, not {}", protocol::CONTROL_VERSION);
    let refusal = json!({"error": "unsupported version", "hello": protocol::CONTROL_VERSION});
    sockets::send(fd, refusal.to_string().as_bytes());
    false
}

fn which(name: Option<&Value>) -> Result<Which, String> {
    match name.and_then(Value::as_str) {
        Some("browse") => Ok(Which::Browse),
        Some("player") => Ok(Which::Player),
        Some("pip") => Ok(Which::Pip),
        other => Err(format!("unknown window {other:?}")),
    }
}

fn coord(object: &serde_json::Map<String, Value>, field: &str) -> Result<u32, String> {
    let value = object.get(field).ok_or_else(|| format!("video.{field} is required"))?;
    let n = value.as_u64().ok_or_else(|| format!("video.{field} must be a non-negative integer"))?;
    u32::try_from(n).map_err(|_| format!("video.{field} is out of range"))
}

fn video_rect(message: &Value) -> Result<VideoRect, String> {
    let object = message
        .get("video")
        .and_then(Value::as_object)
        .ok_or("pip requires a video object with x, y, width and height")?;
    VideoRect::new(coord(object, "x")?, coord(object, "y")?, coord(object, "width")?, coord(object, "height")?)
}

fn playback_keys(message: &Value) -> Result<bool, String> {
    match message.get("playback_keys") {
        None | Some(Value::Null) => Ok(false),
        Some(value) => value.as_bool().ok_or_else(|| "playback_keys must be true or false".into()),
    }
}

fn handle(message: &Value) -> Result<(), String> {
    if let Some(name) = message.get("open") {
        match which(Some(name))? {
            Which::Pip => windows::open_pip(video_rect(message)?, playback_keys(message)?)?,
            other => windows::open(other, message.get("mark").and_then(Value::as_str))?,
        }
    } else if let Some(name) = message.get("close") {
        windows::close(which(Some(name))?);
    } else if message.get("started").is_some() {
        windows::started();
    } else if let Some(draw) = message.get("draw") {
        windows::set_draw(draw.as_bool().ok_or("draw must be true or false")?);
    } else {
        return Err("unknown message".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pip_video_rect_and_playback_keys() {
        let valid = json!({"open": "pip", "video": {"x": 120, "y": 96, "width": 640, "height": 360}});
        assert_eq!(video_rect(&valid).unwrap(), VideoRect { x: 120, y: 96, width: 640, height: 360 });
        assert!(!playback_keys(&valid).unwrap());

        let with_keys =
            json!({"open": "pip", "video": {"x": 0, "y": 0, "width": 1920, "height": 1080}, "playback_keys": true});
        assert!(playback_keys(&with_keys).unwrap());

        assert!(video_rect(&json!({"open": "pip"})).is_err());
        assert!(video_rect(&json!({"open": "pip", "video": {"x": -1, "y": 0, "width": 640, "height": 360}})).is_err());
        assert!(
            video_rect(&json!({"open": "pip", "video": {"x": 1400, "y": 0, "width": 640, "height": 360}})).is_err()
        );
        assert!(playback_keys(&json!({"open": "pip", "playback_keys": "yes"})).is_err());
    }
}
