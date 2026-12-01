use std::{io::Read, time::Duration};

#[cfg(any(feature = "rustls-tls", feature = "native-tls"))]
use ::ureq::tls::{TlsConfig, TlsProvider};
use ::ureq::{
    Agent, Body as UreqBody, Error as UreqError, Proxy, ProxyProtocol,
    http::{Request as HttpRequest, Response as HttpResponse},
};
use tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
};
use tracing::debug;

use crate::{
    ChunkFuture, Error, ProxyMode, Request, Response, ResponseBody, ResponseFuture, Result,
    Transport, validate_proxy,
};

pub(super) struct Backend {
    http: Agent,
    https: Agent,
}

impl Backend {
    pub(super) fn new(proxy: &ProxyMode) -> Result<Self> {
        Ok(Self {
            http: agent(proxy, "http")?,
            https: agent(proxy, "https")?,
        })
    }
}

fn agent(proxy: &ProxyMode, scheme: &str) -> Result<Agent> {
    let builder = Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_connect(Some(Duration::from_secs(10)))
        .proxy(proxy_for(proxy, scheme)?);
    #[cfg(any(feature = "rustls-tls", feature = "native-tls"))]
    let builder = {
        let provider = if cfg!(feature = "rustls-tls") {
            TlsProvider::Rustls
        } else {
            TlsProvider::NativeTls
        };
        builder.tls_config(TlsConfig::builder().provider(provider).build())
    };
    Ok(builder.build().into())
}

fn proxy_for(mode: &ProxyMode, scheme: &str) -> Result<Option<Proxy>> {
    let (value, bypass) = match mode {
        ProxyMode::Disabled => return Ok(None),
        ProxyMode::Explicit { url, bypass } => (
            url.clone(),
            bypass.clone().unwrap_or_else(environment_bypass),
        ),
        ProxyMode::Environment => {
            let names = if scheme == "https" {
                ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"]
            } else {
                ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"]
            };
            let Some(value) = names
                .into_iter()
                .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
            else {
                return Ok(None);
            };
            (value, environment_bypass())
        }
    };
    let url = validate_proxy(&value)?;
    let protocol = if url.scheme() == "https" {
        ProxyProtocol::Https
    } else {
        ProxyProtocol::Http
    };
    let mut builder = Proxy::builder(protocol)
        .host(url.host_str().ok_or(Error::Configuration {
            message: "代理地址缺少主机，请检查代理 URL",
        })?)
        .port(url.port_or_known_default().ok_or(Error::Configuration {
            message: "代理地址缺少有效端口",
        })?);
    // Proxy::new 负责解码 URL 中的认证字段，避免重复编码用户名和密码。
    let parsed = Proxy::new(&value).map_err(|_| Error::Configuration {
        message: "无法构建 HTTP 代理，请检查地址与认证配置",
    })?;
    if let Some(username) = parsed.username() {
        builder = builder.username(username);
    }
    if let Some(password) = parsed.password() {
        builder = builder.password(password);
    }
    for entry in bypass
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        builder = builder.no_proxy(entry);
    }
    builder.build().map(Some).map_err(|_| Error::Configuration {
        message: "无法构建 HTTP 代理，请检查地址与认证配置",
    })
}

fn environment_bypass() -> String {
    std::env::var("NO_PROXY")
        .or_else(|_| std::env::var("no_proxy"))
        .unwrap_or_default()
}

impl Transport for Backend {
    fn execute(&self, request: Request) -> ResponseFuture<'_> {
        let agent = if request.url.scheme() == "https" {
            self.https.clone()
        } else {
            self.http.clone()
        };
        Box::pin(async move {
            let (headers_sender, headers_receiver) = oneshot::channel();
            let (chunks_sender, chunks_receiver) = mpsc::channel(1);
            let task = tokio::task::spawn_blocking(move || {
                let response = send_request(agent, request)?;
                read_response(response, headers_sender, chunks_sender)
            });
            let mut body = Body {
                receiver: chunks_receiver,
                task: Some(task),
            };
            match headers_receiver.await {
                Ok((status, content_length)) => Ok(Response {
                    status,
                    content_length,
                    body: Box::new(body),
                    deadline: None,
                }),
                Err(_) => {
                    body.finish().await?;
                    Err(Error::Network {
                        message: "ureq 未返回响应头，请检查网络状态".into(),
                    })
                }
            }
        })
    }
}

fn send_request(agent: Agent, request: Request) -> Result<HttpResponse<UreqBody>> {
    let mut builder = HttpRequest::builder()
        .method(request.method)
        .uri(request.url.as_str());
    if let Some(content_type) = request.body.content_type {
        builder = builder.header("content-type", content_type);
    }
    let outgoing = builder
        .body(request.body.bytes)
        .map_err(|_| Error::Configuration {
            message: "无法构造 HTTP 请求，请检查 URL 和请求头",
        })?;
    let outgoing = agent
        .configure_request(outgoing)
        .timeout_global(Some(request.timeout))
        .build();
    agent.run(outgoing).map_err(network_error)
}

fn read_response(
    mut response: HttpResponse<UreqBody>,
    headers_sender: oneshot::Sender<(u16, Option<u64>)>,
    chunks_sender: mpsc::Sender<Vec<u8>>,
) -> Result<()> {
    let headers = (
        response.status().as_u16(),
        response
            .headers()
            .get("content-length")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse().ok()),
    );
    if headers_sender.send(headers).is_err() {
        debug!("HTTP 请求已取消，停止读取 ureq 响应");
        return Ok(());
    }
    let mut reader = response.body_mut().as_reader();
    loop {
        let mut bytes = vec![0u8; 16 * 1024];
        let length = reader
            .read(&mut bytes)
            .map_err(|error| network_error(error.into()))?;
        if length == 0 {
            return Ok(());
        }
        bytes.truncate(length);
        if chunks_sender.blocking_send(bytes).is_err() {
            debug!("HTTP 响应已丢弃，停止读取 ureq 响应");
            return Ok(());
        }
    }
}

struct Body {
    receiver: mpsc::Receiver<Vec<u8>>,
    task: Option<JoinHandle<Result<()>>>,
}

impl ResponseBody for Body {
    fn chunk(&mut self) -> ChunkFuture<'_> {
        Box::pin(async move {
            if let Some(bytes) = self.receiver.recv().await {
                return Ok(Some(bytes));
            }
            self.finish().await?;
            Ok(None)
        })
    }
}

impl Body {
    async fn finish(&mut self) -> Result<()> {
        if let Some(task) = self.task.take() {
            task.await.map_err(task_error)??;
        }
        Ok(())
    }
}

impl Drop for Body {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            // 阻止尚未开始的阻塞任务在请求被取消之后再发送网络请求。
            task.abort();
        }
    }
}

fn task_error(error: tokio::task::JoinError) -> Error {
    Error::Network {
        message: if error.is_panic() {
            "ureq 后台任务异常退出，请检查 TLS 和运行时配置".into()
        } else {
            "ureq 后台任务被取消，请检查运行时是否正在退出".into()
        },
    }
}

fn network_error(error: UreqError) -> Error {
    match error {
        UreqError::Timeout(_) => Error::Timeout,
        UreqError::Io(ref cause)
            if matches!(
                cause.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) =>
        {
            Error::Timeout
        }
        // 服务端代理拒绝说明和无效 URI 可能包含凭据，不能直接格式化。
        UreqError::BadUri(_) | UreqError::RequireHttpsOnly(_) => Error::Configuration {
            message: "ureq 请求 URL 无效，请检查协议和主机",
        },
        UreqError::ConnectProxyFailed(_) => Error::Network {
            message: "代理 CONNECT 隧道建立失败，请检查代理地址、认证和目标连接权限".into(),
        },
        other => Error::Network {
            message: format!("ureq 请求失败，请检查网络、代理或 TLS 配置：{other}"),
        },
    }
}
