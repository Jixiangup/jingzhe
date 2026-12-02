//! 惊蛰的命令、事件属性宏和类型化回调派生宏。
//!
//! 官方协议：<https://core.telegram.org/bots/api#botcommand>、
//! <https://core.telegram.org/bots/api#update>、
//! <https://core.telegram.org/bots/api#inlinekeyboardbutton>。

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Fields, FnArg, GenericArgument, Ident, ItemFn, LitStr, PathArguments, Type,
    parse_macro_input,
};

fn library_path() -> TokenStream2 {
    match crate_name("jingzhe") {
        Ok(FoundCrate::Name(name)) => {
            let name = format_ident!("{}", name);
            quote!(::#name)
        }
        _ => quote!(::jingzhe),
    }
}

fn context_state(argument: &FnArg, label: &str) -> syn::Result<TokenStream2> {
    let argument = match argument {
        FnArg::Typed(argument) => argument,
        _ => {
            return Err(syn::Error::new_spanned(
                argument,
                format!("{label}必须接收 Context 参数"),
            ));
        }
    };
    let state = match argument.ty.as_ref() {
        Type::Path(path) => {
            let segment = path
                .path
                .segments
                .last()
                .ok_or_else(|| syn::Error::new_spanned(path, "缺少 Context 类型"))?;
            if segment.ident != "Context" {
                return Err(syn::Error::new_spanned(
                    path,
                    format!("{label}参数必须为 Context 或 Context<State>"),
                ));
            }
            match &segment.arguments {
                PathArguments::None => quote!(()),
                PathArguments::AngleBracketed(arguments) if arguments.args.len() == 1 => {
                    match arguments.args.first() {
                        Some(GenericArgument::Type(state)) => quote!(#state),
                        _ => {
                            return Err(syn::Error::new_spanned(
                                arguments,
                                "Context 泛型必须是状态类型",
                            ));
                        }
                    }
                }
                other => return Err(syn::Error::new_spanned(other, "Context 只接受一个状态类型")),
            }
        }
        other => {
            return Err(syn::Error::new_spanned(
                other,
                format!("{label}参数必须为 Context"),
            ));
        }
    };
    Ok(state)
}

/// 将异步 Context 处理函数转换为可逐个注册的命令定义。
///
/// 支持 `name` 和 `description` 字符串属性，名称默认来自函数名。
/// 只生成元数据和适配函数，不扫描全局函数，也不产生网络请求。
/// 官方命令约束：<https://core.telegram.org/bots/api#botcommand>。
#[proc_macro_attribute]
pub fn command(arguments: TokenStream, input: TokenStream) -> TokenStream {
    let mut name = None;
    let mut description = None;
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("name") {
            if name.is_some() {
                return Err(meta.error("name 不能重复设置"));
            }
            name = Some(meta.value()?.parse::<LitStr>()?);
        } else if meta.path.is_ident("description") {
            if description.is_some() {
                return Err(meta.error("description 不能重复设置"));
            }
            description = Some(meta.value()?.parse::<LitStr>()?);
        } else {
            return Err(meta.error("command 仅支持 name 和 description"));
        }
        Ok(())
    });
    parse_macro_input!(arguments with parser);
    let function = parse_macro_input!(input as ItemFn);

    expand_command(function, name, description)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_command(
    mut function: ItemFn,
    name: Option<LitStr>,
    description: Option<LitStr>,
) -> syn::Result<TokenStream2> {
    if function.sig.asyncness.is_none()
        || !function.sig.generics.params.is_empty()
        || function.sig.inputs.len() != 1
    {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "命令必须是无泛型的 async fn，且仅接收一个 Context 参数",
        ));
    }

    let argument = function
        .sig
        .inputs
        .first()
        .ok_or_else(|| syn::Error::new_spanned(&function.sig, "命令必须接收 Context 参数"))?;
    let state = context_state(argument, "命令")?;

    let identifier = function.sig.ident.clone();
    let default_name = identifier.to_string().trim_start_matches("r#").to_owned();
    let name = name.unwrap_or_else(|| LitStr::new(&default_name, identifier.span()));
    let value = name.value();
    if !(1..=32).contains(&value.len())
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(syn::Error::new_spanned(
            &name,
            "命令名须为 1–32 个小写字母、数字或下划线",
        ));
    }
    let description = description.unwrap_or_else(|| name.clone());
    if !(1..=256).contains(&description.value().chars().count()) {
        return Err(syn::Error::new_spanned(
            &description,
            "命令说明必须为 1–256 个字符",
        ));
    }

    let implementation = format_ident!("__jingzhe_command_{}", identifier);
    let visibility = function.vis.clone();
    let attributes = function.attrs.clone();
    function.sig.ident = implementation.clone();
    function.vis = syn::Visibility::Inherited;
    let library = library_path();

    Ok(quote! {
        #function

        #(#attributes)*
        #[allow(non_upper_case_globals)]
        #visibility const #identifier: #library::CommandDefinition<#state> =
            #library::CommandDefinition::new(#name, #description, |context| {
                ::std::boxed::Box::pin(async move {
                    #implementation(context).await.map_err(::core::convert::Into::into)
                })
            });
    })
}

struct EventSpec {
    variant: Ident,
    field: Ident,
    boxed: bool,
}

fn event_spec(path: &syn::Path) -> syn::Result<EventSpec> {
    let variant = path
        .segments
        .last()
        .ok_or_else(|| syn::Error::new_spanned(path, "event 必须指定 UpdateEvent 变体"))?;
    let event_enum = path.segments.iter().rev().nth(1);
    if !event_enum.is_some_and(|segment| segment.ident == "UpdateEvent") {
        return Err(syn::Error::new_spanned(
            path,
            "event 参数必须使用 UpdateEvent::Variant",
        ));
    }

    let variant_name = variant.ident.to_string();
    let (field, boxed) = match variant_name.as_str() {
        "Message" => ("message", false),
        "EditedMessage" => ("edited_message", false),
        "ChannelPost" => ("channel_post", false),
        "EditedChannelPost" => ("edited_channel_post", false),
        "CallbackQuery" => ("callback_query", false),
        "BusinessConnection" => ("business_connection", true),
        "BusinessMessage" => ("business_message", true),
        "EditedBusinessMessage" => ("edited_business_message", true),
        "DeletedBusinessMessages" => ("deleted_business_messages", true),
        "GuestMessage" => ("guest_message", true),
        "MessageReaction" => ("message_reaction", true),
        "MessageReactionCount" => ("message_reaction_count", true),
        "InlineQuery" => ("inline_query", true),
        "ChosenInlineResult" => ("chosen_inline_result", true),
        "WidgetQuery" => ("widget_query", true),
        "SharedWidgetQuery" => ("shared_widget_query", true),
        "ShippingQuery" => ("shipping_query", true),
        "PreCheckoutQuery" => ("pre_checkout_query", true),
        "PurchasedPaidMedia" => ("purchased_paid_media", true),
        "Poll" => ("poll", true),
        "PollAnswer" => ("poll_answer", true),
        "MyChatMember" => ("my_chat_member", true),
        "ChatMember" => ("chat_member", true),
        "ChatJoinRequest" => ("chat_join_request", true),
        "ChatBoost" => ("chat_boost", true),
        "RemovedChatBoost" => ("removed_chat_boost", true),
        "ManagedBot" => ("managed_bot", true),
        "Subscription" => ("subscription", true),
        "StoppedMessageGeneration" => ("stopped_message_generation", true),
        _ => {
            return Err(syn::Error::new_spanned(
                variant,
                format!("不支持的 UpdateEvent::{variant_name}"),
            ));
        }
    };

    Ok(EventSpec {
        variant: variant.ident.clone(),
        field: Ident::new(field, variant.ident.span()),
        boxed,
    })
}

/// 将异步事件处理函数转换为可逐个注册的类型化事件定义。
///
/// 参数必须写成 `UpdateEvent::Variant`，函数接收 `Context` 和对应事件模型。
/// 只生成注册定义，不扫描全局函数，也不产生网络请求。
/// 官方文档：<https://core.telegram.org/bots/api#update>。
#[proc_macro_attribute]
pub fn event(arguments: TokenStream, input: TokenStream) -> TokenStream {
    let path = parse_macro_input!(arguments as syn::Path);
    let function = parse_macro_input!(input as ItemFn);

    expand_event(function, &path)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_event(mut function: ItemFn, path: &syn::Path) -> syn::Result<TokenStream2> {
    if function.sig.asyncness.is_none()
        || !function.sig.generics.params.is_empty()
        || function.sig.inputs.len() != 2
    {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "事件处理器必须是无泛型的 async fn，且接收 Context 和事件模型两个参数",
        ));
    }

    let mut inputs = function.sig.inputs.iter();
    let context_argument = inputs
        .next()
        .ok_or_else(|| syn::Error::new_spanned(&function.sig, "事件处理器缺少 Context 参数"))?;
    let event_argument = inputs
        .next()
        .ok_or_else(|| syn::Error::new_spanned(&function.sig, "事件处理器缺少事件模型参数"))?;
    let state = context_state(context_argument, "事件处理器")?;
    let event_type = match event_argument {
        FnArg::Typed(argument) => argument.ty.as_ref(),
        _ => {
            return Err(syn::Error::new_spanned(
                event_argument,
                "事件处理器必须接收事件模型参数",
            ));
        }
    };
    let spec = event_spec(path)?;

    let identifier = function.sig.ident.clone();
    let implementation = format_ident!("__jingzhe_event_{}", identifier);
    let visibility = function.vis.clone();
    let attributes = function.attrs.clone();
    function.sig.ident = implementation.clone();
    function.vis = syn::Visibility::Inherited;
    let library = library_path();
    let variant = spec.variant;
    let field = spec.field;
    let field_name = LitStr::new(&field.to_string(), field.span());
    let extraction = if spec.boxed {
        quote!(context.event().#field.as_deref().cloned())
    } else {
        quote!(context.event().#field.clone())
    };

    Ok(quote! {
        #function

        #(#attributes)*
        #[allow(non_upper_case_globals)]
        #visibility const #identifier: #library::EventDefinition<#state> =
            #library::EventDefinition::new(#library::UpdateEvent::#variant, |context| {
                ::std::boxed::Box::pin(async move {
                    let event: #event_type = #extraction.ok_or_else(|| #library::Error::Operation {
                        operation: "提取类型化事件",
                        message: ::std::format!("Update.{} 字段缺失", #field_name),
                    })?;
                    #implementation(context, event)
                        .await
                        .map_err(::core::convert::Into::into)
                })
            });
    })
}

/// 为无泛型枚举生成稳定、带版本和命名空间的回调编码。
///
/// 格式为 `类型名:1:变体名:JSON元组`，支持无字段、命名字段和元组变体。
/// 各字段需支持 serde 的 Serialize 和 DeserializeOwned。
/// 官方字节上限：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
#[proc_macro_derive(CallbackData, attributes(callback_data))]
pub fn callback_data(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_callback(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_callback(input: DeriveInput) -> syn::Result<TokenStream2> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "CallbackData 暂不支持泛型枚举",
        ));
    }
    let mut wire_namespace = None;
    let mut wire_version = None;

    for attribute in &input.attrs {
        if !attribute.path().is_ident("callback_data") {
            continue;
        }
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("namespace") {
                if wire_namespace.is_some() {
                    return Err(meta.error("namespace 不能重复设置"));
                }
                wire_namespace = Some(meta.value()?.parse::<LitStr>()?);
            } else if meta.path.is_ident("version") {
                if wire_version.is_some() {
                    return Err(meta.error("version 不能重复设置"));
                }
                let value = meta.value()?.parse::<syn::LitInt>()?;
                let version = value.base10_parse::<u16>()?;
                if version == 0 {
                    return Err(meta.error("回调版本必须大于零"));
                }
                wire_version = Some(version);
            } else {
                return Err(meta.error("callback_data 仅支持 namespace 和 version"));
            }
            Ok(())
        })?;
    }

    let enumeration = match input.data {
        Data::Enum(enumeration) => enumeration,
        _ => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "CallbackData 只能派生于枚举",
            ));
        }
    };
    let name = &input.ident;
    let namespace = wire_namespace
        .map(|value| value.value())
        .unwrap_or_else(|| name.to_string().trim_start_matches("r#").to_owned());
    if namespace.is_empty() || namespace.contains(':') || namespace.chars().any(char::is_control) {
        return Err(syn::Error::new_spanned(
            name,
            "回调命名空间不能为空或包含冒号、控制字符",
        ));
    }
    let version = wire_version.unwrap_or(1);
    let prefix = format!("{namespace}:{version}:");
    let any_prefix = format!("{namespace}:");
    let library = library_path();
    let mut encoders = Vec::new();
    let mut decoders = Vec::new();

    for variant in enumeration.variants {
        let variant_name = &variant.ident;
        let wire_name = variant_name.to_string().trim_start_matches("r#").to_owned();
        let fields: Vec<_> = variant
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                field
                    .ident
                    .clone()
                    .unwrap_or_else(|| format_ident!("field_{}", index))
            })
            .collect();
        let types: Vec<_> = variant.fields.iter().map(|field| &field.ty).collect();
        let pattern = match &variant.fields {
            Fields::Unit => quote!(Self::#variant_name),
            Fields::Named(_) => quote!(Self::#variant_name { #(#fields),* }),
            Fields::Unnamed(_) => quote!(Self::#variant_name(#(#fields),*)),
        };
        let tuple = if fields.is_empty() {
            quote!(())
        } else {
            quote!((#(#fields,)*))
        };
        let tuple_type = if fields.is_empty() {
            quote!(())
        } else {
            quote!((#(#types,)*))
        };

        encoders.push(quote! { #pattern => #library::__private::encode_callback(#namespace, #version, #wire_name, &#tuple) });
        decoders.push(quote! {
            #wire_name => {
                let #tuple: #tuple_type = #library::__private::serde_json::from_str(payload)
                    .map_err(|_| #library::Error::CallbackData { message: "回调载荷损坏或字段不兼容，请刷新按钮" })?;
                Ok(Some(#pattern))
            }
        });
    }

    Ok(quote! {
        impl #library::CallbackData for #name {
            fn namespace() -> &'static str { #namespace }
            fn version() -> u16 { #version }

            fn encode(&self) -> #library::Result<::std::string::String> {
                match self { #(#encoders),* }
            }

            fn decode(data: &str) -> #library::Result<::core::option::Option<Self>> {
                let Some(rest) = data.strip_prefix(#prefix) else {
                    return if data.starts_with(#any_prefix) {
                        Err(#library::Error::CallbackData { message: "回调版本已经过期，请刷新按钮" })
                    } else { Ok(None) };
                };
                if !(1..=64).contains(&data.len()) {
                    return Err(#library::Error::CallbackData { message: "回调数据必须为 1–64 字节" });
                }
                let (variant, payload) = rest.split_once(':')
                    .ok_or(#library::Error::CallbackData { message: "回调载荷格式无效，请刷新按钮" })?;
                match variant {
                    #(#decoders),*,
                    _ => Err(#library::Error::CallbackData { message: "未知回调操作，请刷新按钮" }),
                }
            }
        }
    })
}
