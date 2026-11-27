use jingzhe::KeyboardButtonRequestChat;
use serde_json::json;

fn main() {
    KeyboardButtonRequestChat::new(1, false)
        .user_administrator_rights(json!({"can_manage_chat": true}));
}
