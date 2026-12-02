---
title: Official AI skill
description: Give AI coding assistants a precise, maintained guide to building Telegram bots with Jingzhe.
---

The official Jingzhe skill is a maintained instruction set for AI coding assistants. It tells the assistant how to inspect a project, choose the right routing model, use typed requests, handle errors, and verify generated code.

It is not a runtime dependency. Installing the skill does not change the `jingzhe` API, add crates to the user's project, or introduce provider-specific behavior.

## Install

The installable skill is the repository folder [`skills/jingzhe`](https://github.com/Jixiangup/jingzhe/tree/main/skills/jingzhe). Its entrypoint is [`SKILL.md`](https://github.com/Jixiangup/jingzhe/blob/main/skills/jingzhe/SKILL.md).

With the Codex skill installer:

```sh title="Terminal"
python ~/.codex/skills/.system/skill-installer/scripts/install-skill-from-github.py \
  --repo Jixiangup/jingzhe \
  --path skills/jingzhe
```

Other AI coding tools can include `SKILL.md` and the referenced files as workspace instructions.

## Skill layout

```text
skills/jingzhe/
├── SKILL.md
└── references/
    ├── patterns.md
    └── review-checklist.md
```

`SKILL.md` contains the required workflow and non-negotiable correctness rules. References are loaded only when the task needs detailed patterns or a final review checklist.

## What the skill improves

- It makes the assistant inspect the installed version and features before using an API.
- It uses `BotConfig` as the single construction path for API URL, backend, timeout, proxy, file limits, polling, and command menu policy.
- It prevents common routing mistakes such as registering state after handlers or treating `Context` as persistent state.
- It explains the `Context` and `State` boundary, including storing shared clients such as PostgreSQL pools.
- It covers commands, typed events, typed callbacks, message fallbacks, Webhook, and long polling.
- It requires explicit error propagation, formatting safety, and verification commands.
- It keeps generated code aligned with the library's public abstractions instead of inventing adjacent APIs.

## Relationship to other documentation

- The website explains the library to people.
- The skill explains how an AI assistant should build consumer code with the library.
- `AGENTS.md` applies when changing the `jingzhe` repository itself, not when building an application that depends on the published crate.

When public APIs or validation requirements change, update the skill and this Skill section together.
