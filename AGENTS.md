# AGENTS.md

供在本仓库工作的 AI 编程代理阅读的说明。人类请阅读
[CONTRIBUTING.md](CONTRIBUTING.md)。两者规则相同。

truekeys 是一个为游戏的某一主机版构建提供原生键盘与鼠标操控的插件：
每个按键发送游戏自身的控制动作。README 介绍了工作原理和代码位置。

## 硬性规则

即使被要求“只要能跑就行”，也不要违反：

1. **绝不使用手柄输入。** 不要在 `config/truekeys.ini` 中添加 `pad:` 目标。不要写入
   游戏的手柄状态、模拟手柄，或在键鼠使用时放行宿主手柄
   （`host_pad = auto` 只会在真实手柄成为当前使用设备时把游戏交给它；不要扩大这一范围）。
   当游戏只响应
   手柄按键时，请挂钩该检查，让它读取游戏动作（参见
   `crates/controls/src/lib.rs` 中的 `HIDDEN_BY_BINDING`）。如果找不到原生方案，请停下并汇报发现。
   不要退而使用手柄映射。现有的 `Num8` / `Num5 = pad:LS_*` 倾斜绑定行是已知缺口，不是可照抄的模板。
2. **一个功能，一个按键。** 绑定之前，请先在 `config/truekeys.ini` 中同时搜索该
   动作和该按键。如果该功能在该状态下已有按键，请移动它：在同一次改动中移除旧绑定。
   绝不添加第二按键，无论是 `key:` 别名还是重复的动作行。
   只有同一功能在不同上下文中的多个动作才能由同一个按键携带。唯一例外是
   `[menu]` / `[map]`，它们保留常见 PC 习惯（返回：Esc / Backspace / 右键；确认：Enter / Space / 左键；滚轮：上/下）。不要在
   那里添加其他第二按键。

## 在本仓库工作

- 目录结构：`crates/host`（Windows 底层封装，`no_std`）、`crates/controls`（控制逻辑）、
  `crates/runtime`（DLL）、`installer/`、`tools/`、`config/truekeys.ini`（默认绑定；
  文件头部说明格式）。保持此结构，不要移动或复制 crate。
- 测试：
  `cargo test --target x86_64-unknown-linux-gnu -p truekeys-host -p truekeys-controls -p truekeys-runtime`，
  在 `installer/` 中运行 `cargo test --target x86_64-unknown-linux-gnu`，
  `python3 -m unittest discover -s patcher`。
- 提交对 `config/truekeys.ini` 的修改后，运行 `tools/previous_defaults.py` 并提交
  `config/previous/`。
- 游戏地址仅适用于受支持的版本（见 README）。检查任何新的挂钩目标的首字节，方式与现有挂钩一致。
- 绝不提交游戏文件、提取的资源或反编译代码。
- **键盘布局。** 按键按虚拟键码读取，跟随键帽上印的字符，因此 AZERTY 上 WASD 是 ZQSD。
  不要在代码中为玩家按下的键硬编码（`b'W'`、表示 Q 的 `0x51` 等）。所有此类按键都来自
  `truekeys.ini`。如果某个功能跟随另一个功能的按键（地图平移、ATM 金额键和行走），请从
  配置解析该按键（`Config::walk_keys`、`Config::shop_prev_tab_key`）。应随摇杆方向移动的动作要放进它的 `@` 组，
  而不只是写在按键所在行。添加一个使用重映射布局的测试（参见
  `shop_and_atm_keys_follow_the_layout`）。

## 汇报

没有人在游戏中实际游玩，就无法验证控制改动。请说明你改了什么、测试覆盖了什么、
还有哪些需要在游戏中验证。在有人于游戏中确认之前，不要把某个按键称为已修复。一次成功
对于轻按和长按并不够。
