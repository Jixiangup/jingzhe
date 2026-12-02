---
title: 官方 AI Skill
description: 让 AI 编码助手使用准确、持续维护的惊蛰 Telegram Bot 开发指导。
---

惊蛰官方 skill 是一套面向 AI 编码助手的维护型说明。它指导助手先检查项目，再选择正确的路由方式、类型化请求、错误处理和验证流程，而不是凭记忆生成代码。

它不是运行时依赖。安装 skill 不会改变 `jingzhe` API，不会向用户项目添加 crate，也不会引入特定 provider 行为。

## 安装

可安装的 skill 是仓库目录 [`skills/jingzhe`](https://github.com/Jixiangup/jingzhe/tree/main/skills/jingzhe)，入口为 [`SKILL.md`](https://github.com/Jixiangup/jingzhe/blob/main/skills/jingzhe/SKILL.md)。

使用 Codex skill 安装器：

```sh title="终端"
python ~/.codex/skills/.system/skill-installer/scripts/install-skill-from-github.py \
  --repo Jixiangup/jingzhe \
  --path skills/jingzhe
```

其他 AI 编码工具也可以将 `SKILL.md` 及其引用文件作为工作区说明引入。

## Skill 目录

```text
skills/jingzhe/
├── SKILL.md
└── references/
    ├── patterns.md
    └── review-checklist.md
```

`SKILL.md` 包含必须遵守的工作流和正确性规则。只有任务需要详细代码模式或最终检查清单时，助手才读取 `references` 下的文件。

## Skill 能改善什么

- 要求助手先检查已安装版本和 feature，再使用 API。
- 使用 `BotConfig` 统一配置 API 地址、后端、超时、代理、文件限制、长轮询和命令菜单策略。
- 避免处理器注册顺序错误，以及把 `Context` 当作持久状态等常见问题。
- 说明 `Context` 与 `State` 的边界，包括如何保存 PostgreSQL 连接池等共享服务。
- 覆盖命令、类型化事件、类型化回调、消息兜底、Webhook 和长轮询。
- 强制显式错误传播、输出格式安全和验证命令。
- 让生成代码围绕库的公共抽象组织，而不是自己发明一套相邻 API。

## 和其他文档的关系

- 官网文档面向人解释库的设计和用法。
- Skill 面向 AI 编码助手，说明如何生成使用该库的应用代码。
- `AGENTS.md` 适用于修改 `jingzhe` 仓库本身，不适用于开发依赖已发布 crate 的外部应用。

当公共 API 或验证要求变化时，需要同步更新 skill 和本 Skill 栏目。
