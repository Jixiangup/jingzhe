# Rust 编码指南

- 代码的正确性和清晰度应优先考虑。除非另有规定，速度和效率是次要的。
- 保持代码美观、易读，按逻辑步骤使用空行分隔相关语句，避免将不同职责的操作紧密堆在一起。函数过长或包含多个独立步骤时，应合理拆分；不能仅依赖 `cargo fmt` 代替可读性检查。
- 不要编写组织结构或概括代码的注释。注释应该只用于解释代码编写的“原因”，例如当代码的编写方式比较复杂或不明显时。
- 除非是全新的逻辑组件，否则尽量在现有文件中实现功能，避免创建过多的小文件。
- 避免使用 `unwrap()`、`expect()` 等可能引发 panic 的方法。对于可恢复的错误，优先使用 `?` 传播错误。
- 谨慎使用索引等可能引发 panic 的操作。索引可能越界时，应使用 `get()` 等安全访问方式，并妥善处理不存在的情况。
- 不要使用 `let _ =` 等方式默默丢弃可能失败的操作返回的错误，必须妥善处理：
  - 使用 `?` 将错误传播给调用方，在返回类型和 API 文档中明确错误语义，并在必要时补充错误上下文。
  - 确实需要忽略错误并继续执行时，应显式记录错误，保持错误可见；例如，在项目提供相应方法时使用 `.log_err()`。该方法不是 Rust 标准库 API。
  - 需要自定义处理逻辑时，使用 `match` 或 `if let Err(...)` 显式处理错误。
  - 只需传播错误而不使用成功返回值时，直接写 `client.request(...).await?;`，避免多余的 `let _ = client.request(...).await?;`。后者同样会传播错误，但没有必要引入忽略值的绑定。
- 在实现可能失败的异步操作时，确保错误能够传播，以便用户获得有意义的反馈。
- 传播错误时必须补充必要的上下文，明确说明失败的操作、原因和可行的处理方式。不要直接向用户展示 `NotPresent` 等缺少上下文的底层错误。
- 不要创建名为 `mod.rs` 的文件。模块文件应使用 `src/some_module.rs`，而不是 `src/some_module/mod.rs`。
- 创建新的库 crate 时，必须在 `Cargo.toml` 的 `[lib]` 中通过 `path = "src/目录名.rs"` 显式指定入口文件，不使用默认的 `lib.rs`，以保持命名一致且含义清晰。入口文件应与 crate 目录同名，例如 `jingzhe` 目录使用 `src/jingzhe.rs`，`macros` 目录使用 `src/macros.rs`；包名可在 `Cargo.toml` 中单独配置。
- 除非明确要求，否则不要擅自添加创意性内容。
- 变量名应使用完整单词，避免缩写，例如使用 `queue`，而不是 `q`。
- 为了提高代码清晰度，在异步上下文中使用变量遮蔽来控制克隆变量的作用域，并尽量缩短借用的生命周期。例如：

  ```rust
  executor.spawn({
      let task_ran = task_ran.clone();
      async move {
          *task_ran.borrow_mut() = true;
      }
  });
  ```
- 使用花括号合并来自同一 crate 的导入，避免为每个类型单独编写 `use` 语句。

  推荐：

  ```rust
  use mdnotes_lib::{NoteError, Result};
  use mdnotes_lib::repository::{NoteRepository, fs::FileSystemRepository};
  ```

  避免：

  ```rust
  use mdnotes_lib::NoteError;
  use mdnotes_lib::Result;
  use mdnotes_lib::repository::NoteRepository;
  use mdnotes_lib::repository::fs::FileSystemRepository;
  ```
- 谨慎使用完整限定路径。函数签名中应优先使用已导入的类型，避免冗长的完整限定名称。

  推荐的函数签名：

  ```rust
  pub async fn handle_create(title: String, content: Option<String>) -> Result<()>
  ```

  避免的函数签名：

  ```rust
  pub async fn handle_create(title: String, content: Option<String>) -> mdnotes_lib::Result<()>
  ```
- 测试代码统一放在所属 crate 独立的 `tests/` 目录中，不在 `src/` 源文件中内嵌测试模块。
- 因业务变更而失去意义或不再适用的测试用例，应及时删除。
- 对于预期行为仍然有效、原本应成功却因改动失败的测试用例，应排查并修正实现或测试中的问题，使其重新通过；不得通过删除、忽略测试或削弱断言来掩盖问题。
- 每个 crate 的根目录都必须包含独立的 `README.md`。
- 涉及 Telegram Bot API 的 crate，必须在其 `README.md` 和 crate 级文档注释中提供官方 API 文档的完整 HTTP/HTTPS 地址：`https://core.telegram.org/bots/api`。
- 对应 Telegram Bot API 的方法，必须在 Rust 文档注释中提供直接指向该方法的官方文档完整 HTTP/HTTPS 地址，例如 `getMe` 对应 `https://core.telegram.org/bots/api#getme`。
- 项目统一使用 `tracing` 管理日志，按场景合理使用 `trace`、`debug`、`info`、`warn`、`error` 等级。日志应包含足够的上下文，便于用户开启详细日志后追踪执行过程、定位和排查问题。
