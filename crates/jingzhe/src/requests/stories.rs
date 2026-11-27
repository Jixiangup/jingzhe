use crate::ParseMode;
use crate::files::CollectAttachments;
use crate::{Attachment, InputStoryContent, MessageEntity, Method, Request, Story, StoryArea};
use serde::{Deserialize, Serialize};

/// 删除故事请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletestory>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteStory {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 故事标识符。
    story_id: i64,
}

impl std::fmt::Debug for DeleteStory {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteStory")
            .finish_non_exhaustive()
    }
}

impl DeleteStory {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletestory>。
    pub fn new(business_connection_id: impl Into<String>, story_id: i64) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            story_id,
        }
    }
}

impl Request for DeleteStory {
    type Response = bool;
    const METHOD: Method = Method::DeleteStory;
}

/// 编辑故事请求。
/// 官方文档：<https://core.telegram.org/bots/api#editstory>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditStory {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 故事标识符。
    story_id: i64,
    /// 内容。
    content: Box<InputStoryContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 区域。
    areas: Option<Vec<StoryArea>>,
}

impl std::fmt::Debug for EditStory {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("EditStory").finish_non_exhaustive()
    }
}

impl EditStory {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editstory>。
    pub fn new(
        business_connection_id: impl Into<String>,
        story_id: i64,
        content: impl Into<InputStoryContent>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            story_id,
            content: Box::new(content.into()),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            areas: None,
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#editstory>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#editstory>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#editstory>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置区域。
    /// 官方文档：<https://core.telegram.org/bots/api#editstory>。
    pub fn areas(mut self, value: impl Into<Vec<StoryArea>>) -> Self {
        self.areas = Some(value.into());
        self
    }
}

impl Request for EditStory {
    type Response = Story;
    const METHOD: Method = Method::EditStory;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.content.collect("/content", &mut attachments);
        attachments
    }
}

/// 帖子故事请求。
/// 官方文档：<https://core.telegram.org/bots/api#poststory>。
#[derive(Clone, Serialize, Deserialize)]
pub struct PostStory {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 内容。
    content: Box<InputStoryContent>,
    /// 活跃周期。
    active_period: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 区域。
    areas: Option<Vec<StoryArea>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 帖子目标聊天页面。
    post_to_chat_page: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
}

impl std::fmt::Debug for PostStory {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PostStory").finish_non_exhaustive()
    }
}

impl PostStory {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn new(
        business_connection_id: impl Into<String>,
        content: impl Into<InputStoryContent>,
        active_period: i64,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            content: Box::new(content.into()),
            active_period,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            areas: None,
            post_to_chat_page: None,
            protect_content: None,
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置区域。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn areas(mut self, value: impl Into<Vec<StoryArea>>) -> Self {
        self.areas = Some(value.into());
        self
    }

    /// 设置帖子目标聊天页面。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn post_to_chat_page(mut self, value: bool) -> Self {
        self.post_to_chat_page = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#poststory>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }
}

impl Request for PostStory {
    type Response = Story;
    const METHOD: Method = Method::PostStory;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.content.collect("/content", &mut attachments);
        attachments
    }
}

/// 转贴故事请求。
/// 官方文档：<https://core.telegram.org/bots/api#repoststory>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RepostStory {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 来源聊天标识符。
    from_chat_id: i64,
    /// 来源故事标识符。
    from_story_id: i64,
    /// 活跃周期。
    active_period: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 帖子目标聊天页面。
    post_to_chat_page: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
}

impl std::fmt::Debug for RepostStory {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RepostStory")
            .finish_non_exhaustive()
    }
}

impl RepostStory {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#repoststory>。
    pub fn new(
        business_connection_id: impl Into<String>,
        from_chat_id: i64,
        from_story_id: i64,
        active_period: i64,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            from_chat_id,
            from_story_id,
            active_period,
            post_to_chat_page: None,
            protect_content: None,
        }
    }

    /// 设置帖子目标聊天页面。
    /// 官方文档：<https://core.telegram.org/bots/api#repoststory>。
    pub fn post_to_chat_page(mut self, value: bool) -> Self {
        self.post_to_chat_page = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#repoststory>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }
}

impl Request for RepostStory {
    type Response = Story;
    const METHOD: Method = Method::RepostStory;
}
