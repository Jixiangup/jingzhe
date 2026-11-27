use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 机器人名称。
/// 官方文档：<https://core.telegram.org/bots/api#botname>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotName {
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotName {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botname>。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人描述。
/// 官方文档：<https://core.telegram.org/bots/api#botdescription>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotDescription {
    /// 说明。
    pub description: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotDescription {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botdescription>。
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人简短描述。
/// 官方文档：<https://core.telegram.org/bots/api#botshortdescription>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotShortDescription {
    /// 简短描述。
    pub short_description: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotShortDescription {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botshortdescription>。
    pub fn new(short_description: impl Into<String>) -> Self {
        Self {
            short_description: short_description.into(),
            extra: BTreeMap::new(),
        }
    }
}
