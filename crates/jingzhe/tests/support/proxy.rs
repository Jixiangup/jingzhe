use std::net::SocketAddr;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};
use wiremock::MockServer;

pub struct ProxyAdapter {
    address: SocketAddr,
    task: JoinHandle<()>,
}

impl ProxyAdapter {
    pub async fn start(server: &MockServer) -> anyhow::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let origin = *server.address();
        let task = tokio::spawn(async move {
            if let Err(error) = forward(listener, origin).await {
                tracing::error!(error = %error, "本地代理测试连接失败");
            }
        });
        Ok(Self { address, task })
    }

    pub fn uri(&self) -> String {
        format!("http://{}", self.address)
    }
}

impl Drop for ProxyAdapter {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn read_headers(stream: &mut TcpStream) -> anyhow::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        anyhow::ensure!(bytes.len() < 16 * 1024, "测试代理请求头超出上限");
        bytes.push(stream.read_u8().await?);
    }
    Ok(bytes)
}

async fn forward(listener: TcpListener, origin: SocketAddr) -> anyhow::Result<()> {
    let (mut incoming, _) = listener.accept().await?;
    let mut headers = read_headers(&mut incoming).await?;
    if headers.starts_with(b"CONNECT ") {
        let authorization = String::from_utf8(headers)?
            .lines()
            .find(|line| {
                line.to_ascii_lowercase()
                    .starts_with("proxy-authorization:")
            })
            .map(str::to_owned);
        incoming
            .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .await?;
        headers = read_headers(&mut incoming).await?;
        if let Some(authorization) = authorization {
            // 将 CONNECT 的认证字段交给本地 mock 断言，验证代理实际收到的认证信息。
            headers.truncate(headers.len().saturating_sub(2));
            headers.extend_from_slice(authorization.as_bytes());
            headers.extend_from_slice(b"\r\n\r\n");
        }
    }
    let mut outgoing = TcpStream::connect(origin).await?;
    outgoing.write_all(&headers).await?;
    tokio::io::copy_bidirectional(&mut incoming, &mut outgoing).await?;
    Ok(())
}
