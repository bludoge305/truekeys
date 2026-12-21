# 参与 truekeys 贡献

truekeys 的目标是让键盘和鼠标**原生**操控游戏：每个按键发送游戏自身的控制动作，就像 PC 游戏读取键盘那样。由此有两条规则。违反其中任何一条的拉取请求都不会合并，无论它在游戏里效果多好。

使用 AI 工具编写改动没有问题。请把 [AGENTS.md](AGENTS.md) 提供给它（其中包含面向代理的相同规则），并在提交 PR 前对照下面两条规则检查它写的内容。对改动负责的是你，而不是工具。

## 规则 1：只用原生键盘和鼠标，绝不使用手柄输入

- 按键发送游戏自身的动作（`INPUT_` 名称，在 `truekeys.ini` 中写作去掉 `INPUT_` 的形式），或等同于某个 `[native]` 按键。它绝不按下手柄按钮、移动摇杆或扣动扳机。临时方案和“暂时先用”也不例外。
- 不要在 `config/truekeys.ini` 中添加新的 `pad:` 目标。
- 不要编写写入游戏手柄状态、模拟手柄（XInput 或其他方式）的代码，也不要在使用键鼠时放行宿主的手柄输入。真实手柄只有在作为当前使用设备时才掌控游戏（`host_pad = auto`，默认值；`crates/controls/src/device.rs`）：按键永远不会以手柄输入的形式到达游戏。
- 如果游戏某个地方只响应手柄按键（它直接检查手柄而不是动作），正确的做法是挂钩该检查，让它改为读取游戏动作。例如 `crates/controls/src/lib.rs` 中的 `HIDDEN_BY_BINDING`，它会把动作表未列出的十字键映射发送到某个动作的原生按键。[docs/research](docs/research/native-input-notes.md) 中有控制系统的研究笔记。
- 如果找不到原生方案，请开一个 issue 描述你的发现，不要提交手柄绕过方案。

默认配置仍有一个例外：摩托车和自行车的倾斜（`Num8` / `Num5 = pad:LS_UP` / `pad:LS_DOWN`），因为游戏只接受左摇杆倾斜。这是一个需要原生替代方案的已知缺口，不要将其作为先例。

## 规则 2：一个功能，一个按键

- 在每个状态（步行、瞄准、汽车、菜单……）中，一个游戏功能只能有**一个**按键。不要给已有按键的功能再添第二个键，无论是通过 `key:` 别名还是在另一行重复同一个动作。
- 要把功能移到另一个按键时，请在同一次改动中将它从旧按键移除。
- 一个按键可以在不同上下文中携带多个动作，只要它们属于同一功能，例如 `E = CONTEXT CONTEXT_Y LOOT TALK …`（由游戏选择当前生效的动作）。这仍然是一个按键上的一个功能。
- 一个按键在不同状态下执行不同功能是可以的。例如 `Q` 在步行时是掩护，在车里是电台菜单。
- `F13`–`F16` 是内部 `[native]` 槽位，由单个物理按键触达（例如 `Tab = key:F13`），不算额外按键。
- **例外：菜单和地图**（`[menu]`、`[map]`）。它们保留常见的 PC 习惯：Esc、Backspace 和右键返回；Enter、Space 和左键确认；滚轮上下移动。该例外仅限这些菜单基础操作，不适用于游戏状态，也不能作为在菜单中添加其他第二按键的理由。
- 如果你认为某个功能确实需要第二个按键，请先开 issue 讨论，不要把第二按键放进 PR。

这些规则适用于默认配置和代码。玩家可以在自己的 `truekeys.ini` 中随意绑定。

## 提交拉取请求之前

- **在游戏中测试**（使用[受支持的版本](README.md#supported-build)）。在 PR 中说明你测试了哪些宿主和状态。每个改动都要多试几次，尤其是轻按和长按：一次成功可能是运气。
- **游戏运行时不要编辑 `[native]` 行。** 原生绑定在启动时设置，游戏中更换可能导致崩溃。请在游戏关闭时修改。其他分区支持热重载。
- **运行测试**（命令见[构建](README.md#build)）：
  `cargo test --target x86_64-unknown-linux-gnu -p truekeys-host -p truekeys-controls -p truekeys-runtime`，
  在 `installer/` 中运行 `cargo test --target x86_64-unknown-linux-gnu`，以及
  `python3 -m unittest discover -s patcher`。
- **如果修改了默认 `config/truekeys.ini`：** 提交后运行 `tools/previous_defaults.py` 并提交 `config/previous/`，以便安装器的**更新**功能识别旧的默认配置。在 PR 中列出你修改的操作，方便同步更新[按键图](docs/index.html)和 README 图片。
- **不要把游戏内容放进仓库。** 包括 exe、游戏文件、提取的资源和反编译代码。你自己整理的地址、名称哈希和笔记是可以的。
- **保持现有目录结构**：`crates/host`、`crates/controls`、`crates/runtime`、`installer/`、`tools/`、`config/`。不要把项目移到子文件夹，也不要复制一份并行的 crate。
- **不要在代码中硬编码玩家按下的按键**：每个按键都来自 `truekeys.ini`，这样其他键盘布局（AZERTY 的 ZQSD）也能重新映射。做法见 AGENTS.md。
- 每个 PR 只包含一个改动。
- 你提交的内容按项目许可证 [GNU GPL v3.0](LICENSE) 授权。

## 查找正确的动作

- `data/actions.tsv`：游戏的动作表（索引、名称哈希、已知名称）。
- 游戏中的 **F11** 会写入 `truekeys-dump-<n>.txt`，按输入上下文列出游戏控制项。**F8** 录制 `truekeys-timeline-<n>.txt`，显示某个按键触发了哪些动作。
- 在不同上下文中共享同一绑定 id 的动作属于同一功能。请按绑定 id 命名隐藏映射，不要只凭某个上下文猜测。
- 游戏旁的 `truekeys-run<N>.log` 会列出读取到的绑定以及每次按键。
