//! 对所有启用后端验证传输协议、超时和异步响应读取。

use std::time::Duration;

use jingzhe_http::{Body, Client, Error, HttpBackend, Method, Part, ProxyMode, Request, Url};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_string, header, method, path},
};

fn backends() -> impl Iterator<Item = HttpBackend> {
    [HttpBackend::Reqwest, HttpBackend::Ureq]
        .into_iter()
        .filter(|backend| backend.is_enabled())
}

fn request(url: &str) -> anyhow::Result<Request> {
    Ok(Request {
        method: Method::POST,
        url: Url::parse(url)?,
        body: Body::json(b"{}".to_vec()),
        timeout: Duration::from_secs(2),
    })
}

#[test]
fn unavailable_and_ambiguous_backends_are_configuration_errors() -> anyhow::Result<()> {
    let enabled: Vec<_> = backends().collect();
    match enabled.as_slice() {
        [backend] => assert_eq!(Client::new()?.backend(), *backend),
        _ => assert!(matches!(Client::new(), Err(Error::Configuration { .. }))),
    }
    for backend in [HttpBackend::Reqwest, HttpBackend::Ureq] {
        assert_eq!(Client::with_backend(backend).is_ok(), backend.is_enabled());
    }
    Ok(())
}

#[tokio::test]
async fn every_backend_posts_json_and_preserves_status_and_response_bytes() -> anyhow::Result<()> {
    for backend in backends() {
        let server = MockServer::start().await;
        let expected = vec![42u8; 70_000];
        Mock::given(method("POST"))
            .and(path("/echo"))
            .and(header("content-type", "application/json"))
            .and(body_string("{}"))
            .respond_with(ResponseTemplate::new(429).set_body_bytes(expected.clone()))
            .expect(1)
            .mount(&server)
            .await;
        let client = Client::with_backend(backend)?.with_proxy(&ProxyMode::Disabled)?;
        let mut response = client
            .execute(request(&format!("{}/echo", server.uri()))?)
            .await?;
        assert_eq!(response.status(), 429);
        assert_eq!(response.content_length(), Some(expected.len() as u64));
        let mut actual = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            actual.extend_from_slice(&chunk);
        }
        assert_eq!(actual, expected);
        assert!(response.chunk().await?.is_none());
        server.verify().await;
    }
    Ok(())
}

#[tokio::test]
async fn timeouts_do_not_block_the_async_executor_or_retry() -> anyhow::Result<()> {
    for backend in backends() {
        let server = MockServer::start().await;
        Mock::given(path("/slow"))
            .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(500)))
            .expect(1)
            .mount(&server)
            .await;
        let client = Client::with_backend(backend)?.with_proxy(&ProxyMode::Disabled)?;
        let mut outgoing = request(&format!("{}/slow", server.uri()))?;
        outgoing.timeout = Duration::from_millis(200);
        let started = std::time::Instant::now();
        let (result, tick) = tokio::join!(client.execute(outgoing), async {
            tokio::time::sleep(Duration::from_millis(5)).await;
            std::time::Instant::now()
        });
        assert!(matches!(result, Err(Error::Timeout)), "{backend:?}");
        assert!(
            tick.duration_since(started) < Duration::from_millis(150),
            "阻塞操作占用了异步执行线程"
        );
        server.verify().await;
    }
    Ok(())
}

#[test]
fn multipart_escapes_parameters_and_preserves_binary_data() -> anyhow::Result<()> {
    let body = Body::multipart(vec![
        Part {
            name: "caption".into(),
            filename: None,
            bytes: "说明".as_bytes().to_vec(),
        },
        Part {
            name: "file".into(),
            filename: Some("quote\".bin".into()),
            bytes: vec![0, 255, 42],
        },
    ])?;
    let content_type = body
        .content_type
        .ok_or_else(|| anyhow::anyhow!("缺少 multipart Content-Type"))?;
    let boundary = content_type
        .strip_prefix("multipart/form-data; boundary=")
        .ok_or_else(|| anyhow::anyhow!("缺少 multipart 边界"))?;
    assert!(
        body.bytes
            .starts_with(format!("--{boundary}\r\n").as_bytes())
    );
    assert!(
        body.bytes
            .ends_with(format!("--{boundary}--\r\n").as_bytes())
    );
    assert!(body.bytes.windows(3).any(|bytes| bytes == [0, 255, 42]));
    assert!(String::from_utf8_lossy(&body.bytes).contains("filename=\"quote\\\".bin\""));
    assert!(
        Body::multipart(vec![Part {
            name: "bad\r\nheader".into(),
            filename: None,
            bytes: vec![]
        }])
        .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn https_without_tls_returns_a_configuration_error() -> anyhow::Result<()> {
    if cfg!(any(feature = "rustls-tls", feature = "native-tls")) {
        return Ok(());
    }
    for backend in backends() {
        let client = Client::with_backend(backend)?.with_proxy(&ProxyMode::Disabled)?;
        let error = client
            .execute(request("https://localhost/")?)
            .await
            .err()
            .ok_or_else(|| anyhow::anyhow!("缺少 TLS 时未报错"))?;
        assert!(matches!(error, Error::Configuration { .. }));
        assert!(error.to_string().contains("rustls-tls"));
        assert!(matches!(
            client.with_proxy(&ProxyMode::Explicit {
                url: "https://127.0.0.1:7890".into(),
                bypass: None,
            }),
            Err(Error::Configuration { .. })
        ));
    }
    Ok(())
}

#[tokio::test]
async fn response_body_reads_share_the_original_request_deadline() -> anyhow::Result<()> {
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    for backend in backends() {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut headers = Vec::new();
            while !headers.ends_with(b"\r\n\r\n") {
                if headers.len() > 8192 {
                    return Err(std::io::Error::other("测试请求头超出上限"));
                }
                headers.push(socket.read_u8().await?);
            }
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n")
                .await?;
            tokio::time::sleep(Duration::from_millis(300)).await;
            Ok::<_, std::io::Error>(())
        });
        let client = Client::with_backend(backend)?.with_proxy(&ProxyMode::Disabled)?;
        let mut outgoing = request(&format!("http://{address}/"))?;
        outgoing.method = Method::GET;
        outgoing.body = Body::default();
        outgoing.timeout = Duration::from_millis(100);
        let mut response = client.execute(outgoing).await?;
        assert_eq!(response.chunk().await?, Some(b"abc".to_vec()));
        assert!(
            matches!(response.chunk().await, Err(Error::Timeout)),
            "{backend:?}"
        );
        drop(response);
        server.await??;
    }
    Ok(())
}
