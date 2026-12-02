use std::net::TcpListener as StdTcpListener;

use server_config::ServerConfig;
use server_global::global;
use tokio::net::TcpListener;

use crate::{InitResult, project_error, project_info};

pub async fn get_server_address() -> InitResult<String> {
    let server_config = global::get_config::<ServerConfig>().await.unwrap();
    let addr = format!("{}:{}", server_config.host, server_config.port);
    project_info!("Server address configured: {}", addr);
    Ok(addr)
}

/// 读取 systemd socket activation 继承来的监听 socket
///
/// 只有 `LISTEN_PID` 指向当前进程且 `LISTEN_FDS` 至少为 1 时才认它，
/// 避免直接执行二进制或 socket 单元未启用时误用无关 fd
#[cfg(unix)]
fn inherited_systemd_listener() -> Option<StdTcpListener> {
    use std::os::fd::FromRawFd;

    /// systemd 传入的监听 fd 从 3 开始（0、1、2 是标准流）
    const SYSTEMD_LISTEN_FD: i32 = 3;

    let listen_pid = std::env::var("LISTEN_PID").ok()?.parse::<u32>().ok()?;
    if listen_pid != std::process::id() {
        return None;
    }

    let listen_fds = std::env::var("LISTEN_FDS").ok()?.parse::<i32>().ok()?;
    if listen_fds < 1 {
        return None;
    }

    // SAFETY: 按 socket activation 约定 fd 3 是 systemd 传入的监听 socket，
    // 且进程刚启动尚未持有该 fd，所有权在此移交
    Some(unsafe { StdTcpListener::from_raw_fd(SYSTEMD_LISTEN_FD) })
}

#[cfg(not(unix))]
fn inherited_systemd_listener() -> Option<StdTcpListener> {
    None
}

/// 把继承来的 std listener 转成 tokio listener
fn adopt_systemd_listener(listener: StdTcpListener) -> std::io::Result<TcpListener> {
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

/// 获取监听 socket：优先使用 systemd 继承的 fd，退化时按配置地址 bind
///
/// 前者用于零停机重启（端口由 systemd 持有），后者用于本地开发与容器部署
pub async fn get_server_listener() -> InitResult<TcpListener> {
    if let Some(listener) = inherited_systemd_listener() {
        match adopt_systemd_listener(listener) {
            Ok(listener) => {
                let addr = listener.local_addr()?;
                project_info!(
                    "Server listening on {} (socket inherited from systemd)",
                    addr
                );
                return Ok(listener);
            },
            Err(e) => {
                project_error!(
                    "Failed to adopt inherited systemd socket, falling back to config address: {}",
                    e
                );
            },
        }
    }

    let addr = get_server_address().await?;
    let listener = TcpListener::bind(&addr).await?;
    let local_addr = listener.local_addr()?;
    project_info!("Server listening on {}", local_addr);
    Ok(listener)
}
