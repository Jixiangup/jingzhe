//! Complete, versioned Telegram Bot API 10.5 protocol.
//!
//! All official methods, parameters, objects and unions live in this namespace.
//! Requests use the same [`crate::Bot::request`] transport as the ergonomic root API.
//! Constructors perform no I/O; Telegram validates server-side permissions and constraints.
//! Official documentation: <https://core.telegram.org/bots/api>.

mod generated;

pub use crate::{ChatId, InputFile};
pub use generated::*;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as DeserializeError};

use crate::Attachment;

impl From<&str> for RichText {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

/// A protocol flag whose only valid wire value is `true`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct True;

impl Serialize for True {
    fn serialize<SerializerType: Serializer>(
        &self,
        serializer: SerializerType,
    ) -> Result<SerializerType::Ok, SerializerType::Error> {
        serializer.serialize_bool(true)
    }
}

impl<'de> Deserialize<'de> for True {
    fn deserialize<DeserializerType: Deserializer<'de>>(
        deserializer: DeserializerType,
    ) -> Result<Self, DeserializerType::Error> {
        if bool::deserialize(deserializer)? {
            Ok(Self)
        } else {
            Err(DeserializerType::Error::custom(
                "this protocol flag must be true",
            ))
        }
    }
}

pub(crate) trait CollectAttachments {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>);
}

macro_rules! no_attachments {
    ($($kind:ty),* $(,)?) => {
        $(impl CollectAttachments for $kind {
            fn collect<'a>(&'a self, _pointer: &str, _attachments: &mut Vec<Attachment<'a>>) {}
        })*
    };
}

no_attachments!(String, bool, i64, f64, ChatId, True);

impl<Value: CollectAttachments> CollectAttachments for Option<Value> {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        if let Some(value) = self {
            value.collect(pointer, attachments);
        }
    }
}

impl<Value: CollectAttachments> CollectAttachments for Vec<Value> {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        for (index, value) in self.iter().enumerate() {
            value.collect(&format!("{pointer}/{index}"), attachments);
        }
    }
}

impl<Value: CollectAttachments> CollectAttachments for Box<Value> {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.as_ref().collect(pointer, attachments);
    }
}

impl CollectAttachments for InputFile {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        if self.is_upload() {
            attachments.push(Attachment::at(pointer, self));
        }
    }
}
