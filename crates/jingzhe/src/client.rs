use std::{
    collections::HashSet,
    fmt,
    time::{Duration, Instant},
};

use jingzhe_http::{
    Body, Client, Error as HttpError, HttpBackend, Method, Part, ProxyMode, Request as HttpRequest,
    Url,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tracing::{debug, error, info, trace, warn};

use crate::{
    ApiError, Attachment, DownloadFile, Error, InputFile, Request, ResponseParameters, Result,
};

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;

/// Telegram Bot API 客户端；克隆时共享 HTTP 连接池。
///
/// 创建客户端不会联网，只有 [`Self::request`] 执行网络请求。
/// 库不安装全局日志 subscriber，调用方可通过 `tracing` 配置日志输出。
/// 官方请求协议：<https://core.telegram.org/bots/api#making-requests>。
#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    token: String,
    api_url: Url,
    request_timeout: Duration,
    proxy: ProxyMode,
    upload_limit: usize,
    download_limit: usize,
}

impl ApiClient {
    /// 使用官方 `https://api.telegram.org` 服务创建客户端，不联网验证 Token。
    ///
    /// 默认连接超时为 10 秒，完整请求超时为 30 秒，响应上限为 1 MiB。
    /// 重定向和自动重试均被禁用，避免隐式重发和凭据转发。
    ///
    /// # 错误
    ///
    /// Token 不符合“数字 ID:非空字母、数字、下划线或连字符密钥”的结构时
    /// 返回 [`Error::InvalidParameter`]；HTTP 客户端创建失败时返回 [`Error::Network`]。
    /// 未启用 HTTP 后端或同时启用两个后端时返回配置错误，请通过 [`Self::with_backend`] 显式选择。
    /// 结构校验不代表 Token 在 Telegram 上有效，应显式调用 `getMe` 验证。
    ///
    /// 官方文档：<https://core.telegram.org/bots/api#authorizing-your-bot>。
    pub fn new(token: impl Into<String>) -> Result<Self> {
        Self::with_api_url(token, "https://api.telegram.org")
    }

    /// 指定 Bot API 服务根地址，适用于本地 Bot API 服务器或模拟测试。
    ///
    /// 根地址可包含路径前缀；请求路径会追加 `bot<TOKEN>/<METHOD>`。
    /// 自定义服务支持 HTTP 和 HTTPS，HTTP 仅应在可信的本地环境中使用。
    /// 此方法不会发送请求。
    ///
    /// # 错误
    ///
    /// Token、地址、协议不合法，或地址包含用户凭据、查询参数、片段时，
    /// 返回 [`Error::InvalidParameter`]；后端缺失或存在歧义时也返回该错误。
    /// 客户端构建失败时返回 [`Error::Network`]。
    ///
    /// 官方文档：<https://core.telegram.org/bots/api#using-a-local-bot-api-server>。
    pub fn with_api_url(token: impl Into<String>, api_url: &str) -> Result<Self> {
        Self::with_api_url_and_backend(
            token,
            api_url,
            HttpBackend::automatic().map_err(transport_error)?,
        )
    }

    /// 使用官方 Telegram 服务和显式指定的 HTTP 后端创建客户端，不联网。
    ///
    /// # 错误
    /// Token 无效、后端未启用或客户端配置失败时返回错误。
    pub fn with_backend(token: impl Into<String>, backend: HttpBackend) -> Result<Self> {
        Self::with_api_url_and_backend(token, "https://api.telegram.org", backend)
    }

    /// 使用自定义 API 根地址和显式指定的 HTTP 后端，不联网。
    /// 官方文档：<https://core.telegram.org/bots/api#using-a-local-bot-api-server>。
    ///
    /// # 错误
    /// Token、根地址、后端或客户端配置无效时返回错误。
    pub fn with_api_url_and_backend(
        token: impl Into<String>,
        api_url: &str,
        backend: HttpBackend,
    ) -> Result<Self> {
        let token = token.into();
        let valid_token = token.split_once(':').is_some_and(|(identifier, secret)| {
            !identifier.is_empty()
                && identifier.bytes().all(|byte| byte.is_ascii_digit())
                && !secret.is_empty()
                && secret
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        });
        if !valid_token {
            return Err(Error::InvalidParameter {
                message: "Telegram Bot Token 格式无效：应为数字 ID:密钥，请检查是否完整复制了 @BotFather 提供的 Token",
            });
        }

        let api_url = Url::parse(api_url).map_err(|_| Error::InvalidParameter {
            message: "Bot API 根地址不是有效 URL",
        })?;

        if !matches!(api_url.scheme(), "http" | "https")
            || api_url.host_str().is_none()
            || !api_url.username().is_empty()
            || api_url.password().is_some()
            || api_url.query().is_some()
            || api_url.fragment().is_some()
        {
            return Err(Error::InvalidParameter {
                message: "Bot API 根地址须为不含凭据、查询参数和片段的 HTTP/HTTPS URL",
            });
        }

        let proxy = ProxyMode::Environment;
        let client = Client::with_backend(backend).map_err(transport_error)?;

        debug!("Bot API 客户端已创建，尚未发送请求");

        Ok(Self {
            client,
            token,
            api_url,
            request_timeout: Duration::from_secs(30),
            proxy,
            upload_limit: MAX_FILE_BYTES,
            download_limit: MAX_FILE_BYTES,
        })
    }

    /// 当前客户端使用的 HTTP 后端。
    pub fn backend(&self) -> HttpBackend {
        self.client.backend()
    }

    /// 显式指定 HTTP/HTTPS 代理，支持 URL 中的认证信息，不将其写入日志。
    /// 默认不调用此方法时，所选后端自动读取 HTTPS_PROXY、HTTP_PROXY、ALL_PROXY、NO_PROXY 及其小写形式。
    ///
    /// # 错误
    /// 代理地址或客户端配置无效时返回不含原始地址的错误。
    pub fn proxy_url(mut self, url: impl Into<String>) -> Result<Self> {
        self.proxy = ProxyMode::Explicit {
            url: url.into(),
            bypass: None,
        };
        self.client = self
            .client
            .with_proxy(&self.proxy)
            .map_err(|error| self.transport_error(error))?;
        Ok(self)
    }

    /// 指定代理及 NO_PROXY 风格的绕过列表，空列表表示不绕过任何主机。
    ///
    /// # 错误
    /// 代理配置无效时返回不含地址或认证原文的错误。
    pub fn proxy_url_with_bypass(
        mut self,
        url: impl Into<String>,
        bypass: impl Into<String>,
    ) -> Result<Self> {
        self.proxy = ProxyMode::Explicit {
            url: url.into(),
            bypass: Some(bypass.into()),
        };
        self.client = self
            .client
            .with_proxy(&self.proxy)
            .map_err(|error| self.transport_error(error))?;
        Ok(self)
    }

    /// 禁用所有环境和系统代理。
    ///
    /// # 错误
    /// HTTP 客户端构建失败时返回网络错误。
    pub fn no_proxy(mut self) -> Result<Self> {
        self.proxy = ProxyMode::Disabled;
        self.client = self
            .client
            .with_proxy(&self.proxy)
            .map_err(|error| self.transport_error(error))?;
        Ok(self)
    }

    /// 设置单次请求的总超时时间，包含连接和响应体读取阶段。
    ///
    /// 连接阶段仍受 10 秒连接超时限制；此方法不会联网。
    ///
    /// # 错误
    ///
    /// 超时时间为零时返回 [`Error::InvalidParameter`]。
    pub fn request_timeout(mut self, timeout: Duration) -> Result<Self> {
        if timeout.is_zero() || Instant::now().checked_add(timeout).is_none() {
            return Err(Error::InvalidParameter {
                message: "请求超时时间必须大于零且不能超出系统时钟可表示的范围",
            });
        }

        self.request_timeout = timeout;

        Ok(self)
    }

    /// 设置每个文件上传与下载的资源上限，单位为字节。
    ///
    /// 上传和下载默认均为 20 MiB。Telegram 对各方法规定的限制
    /// 仍然适用；客户端还会限制图片不超过 10 MB、缩略图不超过 200 kB。
    ///
    /// # 错误
    /// 任一上限为零或超过 usize::MAX 的一半时返回参数错误。
    pub fn file_limits(mut self, upload: usize, download: usize) -> Result<Self> {
        if upload == 0 || download == 0 || upload > usize::MAX / 2 || download > usize::MAX / 2 {
            return Err(Error::InvalidParameter {
                message: "文件大小上限必须大于零且不能超过系统可表示范围的一半",
            });
        }
        self.upload_limit = upload;
        self.download_limit = download;
        Ok(self)
    }

    /// 通过 POST JSON 或 multipart 执行请求，返回该请求声明的结果类型。
    ///
    /// 这是显式联网入口，不启动事件循环，也不自动重试。限流时返回
    /// [`ApiError`] 中的 `retry_after`，由调用方决定等待和重试策略。
    /// `getMe` 的官方方法文档：<https://core.telegram.org/bots/api#getme>。
    /// 通用请求协议：<https://core.telegram.org/bots/api#making-requests>。
    ///
    /// # 错误
    ///
    /// 返回参数校验、编码、网络、超时、HTTP、Telegram API、响应解析或
    /// 响应大小超限错误。所有错误均传播给调用方，日志不代替错误返回。
    /// 请求 URL 不会保留在网络错误中，错误文本中的当前 Token 会被脱敏。
    #[tracing::instrument(skip_all, fields(method = RequestType::METHOD.as_str()))]
    pub async fn request<RequestType: Request>(
        &self,
        request: RequestType,
    ) -> Result<RequestType::Response> {
        let started = Instant::now();
        debug!(
            timeout_ms = self.request_timeout.as_millis(),
            "开始 Telegram API 请求"
        );

        let result = self.send(request).await;

        match &result {
            Ok(_) => info!(
                method = RequestType::METHOD.as_str(),
                elapsed_ms = started.elapsed().as_millis(),
                "Telegram API 请求成功"
            ),
            Err(error) => {
                let retry_after = match error {
                    Error::Telegram(api_error) => api_error
                        .parameters
                        .as_ref()
                        .and_then(|parameters| parameters.retry_after),
                    _ => None,
                };

                if let Some(retry_after) = retry_after {
                    warn!(
                        method = RequestType::METHOD.as_str(),
                        elapsed_ms = started.elapsed().as_millis(),
                        retry_after,
                        error = %error,
                        "Telegram API 请求受到限流，未自动重试"
                    );
                } else {
                    error!(
                        method = RequestType::METHOD.as_str(),
                        elapsed_ms = started.elapsed().as_millis(),
                        error = %error,
                        "Telegram API 请求失败，错误已返回调用方"
                    );
                }
            }
        }

        result
    }

    async fn send<RequestType: Request>(
        &self,
        request: RequestType,
    ) -> Result<RequestType::Response> {
        let request = self.prepare_request(&request).await?;

        self.read_and_decode::<RequestType::Response>(request).await
    }

    async fn prepare_request<RequestType: Request>(
        &self,
        request: &RequestType,
    ) -> Result<HttpRequest> {
        request.validate()?;

        let method_name = RequestType::METHOD.as_str();
        if method_name.is_empty() || !method_name.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Err(Error::InvalidParameter {
                message: "API 方法名只能包含 ASCII 字母和数字",
            });
        }

        let request_body = serde_json::to_value(request).map_err(|error| Error::Encode {
            message: redact(error.to_string(), &self.token),
        })?;

        let mut url = self.api_url.clone();
        url.path_segments_mut()
            .map_err(|_| Error::InvalidParameter {
                message: "Bot API 根地址不支持追加路径",
            })?
            .pop_if_empty()
            .push(&format!("bot{}", self.token))
            .push(method_name);

        let timeout = request
            .timeout_hint()
            .map_or(self.request_timeout, |hint| hint.max(self.request_timeout));
        if Instant::now().checked_add(timeout).is_none() {
            return Err(Error::InvalidParameter {
                message: "请求的超时时间超出系统时钟范围",
            });
        }

        let attachments = request.attachments();
        if attachments.is_empty() {
            let bytes = serde_json::to_vec(&request_body).map_err(|error| Error::Encode {
                message: redact(error.to_string(), &self.token),
            })?;
            trace!(
                request_bytes = bytes.len(),
                "请求编码完成，准备发送 POST JSON"
            );
            Ok(HttpRequest {
                method: Method::POST,
                url,
                body: Body::json(bytes),
                timeout,
            })
        } else {
            let form = self
                .prepare_multipart(method_name, request_body, attachments)
                .await?;
            Ok(HttpRequest {
                method: Method::POST,
                url,
                body: form,
                timeout,
            })
        }
    }

    async fn prepare_multipart(
        &self,
        method: &str,
        mut body: Value,
        attachments: Vec<Attachment<'_>>,
    ) -> Result<Body> {
        let mut parts = Vec::new();
        let mut pointers = HashSet::new();

        for (index, attachment) in attachments.into_iter().enumerate() {
            let (name, limit) =
                self.bind_attachment(method, &mut body, &attachment, index, &mut pointers)?;
            let mut part = self.upload_part(attachment.file, limit).await?;
            part.name = name;
            parts.push(part);
        }

        let object = body.as_object().ok_or_else(|| Error::Encode {
            message: "multipart 请求参数必须序列化为对象".into(),
        })?;
        for (name, value) in object {
            if value.is_null() {
                continue;
            }
            let text = match value {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            parts.push(Part {
                name: name.clone(),
                filename: None,
                bytes: text.into_bytes(),
            });
        }

        trace!(
            file_count = pointers.len(),
            "多文件请求编码完成，准备发送 multipart"
        );
        Body::multipart(parts).map_err(transport_error)
    }

    fn bind_attachment(
        &self,
        method: &str,
        body: &mut Value,
        attachment: &Attachment<'_>,
        index: usize,
        pointers: &mut HashSet<String>,
    ) -> Result<(String, usize)> {
        let Some(pointer) = attachment.pointer.as_deref() else {
            if !pointers.insert(String::new()) {
                return Err(Error::InvalidParameter {
                    message: "旧式单文件上传不能重复绑定文件",
                });
            }
            return Ok(("file".into(), self.attachment_limit(method, "", body)));
        };

        if !pointers.insert(pointer.to_owned()) {
            return Err(Error::InvalidParameter {
                message: "同一上传字段不能重复绑定文件",
            });
        }
        let limit = self.attachment_limit(method, pointer, body);
        let value = body.pointer_mut(pointer).ok_or(Error::InvalidParameter {
            message: "上传文件的 JSON pointer 没有指向请求中的字段",
        })?;
        if !value.is_string() {
            return Err(Error::InvalidParameter {
                message: "上传文件字段必须编码为字符串",
            });
        }

        let name = format!("file_{index}");
        *value = Value::String(format!("attach://{name}"));
        Ok((name, limit))
    }

    fn attachment_limit(&self, method: &str, pointer: &str, body: &Value) -> usize {
        if pointer.ends_with("/thumbnail") {
            return self.upload_limit.min(200_000);
        }
        let is_photo = pointer.rsplit_once('/').is_some_and(|(parent, field)| {
            field == "photo"
                || (field == "media"
                    && body
                        .pointer(parent)
                        .and_then(|value| value.get("type"))
                        .and_then(Value::as_str)
                        == Some("photo"))
        });
        if method == "sendPhoto" || is_photo {
            self.upload_limit.min(10_000_000)
        } else {
            self.upload_limit
        }
    }

    async fn read_and_decode<ResponseType: DeserializeOwned>(
        &self,
        request: HttpRequest,
    ) -> Result<ResponseType> {
        let mut response = self
            .client
            .execute(request)
            .await
            .map_err(|error| self.transport_error(error))?;

        let status = response.status();
        debug!(http_status = status, "收到 Telegram HTTP 响应头");

        if response
            .content_length()
            .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
        {
            return Err(Error::ResponseTooLarge {
                limit: MAX_RESPONSE_BYTES,
            });
        }

        let mut body = Vec::new();

        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| self.transport_error(error))?
        {
            if chunk.len() > MAX_RESPONSE_BYTES - body.len() {
                return Err(Error::ResponseTooLarge {
                    limit: MAX_RESPONSE_BYTES,
                });
            }

            body.extend_from_slice(&chunk);
        }

        trace!(
            response_bytes = body.len(),
            "响应体读取完成，开始解析 Telegram 响应"
        );

        let envelope: Envelope = serde_json::from_slice(&body).map_err(|error| {
            if (200..300).contains(&status) {
                Error::Decode {
                    message: redact(error.to_string(), &self.token),
                }
            } else {
                Error::Http { status }
            }
        })?;

        if !envelope.ok {
            return Err(ApiError {
                error_code: envelope.error_code.ok_or(Error::InvalidResponse {
                    message: "失败响应缺少 error_code",
                })?,
                description: redact(
                    envelope.description.ok_or(Error::InvalidResponse {
                        message: "失败响应缺少 description",
                    })?,
                    &self.token,
                ),
                parameters: envelope.parameters,
            }
            .into());
        }

        if !(200..300).contains(&status) {
            return Err(Error::Http { status });
        }

        let result = envelope.result.ok_or(Error::InvalidResponse {
            message: "成功响应缺少 result",
        })?;

        serde_json::from_value(result).map_err(|error| Error::Decode {
            message: redact(error.to_string(), &self.token),
        })
    }

    /// 根据 getFile 返回的元数据下载文件，应用请求超时及配置的下载上限（默认 20 MiB）。
    /// 官方文档：<https://core.telegram.org/bots/api#getfile>。
    ///
    /// # 错误
    /// 缺少路径、路径不安全、文件过大、HTTP、网络或超时失败时返回错误。
    pub async fn download(&self, file: &(impl DownloadFile + ?Sized)) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        self.download_to(file, &mut data).await?;
        Ok(data)
    }

    /// 将文件分块写入异步目标，不在内存中缓存整个响应体。
    ///
    /// 传输失败时目标可能已经包含部分输出。调用方负责
    /// 目标的 flush、持久化及失败后的清理。
    /// 官方文档： <https://core.telegram.org/bots/api#getfile>.
    ///
    /// # 错误
    /// 返回包含操作上下文的路径、大小、HTTP、网络、超时或目标写入错误。
    pub async fn download_to<Writer: AsyncWrite + Unpin>(
        &self,
        file: &(impl DownloadFile + ?Sized),
        writer: &mut Writer,
    ) -> Result<u64> {
        let path = file.download_path().ok_or(Error::InvalidParameter {
            message: "文件缺少 file_path，请先调用 GetFile",
        })?;
        if path.is_empty()
            || path.split('/').any(|part| {
                part.is_empty()
                    || part == "."
                    || part == ".."
                    || part.contains(['\\', '?', '#', ':'])
            })
        {
            return Err(Error::InvalidParameter {
                message: "Telegram 文件下载路径无效，不能使用绝对路径或跨目录路径",
            });
        }
        if file
            .download_size()
            .is_some_and(|size| size > self.download_limit as u64)
        {
            return Err(Error::ResponseTooLarge {
                limit: self.download_limit,
            });
        }

        let mut url = self.api_url.clone();
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| Error::InvalidParameter {
                message: "文件服务根地址不能追加路径",
            })?;
        segments
            .pop_if_empty()
            .push("file")
            .push(&format!("bot{}", self.token));
        for segment in path.split('/') {
            segments.push(segment);
        }
        drop(segments);

        let mut response = self
            .client
            .execute(HttpRequest {
                method: Method::GET,
                url,
                body: Body::default(),
                timeout: self.request_timeout,
            })
            .await
            .map_err(|error| self.transport_error(error))?;
        if !(200..300).contains(&response.status()) {
            return Err(Error::Http {
                status: response.status(),
            });
        }
        if response
            .content_length()
            .is_some_and(|size| size > self.download_limit as u64)
        {
            return Err(Error::ResponseTooLarge {
                limit: self.download_limit,
            });
        }

        let mut written = 0usize;
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| self.transport_error(error))?
        {
            if chunk.len() > self.download_limit - written {
                return Err(Error::ResponseTooLarge {
                    limit: self.download_limit,
                });
            }
            writer
                .write_all(&chunk)
                .await
                .map_err(|error| Error::Operation {
                    operation: "写入下载文件",
                    message: format!(
                        "目标写入失败，请检查磁盘空间、目标权限或连接状态：{}",
                        redact(error.to_string(), &self.token)
                    ),
                })?;
            written += chunk.len();
        }

        debug!(file_bytes = written, "Telegram 文件下载完成");
        Ok(written as u64)
    }

    async fn upload_part(&self, file: &InputFile, limit: usize) -> Result<Part> {
        let (filename, data) = match file {
            InputFile::Bytes { filename, data } => {
                if data.len() > limit {
                    return Err(Error::FileTooLarge { limit });
                }
                (filename.clone(), data.as_ref().clone())
            }
            InputFile::Path(path) => {
                let file = tokio::fs::File::open(path)
                    .await
                    .map_err(|_| Error::Operation {
                        operation: "读取上传文件",
                        message: "无法打开本地文件，请检查路径和权限".into(),
                    })?;
                let mut data = Vec::new();
                file.take(limit as u64 + 1)
                    .read_to_end(&mut data)
                    .await
                    .map_err(|_| Error::Operation {
                        operation: "读取上传文件",
                        message: "读取本地文件失败，请检查文件是否仍然存在及其权限".into(),
                    })?;
                if data.len() > limit {
                    return Err(Error::FileTooLarge { limit });
                }
                let filename = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .ok_or(Error::InvalidParameter {
                        message: "上传文件名必须是有效的 Unicode 文本",
                    })?
                    .to_owned();
                (filename, data)
            }
            _ => {
                return Err(Error::InvalidParameter {
                    message: "multipart 上传需要字节或本地路径，file_id 和 URL 应使用 JSON 请求",
                });
            }
        };

        if filename.is_empty() || filename.contains(['\r', '\n', '/', '\\']) {
            return Err(Error::InvalidParameter {
                message: "上传文件名不能为空或包含换行和目录分隔符",
            });
        }
        trace!(
            file_bytes = data.len(),
            "文件已完成有界读取，准备 multipart 上传"
        );
        Ok(Part {
            name: String::new(),
            filename: Some(filename),
            bytes: data,
        })
    }

    fn transport_error(&self, error: HttpError) -> Error {
        match transport_error(error) {
            Error::Network { message } => Error::Network {
                message: self.redact(message),
            },
            other => other,
        }
    }

    pub(crate) fn redact(&self, message: String) -> String {
        redact(message, &self.token)
    }

    pub(crate) fn token_key(&self) -> &str {
        &self.token
    }
}

impl fmt::Debug for ApiClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ApiClient")
            .field("token", &"[REDACTED]")
            .field("request_timeout", &self.request_timeout)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Envelope {
    ok: bool,
    result: Option<Value>,
    error_code: Option<i64>,
    description: Option<String>,
    parameters: Option<ResponseParameters>,
}

fn redact(message: String, token: &str) -> String {
    message.replace(token, "[REDACTED]")
}

fn transport_error(error: HttpError) -> Error {
    match error {
        HttpError::Configuration { message } => Error::InvalidParameter { message },
        HttpError::Timeout => Error::Timeout,
        other => Error::Network {
            message: other.to_string(),
        },
    }
}
