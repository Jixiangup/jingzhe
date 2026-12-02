use jingzhe::*;

macro_rules! event_handlers {
    ($($name:ident => $variant:ident: $event:ty),* $(,)?) => {
        $(
            #[event(jingzhe::UpdateEvent::$variant)]
            async fn $name(_context: Context, _event: $event) -> anyhow::Result<()> {
                Ok(())
            }
        )*
    };
}

event_handlers! {
    on_message => Message: Message,
    on_edited_message => EditedMessage: Message,
    on_channel_post => ChannelPost: Message,
    on_edited_channel_post => EditedChannelPost: Message,
    on_callback_query => CallbackQuery: CallbackQuery,
    on_business_connection => BusinessConnection: BusinessConnection,
    on_business_message => BusinessMessage: Message,
    on_edited_business_message => EditedBusinessMessage: Message,
    on_deleted_business_messages => DeletedBusinessMessages: BusinessMessagesDeleted,
    on_guest_message => GuestMessage: Message,
    on_message_reaction => MessageReaction: MessageReactionUpdated,
    on_message_reaction_count => MessageReactionCount: MessageReactionCountUpdated,
    on_inline_query => InlineQuery: InlineQuery,
    on_chosen_inline_result => ChosenInlineResult: ChosenInlineResult,
    on_widget_query => WidgetQuery: WidgetQuery,
    on_shared_widget_query => SharedWidgetQuery: SharedWidgetQuery,
    on_shipping_query => ShippingQuery: ShippingQuery,
    on_pre_checkout_query => PreCheckoutQuery: PreCheckoutQuery,
    on_purchased_paid_media => PurchasedPaidMedia: PaidMediaPurchased,
    on_poll => Poll: Poll,
    on_poll_answer => PollAnswer: PollAnswer,
    on_my_chat_member => MyChatMember: ChatMemberUpdated,
    on_chat_member => ChatMember: ChatMemberUpdated,
    on_chat_join_request => ChatJoinRequest: ChatJoinRequest,
    on_chat_boost => ChatBoost: ChatBoostUpdated,
    on_removed_chat_boost => RemovedChatBoost: ChatBoostRemoved,
    on_managed_bot => ManagedBot: ManagedBotUpdated,
    on_subscription => Subscription: BotSubscriptionUpdated,
    on_stopped_message_generation => StoppedMessageGeneration: MessageGenerationStopped,
}

fn main() {
    assert_eq!(on_inline_query.event(), UpdateEvent::InlineQuery);
    assert_eq!(on_message.event(), UpdateEvent::Message);
}
