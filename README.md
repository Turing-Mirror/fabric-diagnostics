# fabric-diagnostics

面向 GPT-SoVITS Fabric 与 RVC Fabric 的独立 Rust 诊断库。输入本次操作的原始证据，输出 v1 诊断、语言键、编号步骤与动作标识。库不访问网络或文件，不启动进程，不修改设置，不执行恢复动作。

当前版本为 0.1.0，输出 schema 为 1。[动作协议](docs/actions.md)说明两端已有能力和需要适配的动作；[实现报告](docs/implementation-v1.md)列出规则、证据与验证结果。

## API

`src/lib.rs` 提供 `Evidence`、`Context`、`Feature`、`Diagnostic`、封闭的 `Action` 枚举及 `diagnose(&Evidence)`。`Map` 是 `serde_json::Map<String, Value>` 的别名。

```rust
use std::collections::BTreeMap;
use fabric_diagnostics::{diagnose, Backend, Evidence, Feature, Outcome};

let mut evidence = Evidence::new(Feature::Training, "job-123/attempt-2/error-1");
evidence.stage = Some("sovits".into());
evidence.job_id = Some("job-123".into());
evidence.attempt = Some(2);
evidence.source_code = Some("train.oom".into());
evidence.text = "torch.cuda.OutOfMemoryError: CUDA out of memory".into();
evidence.log_ref = Some("run-123/attempt-2".into());
evidence.context.backend = Some(Backend::Cuda);
evidence.context.batch = Some(BTreeMap::from([("sovits".into(), 4)]));
evidence.context.outcome = Some(Outcome::Failed);

let diagnostic = diagnose(&evidence);
assert_eq!(diagnostic.schema, 1);
assert_eq!(diagnostic.code, "diag.oom_gpu");
assert!(diagnostic.is_failure());
assert_eq!(diagnostic.detail.text, evidence.text);
let payload = serde_json::to_value(&diagnostic).unwrap();
assert_eq!(payload["scope"]["feature"], "training");
```

输出字段固定为 `schema, error_id, scope, code, source_code, confidence, title, cause, steps, actions, detail`。`scope` 包含 `feature, stage, job_id, attempt`；`detail` 包含 `text, log_ref, truncated`。不省略 null 或空对象。`Feature` 按 serde lowercase 序列化，例如 `realtimevoicechange`、`enginestart`，不是 snake_case。[Serde 相邻标签表示](https://serde.rs/enum-representations.html)用于保证所有动作均为 `{id, params}`，包括没有参数的动作。

`error_id` 由调用方提供，事件、invoke 拒绝与轮询应复用同一值。`job_id`、`attempt`、`log_ref` 也由调用方提供，未知时用 None。旧 `source_code` 保留原值，匹配时兼容 `msg.` 前缀。`source_params` 不直接传播到主文案，也不作为实际批大小的替代来源。

## 证据采集与接入

1. 在 Rust 接收 worker 错误或命令失败时保留原始错误链，先诊断，再调用旧翻译函数。没有 JSON 的导入或启动崩溃也能使用 stderr、退出状态及结构化系统错误。
2. 只传本次运行、本次尝试的日志片段。对常驻 worker 使用请求编号或开始、结束偏移划界；不要把整份 train.log 或日记日志交给库扫描。库只使用 `text`，不读取 `log_ref` 指向的内容。
3. `Context.text_stage` 可声明片段来源阶段。它与 `Evidence.stage` 不一致时，整段文字不参与诊断。另支持调用方插入的 `[stage=sovits]`、`[stage=gpt]` 行标记，直至下一个标记都是该阶段；未标记的文字视作当前阶段。未标记的旧日志无法可靠自动识别，仍须由调用方正确切片。结构化字段应始终属于当前操作。
4. `os_error` 使用 Windows 原生错误码，不传 POSIX errno。例如 Windows 5 与 POSIX 5 不是同一含义。`http_status`、异常类型及系统码先于有单词、数字边界的短语；1455 优先于 DLL 包装。模型读取、音频解码、音频设备、端口等规则需要正确的 `Context.operation` 或规范阶段。
5. `Context` 全部为可选值，包括实际 backend、precision、按阶段的 batch、device_names、sample_rate、target_disk_path、resource_id。`operation` 表示真实失败操作；`executable` 是本次实际启动的程序，用来区分 FFmpeg 缺失与输入文件缺失。禁止根据显卡名字猜精度，或根据当前表单代替失败任务的参数。
6. 将操作终态传入 `Context.outcome`。成功降级用 `Succeeded`，取消用 `Cancelled`，失败用 `Failed`；省略时按待诊断失败处理。不能仅凭一次进程退出码为 0，或日志中出现 success，就推断整个任务成功。`diag.recovered` 与 `diag.cancelled` 的 `is_failure()` 为 false，界面不显示错误卡。已明确恢复的 faiss AVX2 导入错误会从匹配文字中排除，但原文仍保留在 detail。
7. 部分失败使用 `Outcome::Partial` 和 `Context.counts`，或提供同时含失败及成功或跳过项的计数。总数、成功、失败、跳过数原样保存在 `title.params`，不新增 v1 顶层字段；已知失败计数不会被 aggregate success 覆盖。逐个失败条目应另行诊断，不能用整批一个原因解释所有条目。
8. 有效 batch 只读取当前阶段的 `Context.batch`，可编辑阶段是 RVC 的 `train`、GSV 的 `sovits` 与 `gpt`。只有当前值大于 1 才建议 `max(1, current / 2)`；动作还要求有 job_id。缺参数、其他阶段的参数以及旧 source_params.batch 都不会产生猜测值。原队列的重试保留旧参数，调整后应提交新任务。
9. `retry_safe` 表示确有可用的用户重试入口且操作可以重入。默认只为下载以及有 job_id 的训练任务提供未知错误重试步骤；调用方可覆盖。它不触发自动重试，也不改动现有下载重连和计算降级策略。

阶段兜底覆盖全部 16 个 Feature，并区分训练的 `sovits/gpt/format/prepare`；未知训练阶段使用通用训练标题，不把脚本名拼进主文案。规则及作用域集中在 `src/rules/`，处理配方在 `src/recipes.rs`。

## 前端消费

将 `locales::CATALOGS` 或 `locales/*.json` 并入现有 i18n。先解析 title/cause/steps 的语言键与参数，然后交给现有 ErrorNote；steps 渲染为有序列表。`cause = null` 且仍为失败时，显示 `diag.cause.unknown`。不要重新从 detail 或已翻译字符串猜原因。

动作标签使用 `diag.action.<id>`。按照 [动作支持表](docs/actions.md)过滤本客户端未接入的动作，手动步骤仍可使用。用户点击后由应用执行动作并反馈结果；仅打开页面不能宣称已经修复。

`detail.text` 原样保留输入文字，`truncated` 原样保留调用方标记。调用方应在本次日志中保存完整 Evidence，包括结构化参数；复制完整错误时使用本次诊断与完整记录。若记录已截断或不可读取，应明确说明缺失，不伪称完整。原始路径、脚本名及退出信息只进入详情或日志。

104 个平面语言键均以 `diag.` 开头。zh-CN 为正式中文文案；zh-TW、en-US、ja-JP、ko-KR、es-ES、fr-FR、ru-RU 当前均为相同的英文占位文本，等待前端负责人翻译，不能当作已完成七语本地化。

中文入口名称核对自两端当前 `app/i18n/locales/zh-CN.json`：`nav.plaza=社区`，`s.1252c81119=下载模型`，`nav.help=说明`，`nav.more=其他`；RVC 的 `s.trainBatch=批次`、`settings.tabs.device=设备与音频`；GSV 的 `train.batch=批大小 (batch_size)`、`train.sovitsTitle=SoVITS 训练`、`train.gptTitle=GPT 训练`。产品文案使用普通字段名，不照抄括号内的实现名称。

## 构建与版本

```text
cargo test
cargo clippy -- -D warnings
cargo fmt -- --check
```

提交 Cargo.lock 以记录本库验证时的依赖。本任务采用独立的仓库内 `.cargo-home` 与 `target`，两者均被忽略；常规使用不要求更改用户的 Cargo 配置。

两端接入时固定同一 git rev，规则或协议更新后明确升级依赖，不能跟随浮动分支。本任务仅创建本地提交，没有远端。远端建立后使用实际地址和提交值，例如：

```toml
fabric-diagnostics = { git = "<repository-url>", rev = "<full-commit>" }
```

Cargo 支持用 rev 固定 Git 依赖；具体消费端地址由建立远端时确定。[Cargo 依赖文档](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)

新增规则时同步提供有来源的正反样本，更新配方、八份语言键以及动作支持文档。输出结构不兼容的变化必须提升 schema；保留现有 schema 时，消费者对未知诊断码仍应展示按功能的未知原因兜底。
