# fabric-diagnostics 实现报告 v1

日期：2026-11-25。

## 交付结果

已在独立目录 `F:/Dev/Turing-Mirror/fabric-diagnostics` 实现 Cargo 库，版本为 0.1.0，输出 schema 为 1。交付范围是共享诊断库、测试、语言资源与接入文档。没有修改 GPT-SoVITS Fabric、RVC Fabric 或 TRM-UI，没有启动应用、注入故障或操作正式版进程。

公共 API 提供 `Evidence`、全部字段可选的 `Context`、16 个 `Feature`、`diagnose` 及固定 v1 输出。调用方传入 error_id、job_id、attempt、log_ref；输出保留原始 source_code、原始错误文本及 truncated，不把脚本名、退出码或路径拼入主文案。Feature 使用 lowercase 序列化，例如 realtimevoicechange。

实现 38 条故障诊断规则，分在 17 个类别模块。另有成功恢复、取消、部分失败的终态处理，以及 faiss 已恢复导入错误的证据排除。未匹配时按 16 个功能及训练 sovits、gpt、format、prepare 阶段生成未知原因兜底。

## 规则、置信度与证据标签

`confirmed` 确认的是证据直接支持的失败类别；不代表已经证明更深层原因或已完成产品故障复现。`likely` 保留可能性；`unknown` 的 cause 为 null，由界面显示「暂时无法判断原因」。

[规则样本](../tests/fixtures/rules.json)包含 76 个独立记录，每条启用规则各有一项正样本和一项负样本，每项都带 label、source 和预期结果。标签合计为 upstream_source 20 项、constructed 56 项、real_log 0 项。upstream_source 包括上游文档或源码，以及产品已有源码中的错误文本；它不是本次真实故障日志。负样本均为 constructed。详细来源地址、源码位置与构造依据保存在各记录的 source 字段。

| 诊断码 | 识别类别 | confidence | 正样本标签 | 负样本标签 |
| --- | --- | --- | --- | --- |
| `diag.paging_file` | Windows 可提交内存达到上限 | confirmed | constructed | constructed |
| `diag.disk_full` | 写入磁盘空间不足 | confirmed | constructed | constructed |
| `diag.file_locked` | 文件被占用 | confirmed | constructed | constructed |
| `diag.access_denied` | 文件或资源访问被拒绝 | confirmed | constructed | constructed |
| `diag.oom_gpu` | 显卡内存不足 | confirmed | upstream_source | constructed |
| `diag.gpu_allocation` | 显卡分配资源失败 | likely | upstream_source | constructed |
| `diag.oom_ram` | 主机内存分配失败 | confirmed | upstream_source | constructed |
| `diag.dll_load` | 运行组件加载失败 | likely | constructed | constructed |
| `diag.numpy_abi` | 依赖组件版本不兼容 | confirmed | upstream_source | constructed |
| `diag.gpu_unsupported` | 计算引擎与显卡架构不兼容 | confirmed | upstream_source | constructed |
| `diag.cuda_driver_missing` | 未检测到所需显卡驱动 | confirmed | upstream_source | constructed |
| `diag.cuda_driver_old` | 显卡驱动版本不足 | confirmed | upstream_source | constructed |
| `diag.torch_cpu_only` | 当前计算组件没有显卡支持 | confirmed | upstream_source | constructed |
| `diag.model_invalid` | 模型读取失败，可能损坏或格式不匹配 | likely | upstream_source | constructed |
| `diag.model_archive` | 将训练存档用于推理 | confirmed | upstream_source | constructed |
| `diag.resource_missing` | 所需模型资源缺失 | confirmed | upstream_source | constructed |
| `diag.dataset_invalid` | 有效训练样本数量无效 | confirmed | upstream_source | constructed |
| `diag.audio_unreadable` | 音频格式或内容无法解码 | confirmed | upstream_source | constructed |
| `diag.ffmpeg_missing` | 实际调用的音频处理程序缺失 | confirmed | constructed | constructed |
| `diag.sample_rate` | 设备不支持所选采样率 | confirmed | upstream_source | constructed |
| `diag.audio_channels` | 设备不支持所选声道数 | confirmed | upstream_source | constructed |
| `diag.device_missing` | 所选设备不存在 | confirmed | upstream_source | constructed |
| `diag.device_unavailable` | 设备无法打开 | likely | upstream_source | constructed |
| `diag.audio_host` | 音频系统失败，根因未知 | unknown | upstream_source | constructed |
| `diag.native_crash` | 原生进程异常退出，根因未知 | unknown | constructed | constructed |
| `diag.port_in_use` | 绑定的连接地址已被占用 | confirmed | constructed | constructed |
| `diag.cpu_half` | 实际 CPU 与半精度设置不兼容 | confirmed | upstream_source | constructed |
| `diag.download_hash` | 文件校验失败 | confirmed | constructed | constructed |
| `diag.network_dns` | 域名解析失败 | confirmed | constructed | constructed |
| `diag.network_tls` | 安全连接建立失败 | likely | upstream_source | constructed |
| `diag.network_timeout` | 网络请求超时 | confirmed | constructed | constructed |
| `diag.network_reset` | 网络连接中断 | confirmed | constructed | constructed |
| `diag.network_unreachable` | 无法连接目标 | likely | constructed | constructed |
| `diag.http_not_found` | HTTP 404 或 410，资源不存在 | confirmed | constructed | constructed |
| `diag.http_auth` | HTTP 401 或 403，访问被拒绝 | confirmed | constructed | constructed |
| `diag.http_rate_limit` | HTTP 429，访问限流 | confirmed | constructed | constructed |
| `diag.http_client` | 其他 HTTP 4xx 请求失败 | confirmed | constructed | constructed |
| `diag.http_server` | HTTP 5xx 服务端失败 | confirmed | constructed | constructed |

匹配按结构化系统码和 HTTP 状态、解析出的异常类型、有词语和数字边界的短语分层处理。1455 优先于 DLL 包装；已知实际 CPU、Vulkan 或 DML 不接受 CUDA 显存不足推断。音频解码、设备打开、模型读取、端口绑定等规则受功能与操作或阶段约束。

网络规则保留两端 download.rs 的主要分类，并拆分资源不存在、访问拒绝、限流、其他客户端错误与服务器错误。数字按完整值解析，避免把 50 当成 5、4040 当成 404；HTTP 200 后仍可识别文件校验失败。校验签名需要明确失败和 VerifyResource 操作，单独出现 signature 不触发规则。

## 终态、上下文与兜底

| 情况 | 输出与处理 |
| --- | --- |
| 成功恢复 | Context.outcome = Succeeded 时输出 diag.recovered，is_failure() 为 false，无错误步骤及动作。不会仅凭退出码 0 或出现 success 推断整个操作成功。 |
| faiss 可选优化加载失败后恢复 | 识别 loader 的 AVX2 失败及随后普通实现加载成功，仅从匹配证据中排除已恢复的失败行；后续独立失败仍会诊断，原文仍保留。 |
| 取消 | 输出 diag.cancelled，is_failure() 为 false，供界面隐藏错误卡。 |
| 部分失败 | 输出 diag.partial_failure；total、succeeded、failed、skipped 原样保留在 title.params，提示查看失败项。存在失败计数时不被笼统成功状态覆盖。每个失败条目由宿主另行诊断。 |
| 未知原因 | cause = null、confidence = unknown；标题按功能及训练阶段选择，仅在可重入时提供重试步骤，随后提供复制错误与现有求助入口。 |
| 跨阶段日志 | Context.text_stage 与 Evidence.stage 不一致时不使用文字匹配；支持显式的 [stage=...] 行标记。库不读取 log_ref，也不自动扫描历史日志。 |
| 调小训练批次 | 只读取 train、sovits 或 gpt 当前阶段的实际 batch；已知且大于 1 时建议 max(1, current / 2)。只有 job_id 已知才提供编辑副本动作；旧 source_params 或其他阶段的 batch 不替代实际值。 |

## 动作枚举

封闭的 Action 枚举共 10 项；所有输出均为 {id, params}，无参动作也保留空对象。

| 枚举 | id | 参数 |
| --- | --- | --- |
| OpenDownloads | open_downloads | filter: all 或 train |
| OpenHelp | open_help | section |
| StartProvision | start_provision | 空对象 |
| EditTrainingCopy | edit_training_copy | job_id、stage、current、suggested |
| OpenDeviceSettings | open_device_settings | 空对象 |
| OpenPerformanceOptions | open_performance_options | 空对象 |
| OpenCommunity | open_community | 空对象 |
| OpenStorageCleanup | open_storage_cleanup | 空对象 |
| CopyError | copy_error | 空对象 |
| OpenLog | open_log | 空对象 |

[动作支持表](actions.md)逐项记录两端当前已有能力、未接入能力和适配条件。宿主只渲染已支持的动作。库本身不执行动作，也不修改训练参数、下载重试或计算降级策略。

重点区别是：RVC 已有的聚焦 batch 不是完整的失败任务编辑副本；旧队列 retry 继续使用旧参数。性能选项、存储设置需要新增宿主适配；GSV 的设备设置入口未确认，因此不能展示该动作。两端复制按钮已有基础能力，但完整记录复制及跨窗诊断分发仍需接入。

## 语言资源

共 8 个 JSON 文件，每个 104 个平面 diag.* 键。zh-CN 为正式中文；zh-TW、en-US、ja-JP、ko-KR、es-ES、fr-FR、ru-RU 均为相同英文占位文本，等待前端负责人翻译。测试确认全部键集合相同、无空字符串、模板参数一致，且每个规则、兜底及动作引用的键都存在。

入口名称依据两端当前 zh-CN.json 核对，使用「社区 → 下载模型」「说明」「其他 → 运行环境」「补全运行环境」。RVC 的训练字段使用「批次」，GSV 使用「批大小」。求助步骤引用现有「其他」页的社群入口，不新增群号。

## 未启用的候选与原因

| 候选 | 未启用原因 |
| --- | --- |
| fairseq 专用缺包或版本规则 | 没有足够的真实失败证据；堆栈出现 fairseq 不能证明是缺包、版本冲突或特定依赖错误。明确的 DLL 或 NumPy 问题仍按通用类别处理。 |
| 通用非 ASCII 路径规则 | 当前代码已有兼容处理；中文路径和历史注释不能证明本次失败由编码引起。 |
| 根据 GTX 16xx 或其他显卡型号推断半精度故障 | 显卡型号不能作为错误签名。只启用了实际 CPU、实际 FP16 和明确 CPU/half/JIT 异常共同支持的规则。 |
| 仅凭旧 train.oom、裸 OOM 或通用 OutOfMemoryError 推断显卡内存不足 | 旧业务码可能源于宽匹配；通用异常不能区分主机与显卡内存。需要当前 CUDA 证据，或精确主机 MemoryError。 |
| 任意 unexpected EOF 就判断模型损坏 | 下载、文件读取等也会出现 EOF；模型规则需要实际模型读取上下文及相应证据。 |
| 根据 ASIO/WASAPI 名称、宿主错误或退出状态认定设备被占用 | 这些证据无法定位根因；原生崩溃和未知音频宿主错误保留未知原因。 |
| 裸 signature、error sending request、宽泛网络词语 | 不能分别证明文件校验失败或目标不可达；改用明确失败短语、操作上下文、系统码与 HTTP 状态。 |
| 自动重装、删除模型、杀进程或修改系统设置 | 不属于诊断库；只提供已说明条件的手动步骤和动作标识，不执行恢复策略。 |

## 验证结果

在该目录内运行，Cargo 缓存、编译输出及临时文件均位于已忽略的 .cargo-home 和 target 下。

| 检查 | 结果 |
| --- | --- |
| cargo fmt -- --check | 通过。 |
| cargo test --offline | 14 项集成测试与 1 项 README 文档示例测试通过；0 项失败。 |
| cargo clippy --offline -- -D warnings | 通过，无警告。 |

集成测试覆盖 76 个规则样本、v1 精确 JSON 形状、所有 Feature 序列化、封闭动作及参数、当前阶段 batch、跨阶段与旧日志、1455 包裹 DLL、无 JSON 的启动失败、结构化证据优先、显式成功与取消、部分失败计数、faiss 恢复后再失败、HTTP 200 后校验失败、数字边界、未启用猜测和八份语言资源完整性。

本次结果证明库在这些离线样本和回归场景中的行为，不代表两端界面或真实故障的端到端验收。应用仍需按 [README](../README.md)采集当前尝试的证据、固定同一 git rev、合并语言资源并接入动作。

仓库按任务卡仅保留本地提交，不配置远端。提交包含要求的 Co-Authored-By trailer。