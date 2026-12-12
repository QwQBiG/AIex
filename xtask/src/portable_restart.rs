//! Start the packaged service twice against one isolated, synthetic memory store.

use ai_ex_control::{ControlClient, ControlCommand, ControlPayload};
use ai_ex_domain::{ErrorKind, MemoryEntry, MemoryRequest, MemoryResponse, MemorySource};
use serde_json::{Value, json};
use std::fs;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::process::Child;
use tokio::time::{sleep, timeout};

const NOTE: &str = "便携版离线重启验证";
const TOKEN: &str = "restart.token";
type Result<T> = std::result::Result<T, String>;

pub(crate) async fn verify(service: &Path, evidence: &Path) -> Result<Value> {
    let directory = evidence.join("服务重启 with spaces");
    fs::create_dir(&directory).map_err(|e| e.to_string())?;
    let (original, saved) = run(service, &directory, true).await?;
    let (restarted, restored) = run(service, &directory, false).await?;
    if original == restarted || saved != restored {
        return Err("Expected a new service instance with the original memory entry".into());
    }
    Ok(json!({
        "managedServiceRestart": true, "distinctInstances": true,
        "syntheticNoteRestored": true, "cleanExits": 2,
        "scope": "Packaged service, loopback health fixture and isolated memory only"
    }))
}

fn configuration(control: SocketAddr, fixture: SocketAddr) -> String {
    format!(
        "[model]\nbackend = 'ollama'\n\
         [ollama]\nbase_url = 'http://{fixture}'\nmodel = 'portable-test'\ntimeout_seconds = 5\n\
         [control]\nenabled = true\nbind = '{control}'\ntoken_path = '{TOKEN}'\n\
         [memory]\nenabled = true\npath = 'restart.jsonl'\n\
         [vts]\nenabled = false\n[obs]\nenabled = false\n\
         [tts]\nenabled = false\n[duplex]\nenabled = false\n\
         [plugins]\nenabled = false\n[bilibili]\nenabled = false\n[vision]\nenabled = false\n\
         [safety]\nautomation_enabled = false\naudit_path = 'restart-audit.jsonl'\n"
    )
}

async fn run(service: &Path, directory: &Path, first: bool) -> Result<(String, MemoryEntry)> {
    let token = directory.join(TOKEN);
    crate::control_token::create(&token, false)?;
    let result = launch(service, directory, first).await;
    fs::remove_file(token).map_err(|e| format!("Cannot remove verification token: {e}"))?;
    result
}

async fn launch(service: &Path, directory: &Path, first: bool) -> Result<(String, MemoryEntry)> {
    let bind = || TcpListener::bind((Ipv4Addr::LOCALHOST, 0));
    let health = bind().await.map_err(|e| e.to_string())?;
    let reservation = bind().await.map_err(|e| e.to_string())?;
    let address = reservation.local_addr().map_err(|e| e.to_string())?;
    let config = configuration(address, health.local_addr().map_err(|e| e.to_string())?);
    let name = if first {
        "initial.toml"
    } else {
        "restart.toml"
    };
    super::write_new(&directory.join(name), config.as_bytes())?;
    let token = fs::read_to_string(directory.join(TOKEN)).map_err(|e| e.to_string())?;
    let client = ControlClient::new(&address.to_string(), token.trim(), 65_536)
        .map_err(|_| "Cannot configure the synthetic control client")?;
    let mut command = tokio::process::Command::from(super::isolated_command(service, directory)?);
    command
        .args(["--config", name, "--managed"])
        .env("NO_PROXY", "*")
        .stdin(Stdio::piped())
        .kill_on_drop(true);
    drop(reservation);
    let mut child = command
        .spawn()
        .map_err(|e| format!("Cannot start packaged service: {e}"))?;
    let result = timeout(
        Duration::from_secs(20),
        exercise(&mut child, &health, &client, address.port(), first),
    )
    .await;
    stop(&mut child).await?;
    result.map_err(|_| "Timed out testing managed service restart")?
}

async fn stop(child: &mut Child) -> Result<()> {
    if let Ok(Some(status)) = child.try_wait() {
        return Err(format!(
            "Managed service exited before stdin closed: {status}"
        ));
    }
    drop(child.stdin.take());
    let limit = Duration::from_secs(5);
    if let Ok(Ok(status)) = timeout(limit, child.wait()).await {
        return if status.success() {
            Ok(())
        } else {
            Err(format!("Managed service exited with {status}"))
        };
    }
    // Always reap the specific child, including on a stalled shutdown.
    let _ = child.start_kill();
    timeout(limit, child.wait())
        .await
        .map_err(|_| "Timed out reaping the packaged service")?
        .map_err(|e| format!("Cannot reap the packaged service: {e}"))?;
    Err("Managed service did not exit cleanly after closing its input".into())
}

// Startup probes the configured backend once. Answer only the local health
// request. No real model address, model weights or credentials are needed.
async fn answer_health(listener: &TcpListener) -> Result<()> {
    let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
    let mut request = [0; 4096];
    let mut used = 0;
    while !request[..used].windows(4).any(|bytes| bytes == b"\r\n\r\n") {
        let n = stream
            .read(&mut request[used..])
            .await
            .map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("Missing or oversized local health request".into());
        }
        used += n;
    }
    if !request[..used].starts_with(b"GET /api/tags HTTP/1.1\r\n") {
        return Err("Unexpected request to the local health fixture".into());
    }
    stream
        .write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n\
          {\"models\":[{\"name\":\"portable-test\"}]}",
        )
        .await
        .map_err(|e| e.to_string())
}

fn owns_listener(child: &mut Child, port: u16) -> Result<bool> {
    if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
        return Err(format!("Managed service exited early: {status}"));
    }
    let pid = child.id().ok_or("Managed service has no process ID")?;
    ai_ex_platform_windows::owns_loopback_listener(pid, port).map_err(|e| e.to_string())
}

async fn exercise(
    child: &mut Child,
    health: &TcpListener,
    client: &ControlClient,
    port: u16,
    first: bool,
) -> Result<(String, MemoryEntry)> {
    answer_health(health).await?;
    // The startup health check briefly binds and releases this same port.
    // Only retry the read-only handshake, never a memory operation.
    let status = loop {
        if owns_listener(child, port)? {
            match client.send(ControlCommand::Status).await {
                Ok(ControlPayload::Snapshot(snapshot)) => break snapshot,
                Err(error) if error.kind == ErrorKind::Connectivity => {}
                _ => return Err("Expected packaged service status".into()),
            }
        }
        sleep(Duration::from_millis(30)).await;
    };
    let instance = status
        .instance_id
        .ok_or("Missing packaged service instance ID")?;
    let memory = async |child: &mut Child, request: MemoryRequest| -> Result<MemoryResponse> {
        if !owns_listener(child, port)? {
            return Err("Packaged service lost its control listener".into());
        }
        match client.send(ControlCommand::Memory { request }).await {
            Ok(ControlPayload::Memory(reply)) if reply.snapshot.instance_id == Some(instance) => {
                Ok(reply.response)
            }
            _ => Err("Packaged service did not confirm the memory operation".into()),
        }
    };
    let list = || MemoryRequest::List {
        profile_id: "default".into(),
        query: String::new(),
        kind: None,
        offset: 0,
        limit: 2,
    };
    if first {
        if !matches!(memory(child, list()).await?, MemoryResponse::Page(p)
            if p.enabled && p.total == 0 && p.entries.is_empty())
        {
            return Err("Expected an empty synthetic memory store".into());
        }
        let request = MemoryRequest::Remember {
            profile_id: "default".into(),
            text: NOTE.into(),
        };
        if memory(child, request).await? != MemoryResponse::Changed {
            return Err("Packaged service did not save the synthetic note".into());
        }
    }
    let entry = checked_note(memory(child, list()).await?)?;
    Ok((instance.to_string(), entry))
}

fn checked_note(response: MemoryResponse) -> Result<MemoryEntry> {
    if let MemoryResponse::Page(mut page) = response
        && page.enabled
        && page.profile_id == "default"
        && page.total == 1
        && page.entries.len() == 1
        && page.truncated_ids.is_empty()
        && let Some(entry) = page.entries.pop()
        && entry.profile_id == page.profile_id
        && entry.source == MemorySource::UserNote
        && entry.user_text == NOTE
    {
        return Ok(entry);
    }
    Err("Expected exactly one confirmed synthetic memory entry".into())
}

#[cfg(test)]
#[path = "portable_restart_tests.rs"]
mod tests;
