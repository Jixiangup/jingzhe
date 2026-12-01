//! 验证双后端显式选择的提示以及代理重建时的日志行为。

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use jingzhe_http::{Client, HttpBackend, ProxyMode};

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .map_err(|_| io::Error::other("日志缓冲锁中毒"))?
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn explicit_selection_mentions_the_unused_feature_once_per_client() -> anyhow::Result<()> {
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_writer({
            let buffer = buffer.clone();
            move || buffer.clone()
        })
        .finish();
    tracing::subscriber::with_default(subscriber, || -> jingzhe_http::Result<()> {
        for backend in [HttpBackend::Reqwest, HttpBackend::Ureq]
            .into_iter()
            .filter(|backend| backend.is_enabled())
        {
            Client::with_backend(backend)?.with_proxy(&ProxyMode::Disabled)?;
        }
        Ok(())
    })?;
    let bytes = buffer
        .0
        .lock()
        .map_err(|_| anyhow::anyhow!("日志缓冲锁中毒"))?
        .clone();
    let logs = String::from_utf8(bytes)?;
    if HttpBackend::Reqwest.is_enabled() && HttpBackend::Ureq.is_enabled() {
        assert_eq!(logs.matches("已显式选择 HTTP 后端").count(), 2);
        assert!(logs.contains("unused_feature=\"ureq\""));
        assert!(logs.contains("unused_feature=\"reqwest\""));
    } else {
        assert!(!logs.contains("未使用的后端 feature"));
    }
    Ok(())
}
