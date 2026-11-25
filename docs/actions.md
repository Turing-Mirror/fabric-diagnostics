# 动作协议 v1

动作由 `src/lib.rs::Action` 的封闭枚举生成，始终序列化为 `{ "id": "...", "params": {...} }`。标识不是 Tauri 命令名，也不包含要执行的脚本。此库只提出动作，应用负责能力检查、用户点击后的执行及可见反馈。

下面记录的是当前应用的基础能力，不能据此声称通用诊断动作已经接入。来源为两端 `app/src/lib/errorActions.ts`、`downloadModels.ts`、`helpNav.ts`、`engine.ts`、`App.tsx`、`components/ErrorNote.tsx`，以及 RVC 的 `TrainPanel.tsx`、`TrainingQueue.tsx` 和 `app/src-tauri/src/train_queue.rs`。

| 枚举与 id | params | GPT-SoVITS Fabric 当前能力 | RVC Fabric 当前能力 | 适配约定 |
| --- | --- | --- | --- | --- |
| `OpenDownloads` / `open_downloads` | `filter: all 或 train` | `openDownloadModels` 的 all 和跨窗跳主窗已存在。 | all、train 与跨窗入口已存在。 | G 当前错误动作只核实 all；不支持的筛选可回退 all。进入「社区 → 下载模型」，不自动下载、不宣称修复。 |
| `OpenHelp` / `open_help` | `section: string` | `tools_open_help`、`openHelpSection` 与 App 定位已存在。 | 同左。 | 库只生成空串或 train；空串打开说明首页，train 为现有训练段。客户端扩展其他段前须验证标识。 |
| `StartProvision` / `start_provision` | `{}` | `startProvision` 与 `provision_start` 已存在。 | 同左。 | 诊断入口仍需适配到现有「其他 → 运行环境」流程，复用版本选择及补全操作；不静默 force 重装，不重启训练。 |
| `EditTrainingCopy` / `edit_training_copy` | `job_id, stage, current, suggested` | 需要新增按失败任务及 SoVITS/GPT 阶段定位的适配。 | 已有 focusBatch，但仅聚焦当前表单；不是此动作的完整实现。 | 读取 job_id 对应参数，打开可编辑副本并聚焦相应字段。current 来自本次实际配置，suggested 为减半且至少 1。用户自行修改并提交新任务，不能把旧队列 retry 当作已更新参数。 |
| `OpenDeviceSettings` / `open_device_settings` | `{}` | 未核实到对应的设备分页入口，暂不展示。 | `App.tsx:openDeviceSettings` 已定位「设置 → 设备与音频」。 | R 主窗基础能力已有，工具窗与统一分发需接入；打开页面不自动改设备、采样率或独占设置。 |
| `OpenPerformanceOptions` / `open_performance_options` | `{}` | 新动作，未接入。 | 新动作，未接入。 | Windows 宿主可启动系统目录中的 SystemPropertiesPerformance.exe，打开的是「性能选项」。再由用户进入高级及虚拟内存设置，不自动修改容量或重启。 |
| `OpenCommunity` / `open_community` | `{}` | `App.tsx:openCommunity` 已定位「其他」页社群区。 | 同左。 | 此动作指求助入口，不是资源导航中的「社区」。主窗已有，诊断分发和跨窗跳转需适配；不自动发消息，不另抄群号。 |
| `OpenStorageCleanup` / `open_storage_cleanup` | `{}` | 新动作，未接入。 | 新动作，未接入。 | 打开 Windows 存储设置，由用户按步骤里的磁盘号检查空间。不是自动清理，不保证系统设置默认选中了目标盘。库仅在已知 Windows 盘符时提出该按钮。 |
| `CopyError` / `copy_error` | `{}` | ErrorNote 已能复制收到的 text。 | 同左。 | 需扩展为复制当前诊断及本次完整错误记录；截断时按 log_ref 读取本次日志。不能只复制本地化摘要，失败或缺记录时应反馈实际状态。 |
| `OpenLog` / `open_log` | `{}` | ErrorNote 已调用 reveal_user_dir(logs)。 | 同左。 | 库仅在有 log_ref 时提出。可沿用打开日志目录，或定位本次记录；该按钮不代替用户处理步骤。 |

所有无参数变体使用空结构体，确保 JSON 中保留 `params: {}`。不接受额外动作 id 或未知参数字段。参数值仍由宿主结合当前任务解释，例如任务已删除时不能假装已打开可编辑副本。

建议前端维护按产品和窗口能力限定的动作适配表。一个动作有现成的底层函数，不代表它在任意工具窗中可直接调用；打开失败应在原错误区域说明结果，不吞掉 Promise 拒绝。保留既有页面和组件布局。

Windows 性能入口依据 [Microsoft 控制面板入口文档](https://learn.microsoft.com/en-us/windows/win32/shell/executing-control-panel-items)。本任务没有启动设置窗口或验证新增动作的实际界面效果。
