use std::sync::Arc;

use crate::{
    ApiClient, Chat, Error, Message, ReplyParameters, Request, Result, SendMessage, Update, User,
};

/// 当前事件的处理上下文，状态和客户端均通过 Arc 共享。
///
/// 每次事件创建新的 Context，不承担跨消息流程持久化职责。
pub struct Context<State = ()> {
    pub(crate) client: Arc<ApiClient>,
    pub(crate) state: Arc<State>,
    pub(crate) update: Arc<Update>,
}

impl<State> Clone for Context<State> {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            state: self.state.clone(),
            update: self.update.clone(),
        }
    }
}

impl<State> Context<State> {
    /// 返回共享应用状态，不要求 State 实现 Clone。
    pub fn state(&self) -> &State {
        &self.state
    }

    /// 返回当前更新及其原始 update_id。
    pub fn event(&self) -> &Update {
        &self.update
    }

    /// Decode the current update using every Bot API 10.5 field and event type.
    /// Unknown fields retained by the ergonomic model are included in this conversion.
    /// Official documentation: <https://core.telegram.org/bots/api#update>.
    ///
    /// # Errors
    /// Returns a contextual decoding error if a known protocol field has an invalid shape.
    pub fn api_event(&self) -> Result<crate::api::Update> {
        let value = serde_json::to_value(self.event()).map_err(|error| Error::Encode {
            message: self
                .client
                .redact(format!("编码当前更新以读取完整 Bot API 类型失败：{error}")),
        })?;
        serde_json::from_value(value).map_err(|error| Error::Decode {
            message: self.client.redact(format!(
                "解析当前更新的 Bot API 10.5 字段失败，请检查事件字段和协议版本：{error}"
            )),
        })
    }

    /// 返回当前事件关联的消息；没有消息时返回 None。
    pub fn message(&self) -> Option<&Message> {
        self.update
            .message
            .as_ref()
            .or(self.update.edited_message.as_ref())
            .or(self.update.channel_post.as_ref())
            .or(self.update.edited_channel_post.as_ref())
            .or_else(|| {
                self.update
                    .callback_query
                    .as_ref()
                    .and_then(|query| query.message.as_ref())
            })
    }

    /// 返回当前聊天；内联回调及某些未知事件没有聊天。
    pub fn chat(&self) -> Option<&Chat> {
        self.message().map(|message| &message.chat)
    }

    /// 返回当前事件发起者；不会伪造缺失的用户。
    pub fn sender(&self) -> Option<&User> {
        self.update
            .callback_query
            .as_ref()
            .map(|query| &query.from)
            .or_else(|| self.message().and_then(|message| message.from.as_ref()))
    }

    /// 通过共享客户端执行请求，错误完整传播。
    /// 官方协议：<https://core.telegram.org/bots/api#making-requests>。
    ///
    /// # 错误
    /// 返回请求校验、编码、网络、超时及 Telegram API 等错误。
    pub async fn request<RequestType: Request>(
        &self,
        request: RequestType,
    ) -> Result<RequestType::Response> {
        self.client.request(request).await
    }

    /// 向当前聊天发送纯文本，默认引用当前可访问且 ID 非零的消息。
    ///
    /// 只有聊天但没有可引用消息时，发送普通消息。没有聊天时返回明确错误。
    /// 显式禁用引用可用 `reply_with(text, None)`；键盘等参数可用 `request(SendMessage)`。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    ///
    /// # 错误
    /// 没有聊天目标，或消息请求失败时返回错误。
    pub async fn reply(&self, text: impl Into<String>) -> Result<Message> {
        let parameters = self
            .message()
            .filter(|message| message.date != 0 && message.id > 0)
            .map(|message| ReplyParameters::new(message.id));

        self.reply_with(text, parameters).await
    }

    /// 显式控制回复引用，传 None 时不引用消息。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    ///
    /// # 错误
    /// 没有聊天目标，或消息请求失败时返回错误。
    pub async fn reply_with(
        &self,
        text: impl Into<String>,
        parameters: Option<ReplyParameters>,
    ) -> Result<Message> {
        let chat = self.chat().ok_or(Error::InvalidParameter {
            message: "当前事件没有聊天目标，不能回复；请显式指定 SendMessage 的 chat_id",
        })?;
        let mut request = SendMessage::new(chat.id, text);

        if let Some(parameters) = parameters {
            request = request.reply_parameters(parameters);
        }

        self.request(request).await
    }
}
