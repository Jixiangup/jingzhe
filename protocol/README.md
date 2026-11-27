# Bot API 10.5 协议维护

官方协议文档：https://core.telegram.org/bots/api

`bot-api-10.5.json` 保存 2026 年 11 月 27 日核对的官方方法、字段表、说明和联合类型列表，以及人工核对的成功返回类型。覆盖 194 个方法、997 个参数、426 个类型和 1992 个字段。核对时官方 HTML 的 SHA-256 为 `ea8fed1f39618ac9543e448bdb0fb6d3c7f8e6af31c65c78a29f9dc2c2c0899c`；页面外围内容变化时 hash 可能变化，验证脚本比较的是协议表格。

生成协议及覆盖测试：

```sh
python3 tools/generate_bot_api.py
python3 tools/generate_bot_api.py --check
```

独立核对官方 HTML 中的所有方法、字段和联合类型列表：

```sh
python3 tools/verify_bot_api.py
python3 tools/verify_bot_api.py --html /path/to/api.html
```

生成器只使用 Python 标准库和项目的 rustfmt，不在 Cargo 构建时联网。输出是正常提交的 Rust 代码，使用者不需要 Python。更新官方版本时，应先审阅变更、更新快照和成功返回类型，再更新版本清单计数并重新生成；不能把未识别类型回退为原始 JSON 来通过覆盖检查。

线协议为 String、但官方明确支持 `attach://` 的输入媒体字段以 `InputFile` 建模，以支持本地字节和路径。固定 discriminator 和 true 标志使用受限类型。直接嵌套的对象使用 Box，防止大型 Update/Message 解析耗尽普通异步线程栈。未知对象字段通过 extra 保留；联合类型的分支仍严格对应当前快照。

`protocol_inventory.rs` 逐一测试所有方法的参数形状和成功响应类型，以及全部对象的顶层字段往返；这些合成值用于检查线协议，不是线上业务有效性或权限的证明。`protocol.rs` 补充多文件、嵌套媒体、证书、Inline Mode、Stars、类型化事件和流式下载的行为测试。未执行真实 Telegram 服务端到端测试。
