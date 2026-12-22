use ashpd::desktop::screencast::{CursorMode, Screencast, SourceType};
use ashpd::desktop::PersistMode;
use std::os::fd::AsRawFd;
use tokio::sync::oneshot;

/// Ask the portal for a screen or window, record it with gst-launch until `stop` fires,
/// and return the saved file's path. `started` fires once gst-launch is running.
pub async fn record(
    mut stop: oneshot::Receiver<()>,
    started: oneshot::Sender<()>,
) -> Result<String, String> {
    let s = |e: ashpd::Error| e.to_string();
    let proxy = Screencast::new().await.map_err(s)?;
    let session = proxy.create_session().await.map_err(s)?;
    proxy
        .select_sources(
            &session,
            CursorMode::Embedded,
            SourceType::Monitor | SourceType::Window,
            false,
            None,
            PersistMode::DoNot,
        )
        .await
        .map_err(s)?;
    let streams = proxy
        .start(&session, None)
        .await
        .map_err(s)?
        .response()
        .map_err(s)?;
    let node = streams
        .streams()
        .first()
        .ok_or("portal returned no stream")?
        .pipe_wire_node_id();
    let fd = proxy.open_pipe_wire_remote(&session).await.map_err(s)?;

    // Clicked again while the portal dialog was open: treat as cancel.
    if stop.try_recv() != Err(oneshot::error::TryRecvError::Empty) {
        let _ = session.close().await;
        return Err("cancelled".into());
    }

    let path = output_path()?;
    let raw = fd.as_raw_fd();
    let mut cmd = tokio::process::Command::new("gst-launch-1.0");
    cmd.args(pipeline(raw, node, &path));
    // SAFETY: only calls the async-signal-safe fcntl so the child inherits the PipeWire fd.
    unsafe {
        cmd.pre_exec(move || {
            if libc::fcntl(raw, libc::F_SETFD, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| format!("gst-launch-1.0: {e}"))?;
    let _ = started.send(());

    tokio::select! {
        _ = &mut stop => {
            // -e makes gst-launch send EOS on SIGINT so mp4mux writes a playable file.
            if let Some(pid) = child.id() {
                unsafe { libc::kill(pid as i32, libc::SIGINT) };
            }
        }
        _ = child.wait() => {}
    }
    let status = child.wait().await.map_err(|e| e.to_string())?;
    drop(fd);
    let _ = session.close().await;

    if status.success() {
        Ok(path)
    } else {
        Err(format!("gst-launch-1.0 failed ({status}), partial file: {path}"))
    }
}

fn pipeline(fd: i32, node: u32, path: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "-e",
        "pipewiresrc",
        &format!("fd={fd}"),
        &format!("path={node}"),
        "do-timestamp=true",
        "keepalive-time=1000",
        "!",
        "videoconvert",
        "!",
        "video/x-raw,format=I420",
        "!",
        "queue",
        "!",
        "openh264enc",
        "!",
        "h264parse",
        "!",
        "mux.",
        // System audio: the monitor of the current default output (works through pipewire-pulse).
        "pulsesrc",
        "device=@DEFAULT_MONITOR@",
        "!",
        "audioconvert",
        "!",
        "audioresample",
        "!",
        "queue",
        "!",
        "voaacenc",
        "!",
        "aacparse",
        "!",
        "mux.",
        "mp4mux",
        "name=mux",
        "!",
        "filesink",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    args.push(format!("location={path}"));
    args
}

fn output_path() -> Result<String, String> {
    // shortcut: assumes ~/Videos, ignores XDG_VIDEOS_DIR; read user-dirs.dirs if someone relocates it.
    let home = std::env::var("HOME").map_err(|_| "HOME is not set")?;
    let dir = format!("{home}/Videos");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{dir}: {e}"))?;
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    Ok(format!("{dir}/Screencast_{stamp}.mp4"))
}
