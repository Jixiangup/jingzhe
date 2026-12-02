---
title: Skill review checklist
description: Review AI-generated Jingzhe code for API correctness, routing, runtime behavior, safety, and verification.
---

Use this checklist when reviewing code generated with the official Jingzhe skill.

## API and project fit

- The code uses the installed `jingzhe` version and enabled features.
- Every request, type, method, and feature exists in the crate.
- The change extends the existing state and module structure.
- New dependencies are necessary and do not replace an existing crate capability.

## Construction and state

- One `Bot` owns the application entrypoint.
- `.state(...)` appears before every handler registration.
- `Context` is not used as persistent storage.
- Shared mutable state has an explicit synchronization or storage strategy.
- Secrets come from environment or configuration.

## Routing

- Command names are valid and unique.
- Only one handler is registered for each typed event field.
- Only one `.on_message(...)` fallback exists.
- The selected route matches the required priority.
- Typed callbacks use `.callback::<Data>(...)`; unmatched callbacks have a policy.
- Callback data is never treated as authorization.

## Telegram output and errors

- Typed builders are used instead of hand-written JSON.
- Network errors are propagated or handled visibly.
- External text is escaped for the selected parse mode.
- Message and caption limits are respected.
- Inline callback handlers do not assume a chat target exists.
- Reply behavior is intentional.

## Runtime

- Long polling is acceptable for the required processing model.
- Webhook code enables the `webhook` feature.
- Webhook URLs are HTTPS for the Telegram cloud API.
- Duplicate delivery and restarts are considered.
- The `CommandMenuPolicy` matches the required startup behavior.
- Automatic command publication is disabled when scoped or localized menus are managed elsewhere.

## Verification

- `cargo fmt --all -- --check` passes.
- `cargo check` passes.
- `cargo test` passes.
- Feature-specific checks pass when applicable.
- The final response only claims checks that were actually run.

Return to the [skill overview](/skill/overview/) or [development patterns](/skill/patterns/).
