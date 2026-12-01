use std::{error::Error as StandardError, time::Duration};

use ::reqwest::{
    Client, Error as ReqwestError, NoProxy, Proxy, Response as ReqwestResponse, redirect::Policy,
    retry,
};

use crate::{
    ChunkFuture, Error, ProxyMode, Request, Response, ResponseBody, ResponseFuture, Result,
    Transport,
};

pub(super) struct Backend(Client);

impl Backend {
    pub(super) fn new(proxy: &ProxyMode) -> Result<Self> {
        let mut builder = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .redirect(Policy::none())
            .retry(retry::never());
        #[cfg(feature = "rustls-tls")]
        {
            builder = builder.use_rustls_tls();
        }
        #[cfg(all(not(feature = "rustls-tls"), feature = "native-tls"))]
        {
            builder = builder.use_native_tls();
        }

        match proxy {
            ProxyMode::Environment => {}
            ProxyMode::Disabled => {
                builder = builder.no_proxy();
            }
            ProxyMode::Explicit { url, bypass } => {
                let proxy = Proxy::all(url)
                    .map_err(|_| Error::Configuration {
                        message: "无法构建 HTTP 代理，请检查地址与认证配置",
                    })?
                    .no_proxy(match bypass {
                        Some(value) => NoProxy::from_string(value),
                        None => NoProxy::from_env(),
                    });
                builder = builder.proxy(proxy);
            }
        }
        builder.build().map(Self).map_err(network_error)
    }
}

impl Transport for Backend {
    fn execute(&self, request: Request) -> ResponseFuture<'_> {
        Box::pin(async move {
            let mut builder = self
                .0
                .request(request.method, request.url)
                .timeout(request.timeout);
            if let Some(content_type) = request.body.content_type {
                builder = builder.header("content-type", content_type);
            }
            let response = builder
                .body(request.body.bytes)
                .send()
                .await
                .map_err(network_error)?;
            Ok(Response {
                status: response.status().as_u16(),
                content_length: response.content_length(),
                body: Box::new(Body(response)),
                deadline: None,
            })
        })
    }
}

struct Body(ReqwestResponse);

impl ResponseBody for Body {
    fn chunk(&mut self) -> ChunkFuture<'_> {
        Box::pin(async move {
            self.0
                .chunk()
                .await
                .map(|chunk| chunk.map(|bytes| bytes.to_vec()))
                .map_err(network_error)
        })
    }
}

fn network_error(error: ReqwestError) -> Error {
    if error.is_timeout() {
        return Error::Timeout;
    }

    // 请求路径包含 Bot Token，reqwest 的错误必须先移除 URL。
    let error = error.without_url();
    let mut message = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    Error::Network { message }
}
