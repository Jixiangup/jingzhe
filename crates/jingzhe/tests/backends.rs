//! 验证构造时的 HTTP 后端选择、歧义和配置错误。

use jingzhe::{ApiClient, Bot, BotConfig, Error, HttpBackend};

const TOKEN: &str = "123456:BACKEND_TEST";

#[test]
fn automatic_construction_requires_exactly_one_backend() -> anyhow::Result<()> {
    let enabled: Vec<_> = [HttpBackend::Reqwest, HttpBackend::Ureq]
        .into_iter()
        .filter(|backend| backend.is_enabled())
        .collect();
    if let [backend] = enabled.as_slice() {
        assert_eq!(
            Bot::new(BotConfig::new(TOKEN))?.client().backend(),
            *backend
        );
        assert_eq!(ApiClient::new(TOKEN)?.backend(), *backend);
        assert_eq!(
            Bot::new(BotConfig::new(TOKEN).api_url("http://localhost"))?
                .client()
                .backend(),
            *backend
        );
    } else {
        for result in [
            Bot::new(BotConfig::new(TOKEN)),
            Bot::new(BotConfig::new(TOKEN).api_url("http://localhost")),
        ] {
            let error = result
                .err()
                .ok_or_else(|| anyhow::anyhow!("后端不明确时构造 Bot 未报错"))?;
            assert!(matches!(error, Error::InvalidParameter { .. }));
            assert!(error.to_string().contains(if enabled.is_empty() {
                "未启用"
            } else {
                "显式指定"
            }));
            assert!(!error.to_string().contains(TOKEN));
        }
        assert!(ApiClient::new(TOKEN).is_err());
    }
    Ok(())
}

#[test]
fn explicit_construction_checks_backend_availability_and_preserves_selection() -> anyhow::Result<()>
{
    for backend in [HttpBackend::Reqwest, HttpBackend::Ureq] {
        if backend.is_enabled() {
            let bot = Bot::new(BotConfig::new(TOKEN).backend(backend))?.no_proxy()?;
            assert_eq!(bot.client().backend(), backend);
            let client = ApiClient::with_api_url_and_backend(TOKEN, "http://localhost", backend)?
                .proxy_url_with_bypass("http://127.0.0.1:7890", "localhost")?;
            assert_eq!(client.backend(), backend);
        } else {
            let error = Bot::new(BotConfig::new(TOKEN).backend(backend))
                .err()
                .ok_or_else(|| anyhow::anyhow!("未编译的后端未被拒绝"))?;
            assert!(matches!(error, Error::InvalidParameter { .. }));
            assert!(error.to_string().contains("未启用"));
        }
    }
    Ok(())
}
