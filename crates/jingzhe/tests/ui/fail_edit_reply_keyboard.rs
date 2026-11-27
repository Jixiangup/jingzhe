use jingzhe::{EditMessageText, ReplyKeyboardMarkup};

fn main() {
    EditMessageText::new(42, 7, "edited")
        .reply_markup(ReplyKeyboardMarkup::new().row(["menu"]));
}
