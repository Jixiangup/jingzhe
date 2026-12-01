//! 后端无关的异步 HTTP 传输、multipart 编码和分块响应读取。
//!
//! 默认使用 reqwest 和 Rustls。ureq 的阻塞网络操作在 Tokio 阻塞任务中执行。
//! 多个后端同时启用时必须显式选择；日志由调用方配置 `tracing` subscriber。

use std::{future::Future, pin::Pin, sync::Arc, time::Duration};

use thiserror::Error;
use tracing::{debug, info};

pub use http::Method;
pub use url::Url;

#[cfg(feature = "reqwest")]
mod reqwest;
#[cfg(feature = "ureq")]
mod ureq;

/// HTTP 传输操作的结果。
pub type Result<Value> = std::result::Result<Value, Error>;

type ResponseFuture<'a> = Pin<Box<dyn Future<Output = Result<Response>> + Send + 'a>>;
type ChunkFuture<'a> = Pin<Box<dyn Future<Output = Result<Option<Vec<u8>>>> + Send + 'a>>;

/// 可选择的 HTTP 客户端后端；选择未编译的后端会返回配置错误。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HttpBackend {
    /// Tokio 原生异步 reqwest 后端。
    Reqwest,
    /// 通过阻塞任务桥接的 ureq 后端。
    Ureq,
}

impl HttpBackend {
    /// 当前构建是否启用了这个后端。
    pub const fn is_enabled(self) -> bool {
        match self {
            Self::Reqwest => cfg!(feature = "reqwest"),
            Self::Ureq => cfg!(feature = "ureq"),
        }
    }

    /// 只有一个后端可用时自动选择，否则返回包含处理建议的错误。
    pub fn automatic() -> Result<Self> {
        match (Self::Reqwest.is_enabled(), Self::Ureq.is_enabled()) {
            (true, false) => Ok(Self::Reqwest),
            (false, true) => Ok(Self::Ureq),
            (true, true) => Err(Error::Configuration {
                message: "同时启用了 reqwest 和 ureq，请通过 with_backend 或 with_api_url_and_backend 显式指定 HTTP 后端，或关闭其中一个 feature",
            }),
            (false, false) => Err(Error::Configuration {
                message: "未启用 HTTP 后端，请启用 reqwest 或 ureq feature；访问 HTTPS 时还需启用 rustls-tls 或 native-tls",
            }),
        }
    }
}

/// 传输配置和网络错误；错误文本不包含请求 URL、响应原文或代理凭据。
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// 后端、TLS 或代理配置不合法。
    #[error("HTTP 配置无效：{message}")]
    Configuration {
        /// 原因及修正方式。
        message: &'static str,
    },
    /// 请求连接、发送或读取失败。
    #[error("HTTP 传输失败：{message}")]
    Network {
        /// 不含凭据的诊断说明。
        message: String,
    },
    /// 完整请求或连接超时。
    #[error("HTTP 请求超时，请检查网络或调整请求超时")]
    Timeout,
}

/// HTTP 代理策略，克隆时保留配置。
#[derive(Clone, Default)]
pub enum ProxyMode {
    /// 按目标协议读取标准代理环境变量及 NO_PROXY。
    #[default]
    Environment,
    /// 禁用代理。
    Disabled,
    /// 指定统一代理及可选 NO_PROXY 绕过规则。
    Explicit {
        /// HTTP/HTTPS 代理地址，可以包含认证信息。
        url: String,
        /// 为 None 时读取环境中的 NO_PROXY；空字符串表示不绕过。
        bypass: Option<String>,
    },
}

impl ProxyMode {
    fn validate(&self) -> Result<()> {
        if let Self::Explicit { url, bypass } = self {
            validate_proxy(url)?;
            debug!(
                proxy_mode = "explicit",
                custom_bypass = bypass.is_some(),
                "HTTP 客户端已设置显式代理，地址与认证信息不写入日志"
            );
        } else {
            let mode = match self {
                Self::Environment => "environment",
                _ => "disabled",
            };
            debug!(proxy_mode = mode, "HTTP 代理策略已配置");
        }
        Ok(())
    }
}

fn validate_proxy(value: &str) -> Result<Url> {
    let url = Url::parse(value).map_err(|_| Error::Configuration {
        message: "代理 URL 无效，请使用 http://主机:端口 或 https://主机:端口",
    })?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::Configuration {
            message: "仅支持有效的 HTTP/HTTPS 代理地址，请检查代理协议、主机和端口",
        });
    }
    if url.scheme() == "https" && !cfg!(any(feature = "rustls-tls", feature = "native-tls")) {
        return Err(Error::Configuration {
            message: "HTTPS 代理需要启用 rustls-tls 或 native-tls feature",
        });
    }
    Ok(url)
}

trait Transport: Send + Sync {
    fn execute(&self, request: Request) -> ResponseFuture<'_>;
}

trait ResponseBody: Send {
    fn chunk(&mut self) -> ChunkFuture<'_>;
}

/// 共享连接池的 HTTP 客户端，构造过程不会访问网络。
#[derive(Clone)]
pub struct Client {
    backend: HttpBackend,
    transport: Arc<dyn Transport>,
}

impl Client {
    /// 自动选择唯一启用的后端。
    ///
    /// # 错误
    /// 未启用后端、存在多个后端或代理配置无效时返回错误。
    pub fn new() -> Result<Self> {
        Self::with_backend(HttpBackend::automatic()?)
    }

    /// 显式选择后端；多个后端同时启用时记录可关闭未使用 feature 的提示。
    ///
    /// # 错误
    /// 指定后端未启用，或 HTTP 客户端配置无效时返回错误。
    pub fn with_backend(backend: HttpBackend) -> Result<Self> {
        let client = Self::build(backend, &ProxyMode::Environment)?;
        if HttpBackend::Reqwest.is_enabled() && HttpBackend::Ureq.is_enabled() {
            let unused = match backend {
                HttpBackend::Reqwest => "ureq",
                HttpBackend::Ureq => "reqwest",
            };
            info!(
                ?backend,
                unused_feature = unused,
                "已显式选择 HTTP 后端，可关闭未使用的后端 feature 以减少依赖和编译开销"
            );
        }
        Ok(client)
    }

    fn build(backend: HttpBackend, proxy: &ProxyMode) -> Result<Self> {
        proxy.validate()?;
        match backend {
            #[cfg(feature = "reqwest")]
            HttpBackend::Reqwest => Ok(Self {
                backend,
                transport: Arc::new(reqwest::Backend::new(proxy)?),
            }),
            #[cfg(feature = "ureq")]
            HttpBackend::Ureq => Ok(Self {
                backend,
                transport: Arc::new(ureq::Backend::new(proxy)?),
            }),
            #[allow(unreachable_patterns)]
            _ => Err(Error::Configuration {
                message: "指定的 HTTP 后端未启用，请启用对应的 reqwest 或 ureq feature",
            }),
        }
    }

    /// 当前使用的后端。
    pub fn backend(&self) -> HttpBackend {
        self.backend
    }

    /// 使用相同后端重新配置代理，不改变其他客户端克隆。
    ///
    /// # 错误
    /// 代理地址或客户端配置无效时返回错误。
    pub fn with_proxy(&self, proxy: &ProxyMode) -> Result<Self> {
        Self::build(self.backend, proxy)
    }

    /// 发送请求并读取响应头；响应体通过 [`Response::chunk`] 有界分块读取。
    ///
    /// # 错误
    /// URL、TLS 配置、网络连接或发送失败时返回错误。
    pub async fn execute(&self, request: Request) -> Result<Response> {
        if !matches!(request.url.scheme(), "http" | "https") {
            return Err(Error::Configuration {
                message: "HTTP 请求仅支持 http 或 https URL",
            });
        }
        if request.url.scheme() == "https"
            && !cfg!(any(feature = "rustls-tls", feature = "native-tls"))
        {
            return Err(Error::Configuration {
                message: "HTTPS 请求需要启用 rustls-tls 或 native-tls feature",
            });
        }
        if request.timeout.is_zero() {
            return Err(Error::Configuration {
                message: "HTTP 请求超时必须大于零",
            });
        }
        let deadline = tokio::time::Instant::now()
            .checked_add(request.timeout)
            .ok_or(Error::Configuration {
                message: "HTTP 请求超时超出系统时钟范围，请使用较短的超时",
            })?;
        let mut response = tokio::time::timeout_at(deadline, self.transport.execute(request))
            .await
            .map_err(|_| Error::Timeout)??;
        response.deadline = Some(deadline);
        Ok(response)
    }
}

/// 后端无关的 HTTP 请求。
pub struct Request {
    /// 请求方法。
    pub method: Method,
    /// 目标 URL，不写入日志或错误信息。
    pub url: Url,
    /// 编码后的请求体。
    pub body: Body,
    /// 覆盖连接、发送和响应读取的总超时。
    pub timeout: Duration,
}

/// 编码后的 HTTP 请求体。
#[derive(Default)]
pub struct Body {
    /// Content-Type，空请求体可不设置。
    pub content_type: Option<String>,
    /// 待发送字节。
    pub bytes: Vec<u8>,
}

/// multipart 中的一个字段或文件。
pub struct Part {
    /// 表单字段名。
    pub name: String,
    /// 文件名；普通文本字段使用 None。
    pub filename: Option<String>,
    /// 字段或文件内容。
    pub bytes: Vec<u8>,
}

impl Body {
    /// 包装已经编码的 JSON 字节。
    pub fn json(bytes: Vec<u8>) -> Self {
        Self {
            content_type: Some("application/json".into()),
            bytes,
        }
    }

    /// 编码 multipart/form-data，使各传输后端使用相同的线格式。
    ///
    /// # 错误
    /// 无法生成随机边界或字段名称包含换行时返回错误。
    pub fn multipart(parts: Vec<Part>) -> Result<Self> {
        let mut random = [0u8; 24];
        getrandom::fill(&mut random).map_err(|_| Error::Network {
            message: "生成 multipart 边界失败，请检查系统随机数源".into(),
        })?;
        let boundary = random
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let mut bytes = Vec::new();
        for part in parts {
            if part.name.contains(['\r', '\n'])
                || part
                    .filename
                    .as_deref()
                    .is_some_and(|name| name.contains(['\r', '\n']))
            {
                return Err(Error::Configuration {
                    message: "multipart 字段名和文件名不能包含换行",
                });
            }
            bytes.extend_from_slice(
                format!(
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"",
                    quoted(&part.name)
                )
                .as_bytes(),
            );
            if let Some(filename) = part.filename {
                bytes.extend_from_slice(format!("; filename=\"{}\"", quoted(&filename)).as_bytes());
            }
            bytes.extend_from_slice(b"\r\n\r\n");
            bytes.extend_from_slice(&part.bytes);
            bytes.extend_from_slice(b"\r\n");
        }
        bytes.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        Ok(Self {
            content_type: Some(format!("multipart/form-data; boundary={boundary}")),
            bytes,
        })
    }
}

fn quoted(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// 响应头和异步分块响应体。
pub struct Response {
    status: u16,
    content_length: Option<u64>,
    body: Box<dyn ResponseBody>,
    deadline: Option<tokio::time::Instant>,
}

impl Response {
    /// HTTP 状态码。
    pub fn status(&self) -> u16 {
        self.status
    }

    /// 服务端声明的响应长度，不代替实际读取时的大小检查。
    pub fn content_length(&self) -> Option<u64> {
        self.content_length
    }

    /// 读取下一块数据，结束时返回 None。
    ///
    /// # 错误
    /// 网络、读取超时或后台任务失败时返回错误。
    pub async fn chunk(&mut self) -> Result<Option<Vec<u8>>> {
        match self.deadline {
            Some(deadline) => tokio::time::timeout_at(deadline, self.body.chunk())
                .await
                .map_err(|_| Error::Timeout)?,
            None => self.body.chunk().await,
        }
    }
}
