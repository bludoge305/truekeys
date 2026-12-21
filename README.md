简体中文 | [English](README.en.md)

<p align="center">
  <img src="docs/img/truekeys-banner.svg" alt="truekeys" width="560">
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/img/banner-dark.gif">
    <img alt="键盘与鼠标布局随玩家状态变化：步行、瞄准、武器轮盘、汽车、电台菜单、飞机、跳伞、菜单" src="docs/img/banner-light.gif" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://fivenine.github.io/truekeys/"><img src="docs/img/open-map.svg" alt="打开交互式按键图" height="56"></a>
</p>

为 PC 宿主可运行的某一主机版游戏提供原生键盘与鼠标操控。

## 安装

1. 从 [Releases](https://github.com/FiveNine/truekeys/releases) 下载：
   - **Windows：** `truekeys-<version>-windows.zip`。**请完整解压**到一个文件夹（右键 →
     *全部解压…*）：`truekeys.exe` 需要同目录下的 `truekeys.dll`，直接从 zip 内运行不会带上它。
   - **Linux：** `truekeys`（单文件；先赋予可执行权限：右键 → 属性 →
     *允许执行*，或运行 `chmod +x truekeys`）。
2. 运行 `truekeys`。在**安装**标签页点击**浏览…**并选择游戏文件夹（包含游戏 `.exe` 的文件夹）。它会检查游戏是否为[受支持的版本](#supported-build)。
3. 点击**安装**。
4. 像往常一样通过你的宿主启动游戏。truekeys 在整个游戏会话中生效；若不想使用，请卸载它（或不带它启动游戏）。

更新时，运行新版 `truekeys` 并点击**更新**：你的 `truekeys.ini` 会获得新的默认绑定，同时保留你修改、添加或删除的每一行（旧文件会保留为 `truekeys.ini.before-<n>`）。**卸载**会还原游戏文件，并移除 truekeys 创建的所有文件：图标库、`truekeys.ini` 及其备份，以及日志。若要保留自己的绑定，请先复制一份 `truekeys.ini`。

它在游戏文件夹中会做这些事：

- `amd_fidelityfx_loader_xbox.dll`：游戏自带的 FidelityFX 加载器会保留为 `amd_fidelityfx_loader_xbox_original.dll`，由 truekeys 顶替其位置。宿主会加载游戏 exe 旁的 DLL，因此 truekeys 会随游戏启动；所有对加载器的调用都会转交给原文件，游戏的超分功能照常工作。
- `input_icons_truekeys.gfx`：用于按键提示的键帽图标。
- `truekeys.ini`：你的绑定（新建，或按上述方式升级）。

无窗口模式：`truekeys --install <游戏文件夹>`（另支持 `--uninstall`、`--status`）。

### 修改按键

同一应用的**按键绑定**标签页可编辑 `truekeys.ini`。在左侧选择玩家状态（步行、各类载具、菜单）；键盘和鼠标上的每个按键都会显示它在该状态下的功能。点击某个按键可在下方查看其全部功能，点击**更改按键**后按下新键，或将一个按键拖到另一个按键上交换。**保存**会写入文件（写入前先备份旧文件）。游戏运行时，保存的改动会在一秒内生效；`[native]` 中的按键改动会等到游戏关闭后再写入，因为游戏中修改可能导致崩溃。

**预设**是用于切换的绑定方案集合：可通过“按键绑定”标签页的预设菜单切换，也可使用全局热键（如 `Alt+F2`），游玩时同样有效。切换预设会把该预设写入游戏的 `truekeys.ini`；保存时也会同时更新当前使用的预设。**设置**标签页用于管理预设，并提供备份、鼠标与时间选项，以及运行日志开关。应用自己的文件（设置、预设、备份）只保存在程序旁的 `truekeys-data` 文件夹中：移动或复制时请将两者一起带走。Linux 上全局热键需要 X11 或 XWayland（Wine 下的游戏使用 XWayland）。

### PengVIn

[PengVIn](https://github.com/lobomfz/PengVIn) 可在 Linux 上不依赖 Wine 运行游戏。勾选**我使用 PengVIn** 后，Linux 安装器会为它配置 truekeys（无窗口模式：`--install <游戏文件夹> --pengvin`）。默认不启用，更新时会保留你的选择；取消勾选（`--no-pengvin`）即可移除。它会添加两项内容，**卸载**会同时撤销这两项：

- 游戏文件夹中的 `vcruntime140_1.dll`：truekeys 的第二份副本，游戏原文件保留为 `vcruntime140_1_original.dll`。PengVIn 在开启 FSR 4 时会自行提供 FidelityFX 加载器，从不加载该文件；但这个文件它总会加载。在其他宿主上，它只转发调用。
- 在 `~/.config/PengVIn/config.toml` 中设置 `[input]` 下的 `keyboard_mouse = false` 和 `[dev.rico]` 下的 `key_prompts = false`。PengVIn 自带的键鼠模式会修改游戏代码中的相同位置，因此两者只能开启一个。若它处于开启状态，truekeys 会保持关闭并在 `truekeys.log` 中说明（此时即使关闭日志也会写入该文件）。若使用其他设置文件（`--config`）或会开启该模式的配置档，请自行在这两处设置。

PengVIn 不发送窗口消息，因此 truekeys 从显示服务器（Wayland 或 X11）读取鼠标。PengVIn 会隐藏指针并将其锁定到窗口，因此菜单和地图中不显示箭头：移动时，truekeys 自己指针下的项目会高亮。PengVIn 用于释放鼠标的按键（F2 和 1 左边的键）仍然有效。

### VODKA

[VODKA](https://github.com/skuza-oss/vodka) 自带键鼠模式（把按键模拟成手柄、鼠标视角、自己的按键提示）。它会修改与 truekeys 相同的游戏位置，因此两者会冲突。在安装器中勾选**我使用 VODKA**（无窗口模式：`--install <游戏文件夹> --vodka`）可关闭 VODKA 的模式。默认不启用，更新时会保留你的选择；取消勾选（`--no-vodka`）即可移除。它会做两件事，**卸载**会同时撤销：

- 将游戏文件夹 `bindings.ini`（VODKA 保存绑定的位置）中的 `Enabled = 0` 置零。只会改动这一行，并用注释保留原来的行。
- 在 `truekeys.ini` 中设置 `vodka = on`。这样 truekeys 会在每次游戏启动时检查 VODKA 实际使用的绑定文件（VODKA 启动器会把路径传给游戏）。如果你在 VODKA 启动器中选了其他绑定文件，或在它的菜单里重新开启了该模式，truekeys 会在那里将其关闭，并在游戏中显示一条提示，请你重启一次。

你的按键仍保存在 `truekeys.ini` 中。不要把 VODKA 的绑定文件设置指向 `truekeys.ini`：两个文件看起来相似但含义不同，VODKA 会报错停止，例如 `bindings.ini line 95: invalid key: Unsupported key binding: PING`。

未启用该选项时，`truekeys-run<N>.log` 会记录 VODKA 模式是否开启。

### 杀毒软件警告

安装器尚未进行代码签名，而一个顶替游戏 DLL、修改游戏代码并读取键盘的插件在自动扫描器看来很像恶意软件，因此部分引擎可能会误报（常见名称如 `W32.Malware.…` 或 `Wacatac…!ml`）。在 Windows 上，插件以独立文件发布（`truekeys.dll`，即安装器放入游戏文件夹的文件），而不是隐藏在安装器内部，因此可以分别检查。每个版本都会列出所有文件的 SHA-256，方便你在 [VirusTotal](https://www.virustotal.com) 上核验。所有内容均由本仓库源码构建（见[构建](#build)），你也可以自行编译。

部分扫描机器人还会运行公开的 YARA 规则。会命中 truekeys 的规则及原因：`ProgramLanguage_Rust` 和 `TTP_lang_rust`（它用 Rust 编写）、`DontDoThatNoReally`（信用卡号模式会匹配所有 Rust 程序打印数字时使用的数字表）、`WaterBug_ComRat`（统计某种常见 x64 指令模式，安装器的 GUI 库会命中）。

## 这是什么

每个按键都会发送游戏**自身的控制动作**（针对玩家当前状态：步行、各类载具、菜单），而不是伪装成手柄。鼠标在游戏自身的镜头更新中转动视角，并可操作菜单、地图、武器轮盘和撬锁小游戏；按键提示显示键帽而不是手柄按键。

本项目不包含任何游戏内容，也不会修改游戏 exe：安装器只是把 truekeys 放到**你自己的游戏副本**旁（`game.exe`，见下方受支持的版本），宿主仍像往常一样运行游戏。

<a id="supported-build"></a>
## 受支持的版本

| 文件 | SHA-256 |
|---|---|
| `game.exe` | `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993` |

运行时使用此版本的固定代码地址。安装器会拒绝其他版本。

## 你需要什么

- 你自己的一份受支持版本的 `game.exe`。
- 一个能在 PC 上运行它的宿主，需加载游戏 exe 旁的 DLL（larp、larp-amd 和 whiplash 均可）并向游戏窗口传递原始鼠标输入（`WM_INPUT`）；或者使用 [PengVIn](#pengvin)。

宿主无需任何改动。truekeys 会忽略宿主根据键鼠生成的手柄输入，因此按键只按 `truekeys.ini` 的设置生效。真实手柄仍可使用：一旦使用它，就由它控制游戏，直到你再次碰键盘或鼠标（`truekeys.ini` 中的 `host_pad = auto`，见[使用方法](#using-it)）。

<a id="build"></a>
## 构建

依赖：[rustup](https://rustup.rs)（`rust-toolchain.toml` 中的工具链和 Windows 目标会自动安装）、带 Pillow 的 Python 3；从 Linux 构建 Windows 安装器还需要 [cargo-xwin](https://github.com/rust-cross/cargo-xwin)。

```sh
cargo build --release -p truekeys-runtime --features standin --target-dir target/standin   # 安装器放入的 DLL
cargo build --release -p truekeys-runtime --features pengvin --target-dir target/pengvin   # 供 PengVIn 使用（Linux 安装器）
python3 tools/build_icon_library.py                                                        # out/input_icons_truekeys.gfx
cd installer
cargo build --release --target x86_64-unknown-linux-gnu                                    # Linux 安装器
cargo xwin build --release --target x86_64-pc-windows-msvc                                 # Windows 安装器
cd ..
python3 tools/package_release.py                                                           # out/release：Windows zip、Linux 安装器、SHA-256
```

安装器会打包图标库和 ini，Linux 安装器还会内嵌 DLL（Windows 安装器从旁边的 `truekeys.dll` 读取并校验 SHA-256），因此请先构建这些内容。测试：
`cargo test --target x86_64-unknown-linux-gnu -p truekeys-host -p truekeys-controls -p truekeys-runtime`，
在 `installer/` 中运行 `cargo test --target x86_64-unknown-linux-gnu`，以及 `python3 -m unittest discover -s patcher`（请换成你的宿主平台三元组）。提交对 `config/truekeys.ini` 的修改后，运行 `tools/previous_defaults.py`，让更新功能识别旧的默认配置。

<details>
<summary><b>旧方式：给 exe 打补丁的副本</b></summary>

&nbsp;

`patcher/truekeys_patch.py /path/to/game.exe`（先运行 `cargo build --release`）会把运行时链接进原文件旁的副本 `game_truekeys.exe`，并附带图标库和 `truekeys.ini`。该副本的哈希与原版不同，因此按哈希识别版本的宿主需要知道它是打过补丁的副本（larp-amd 见 `patches/`）。安装器无需这些操作，卸载时也会清理这些副本。

</details>

<a id="using-it"></a>
## 使用方法

- **绑定：** 游戏旁的 `truekeys.ini`。游戏运行时，保存的改动能在一秒内生效，但 `[native]` 行除外：这些请在游戏关闭时修改。文件头部自带格式说明：除了普通动作，一个按键还可以携带 `tap:` / `tap(from-to):`（定时轻按）、`toggle:`（再次按下前保持开启）、`key:`（等同于另一个按键）、`layer:`（按住或切换期间优先使用某个分区）、`level:`（步进扳机压力）和 `weapon:`（武器槽位）。
- **日志**位于游戏旁，仅在 `[options]` 中设置 `log = on` 时生成（默认关闭；应用的“设置”标签页有开关）：`truekeys.log`（启动信息、图标库、提示键帽，每次运行覆盖）、`truekeys-run<N>.log`（绑定的读取、状态、按键，保留最新 10 个）以及 `truekeys-bindings-dump.tsv`（游戏自身的绑定表）。关闭日志时，仅在 truekeys 完全无法启动时生成 `truekeys.log` 并说明原因。`truekeys-status.txt` 始终存在：一个说明 truekeys 读取 `truekeys.ini` 是否有问题的小文件，每次都会覆盖（应用在保存后检查它）。
- **手柄**（`host_pad = auto`，默认）：按下手柄按键，或将扳机、摇杆推得足够远，就由手柄控制游戏：其按键按无 truekeys 时的方式生效，镜头行为与原版一致，新提示显示手柄按键（如果 Windows 显示连接的是 PlayStation 手柄，则显示其按键；如果同时插着 Xbox 手柄，或手柄被重映射工具隐藏，显示的图片可能是另一种）。任意按键、鼠标键、滚轮刻度或移动鼠标，都会把游戏交还给键鼠。触发切换的那次按下可能还不算数，且同一时间只认一种设备：键盘按键和手柄按键不能同时配合使用。此过程不会永久解除任何挂钩：原生按键的绑定列表会临时取回手柄来源，之后再恢复。`host_pad = ignore` 永不放行手柄；`keep` 始终放行宿主手柄（适用于带原生键盘模式的宿主），但原生按键的动作不会放到手柄按键上。
- **鼠标**（`[mouse]`）：`camera = native`（默认）将鼠标直接写入镜头自身的视角输入，1:1、无摇杆、无延迟；`direct`、`look` 和 `off` 是其他模式。`sensitivity` 为总灵敏度，`aim_sensitivity`（按住右键）和 `vehicle_sensitivity` 在其上叠加，另有 `vertical_sensitivity` 和 `invert_y`；瞄准镜会按视野范围降低速度（`zoom_scale`）。载具中镜头会停在鼠标留下的位置（`vehicle_auto_center = off`）；`on` 为游戏原版的自动摆回车后，`auto` 为鼠标停止移动 1.5 秒后摆回。按住武器轮盘（Tab）时，鼠标指向槽位（`wheel_sensitivity`）。
- **武器槽位：** 1-6 选择武器类别（1 空手，2 近战，3 副武器，4 望远镜/手电筒/鱼竿，5 长枪，6 其他枪械/投掷物）；再次按下同一槽位会切换到该类别的下一件物品。滚轮会轮换武器并跳过小工具；开镜或使用望远镜时则改为缩放。
- **扳机压力：** 部分操作会读取手柄扳机的按压力度（健身房举重、保险箱钻孔、轰油门）。**轻按 Alt** 打开压力表，上下移动鼠标设置 0-100%，再按一次 Alt 关闭；也可以按住 Alt，仅在按住期间调节。档位会停留在你离开时的位置。健身房举重：同时按住两个鼠标键举起，轻按 Alt，缓慢下移鼠标放下重量，再上移进行下一次，期间不要松开鼠标键。保险箱钻孔需要左右扳机不同压力，压力表会自动打开并分成两半：按住两个鼠标键，上下移动鼠标控制左表，左右移动控制右表，具体见仪表内的图示。（在其他地方，压力表打开时按住两个鼠标键并左右移动也会分成两半。）相关选项为 `pressure_key`、`pressure_counts` 和 `pressure_actions`；`pressure_note = off` 可隐藏进入世界时的提示。
- **载具：** W 按扳机压力档位加速，默认 100%：如果汽车起步缓慢或不动，请调高压力表。遇到轰油门提示时，先把档位设到引擎应保持的力度，再按住 W。Q 打开和关闭载具/电台菜单，可用鼠标操作。摩托车和自行车的倾斜仍使用手柄左摇杆（`Num8` / `Num5`）：游戏只接受摇杆倾斜，这是已知缺口。
- **小游戏：** 撬锁小游戏打开时（撬锁片、短接点火），鼠标对应右摇杆，W A S D 对应左摇杆；其他按键可用 `[minigame]` 分区优先覆盖。开锁枪只有一个摇杆，由鼠标控制：移动鼠标寻找锁需要的方向，左键扣动扳机。引导保险箱的摄像头线缆：W / S 推拉，鼠标左右弯曲（`wheel_sensitivity`）。
- **用鼠标操作菜单：** 鼠标下的项目获得焦点，点击即可选择（仅在项目上生效），滚轮上下移动。在地图上，单击设置路径点，拖动移动地图，中键添加标记，侧键切换标签页。游戏在前台时，光标保持在游戏窗口内；Alt+Tab 可释放（`confine_cursor`）。
- **用鼠标操作设置：** 点击某行的 `<` 或 `>` 改变数值（按住可连续变化），在 1-10 的条上拖动设置，拖动列表右侧的滚动条滚动。它们发送原生的左/右方向键，因此凡方向键可用的地方都有效。
- **F11 / F8**（用于排查问题）：F11 写入 `truekeys-dump-<n>.txt`（按输入上下文分类的游戏控制项、镜头、物品栏）、菜单焦点树（`truekeys-menu-tree-<n>.txt`）以及 `INPUT_` 名称扫描（`truekeys-names-<n>.txt`）；F8 开始/停止输入录制 `truekeys-timeline-<n>.txt`。说明见 [docs/research](docs/research/native-input-notes.md)。
- **钓鱼：** 向下滚动收线，向上放线。每次滚动在诱鱼时将收线输入转动 30°，成功上钩后转动 90°。按住左 Alt 可临时选择更快的速度。两种收线提示都显示滚轮图标。鱼上钩后，用 A / D 控制鱼（“Control”提示）。

### 默认操作

所有布局也在[交互式按键图](https://fivenine.github.io/truekeys/)上。点击状态即可查看布局：

<details>
<summary><b>步行</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/foot-dark.png">
  <img alt="步行：键盘与鼠标绑定" src="docs/img/foot-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>瞄准（按住右键）</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/aim-dark.png">
  <img alt="瞄准（按住右键）：键盘与鼠标绑定" src="docs/img/aim-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>武器轮盘（按住 Tab）</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/wheel-dark.png">
  <img alt="武器轮盘（按住 Tab）：键盘与鼠标绑定" src="docs/img/wheel-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>汽车与摩托车</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/car-dark.png">
  <img alt="汽车与摩托车：键盘与鼠标绑定" src="docs/img/car-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>电台菜单</b>（车中按 Q）</summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/radio-dark.png">
  <img alt="电台菜单（车中按 Q）：键盘与鼠标绑定" src="docs/img/radio-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>自行车</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bicycle-dark.png">
  <img alt="自行车：键盘与鼠标绑定" src="docs/img/bicycle-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>船只</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/boat-dark.png">
  <img alt="船只：键盘与鼠标绑定" src="docs/img/boat-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>直升机与飞机</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/air-dark.png">
  <img alt="直升机与飞机：键盘与鼠标绑定" src="docs/img/air-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>跳伞</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/parachute-dark.png">
  <img alt="跳伞：键盘与鼠标绑定" src="docs/img/parachute-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>撬锁小游戏</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/lockpick-dark.png">
  <img alt="撬锁小游戏：键盘与鼠标绑定" src="docs/img/lockpick-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>菜单与地图</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/menu-dark.png">
  <img alt="菜单与地图：键盘与鼠标绑定" src="docs/img/menu-light.png" width="100%">
</picture>
</p>
</details>

## 故障排查

点击问题展开。求助前请先开启日志（“设置”标签页，或 `truekeys.ini` 中 `log = on`），复现问题后附上 `truekeys.log`、最新的 `truekeys-run<N>.log` 以及宿主从本次运行开始的日志。

<details>
<summary><b>已安装，但游戏里没有任何变化（游戏旁没有 <code>truekeys-status.txt</code>）</b></summary>

&nbsp;

**原因。** truekeys 未就位，或游戏是从另一个文件夹启动的。

**解决方法。** 对宿主启动游戏所用的文件夹运行安装器，确认显示*已安装且为最新版本*。验证或更新游戏文件会还原游戏自带的 `amd_fidelityfx_loader_xbox.dll`；之后请重新安装。

</details>

<details>
<summary><b>我此前使用过旧的补丁版 exe（<code>game_truekeys.exe</code>）</b></summary>

&nbsp;

请重新启动游戏自身的 exe，并移除旧方式所需的内容：`LARP_RETAIL_EXE`、`LARP_CONTROLS=native` 和 larp-amd 补丁都已不需要（`LARP_CONTROLS` 可保留为除 `pad` 外的任意值）。安装器的**卸载**会移除旧副本；若检测到它，truekeys 会在此副本内保持关闭，避免两者同时运行。

</details>

<details>
<summary><b>按键同时触发两件事（按键也按下了一个手柄按钮）</b></summary>

&nbsp;

**原因。** `truekeys.ini` 中设置了 `host_pad = keep`，宿主自带的键盘到手柄映射也会生效。

**解决方法。** 设置为 `host_pad = auto`（默认）：使用键鼠时丢弃宿主的手柄输入，同时拿起手柄仍可正常使用。`host_pad = ignore` 会始终丢弃手柄输入。

</details>

<details>
<summary><b>手柄无效，或只有摇杆可用</b></summary>

&nbsp;

**原因。** `truekeys.ini` 中设置了 `host_pad = ignore` 或 `keep`（来自 `auto` 出现之前的 ini）：`ignore` 会丢弃手柄，`keep` 则让原生按键保留手柄按键的动作。也可能是输入更新钩子未安装（此时 `truekeys-run<N>.log` 会有 `DEVICE host_pad = auto needs ...` 行）。

**解决方法。** 设置为 `host_pad = auto`。手柄接管时日志会显示 `DEVICE controller in use`，切回键鼠时显示 `DEVICE keyboard and mouse in use`。

</details>

<details>
<summary><b>鼠标不能转动镜头</b></summary>

&nbsp;

**原因。** truekeys 从游戏窗口读取原始鼠标输入（`WM_INPUT`），但宿主没有传递它。此时 `truekeys-run<N>.log` 会显示 *no WM_INPUT has reached the mod's window hook*。

**解决方法。** 使用宿主的键鼠模式（larp-amd：默认，或 `LARP_CONTROLS=mnk`；不要用 `pad`），并点击一次游戏窗口使其捕获鼠标。

</details>

<details>
<summary><b>PengVIn：游戏没有变化，或鼠标无反应</b></summary>

&nbsp;

**原因。** truekeys 未针对 PengVIn 配置，或 PengVIn 自带的键盘模式仍开启，或 truekeys 找不到用于读取鼠标的显示连接。

**解决方法。** 勾选**我使用 PengVIn** 后运行安装器。若 `truekeys.log` 显示 *PengVIn 自带的键鼠模式已开启*，请按 [PengVIn](#pengvin) 设置两项配置。`truekeys-run<N>.log` 中的 `MOUSE listening: …` 会说明鼠标来源，*not listening* 则说明原因。

</details>

<details>
<summary><b>汽车镜头自动摆回车后，或鼠标转向过快/过慢</b></summary>

&nbsp;

**原因。** `truekeys.ini` 的 `[mouse]`：`vehicle_auto_center = on`（游戏原版的自动摆回）或灵敏度设置。

**解决方法。** `vehicle_auto_center = off` 让镜头停在鼠标留下的位置（`auto`：鼠标静止 1.5 秒后摆回）。`sensitivity` 设置总速度；`aim_sensitivity`、`vehicle_sensitivity` 和 `vertical_sensitivity` 为倍率。保存的改动立即生效。

</details>

<details>
<summary><b>提示显示手柄按键，或出现两种键帽</b></summary>

&nbsp;

**原因。** 宿主自行替换了提示，或 truekeys 没找到图标库。

**解决方法。** 关闭宿主自带的提示替换（larp-amd：`LARP_PROMPTS=xbox`），并确认 `input_icons_truekeys.gfx` 位于游戏 exe 旁。找到时 `truekeys.log` 会显示 *library: … loaded*。

</details>

<details>
<summary><b>安装器提示“此文件夹中没有受支持的游戏可执行文件”</b></summary>

&nbsp;

**原因。** 文件夹中没有 exe，或你的 `game.exe` 是其他版本。

**解决方法。** 选择包含游戏 `.exe` 的文件夹。只有 SHA-256 符合[受支持的版本](#supported-build)的构建可用。

</details>

<details>
<summary><b>更新后的新操作无效（例如电台菜单的 Q）</b></summary>

&nbsp;

**原因。** 你的 `truekeys.ini` 来自更新之前，且更新没有升级它（旧版补丁工具会保留已有文件不动）。

**解决方法。** 运行安装器并点击**更新**（或**重新安装**）：它会升级你的文件并保留你的改动，同时说明保留了哪些。没有安装器时：

```sh
python3 patcher/ini_upgrade.py /path/to/game/truekeys.ini
```

它会打印保留了哪些改动；`--dry-run` 仅预览。旧文件会保留在旁边，名称为 `truekeys.ini.before-<n>`。

</details>

## 工作原理

- **应用**（`installer/`，egui；`truekeys.exe` / `truekeys`）。安装标签页：按 SHA-256 查找游戏 exe，将游戏原版 FidelityFX 加载器改名保留，并用运行时顶替其位置（使用 `--features standin` 构建：入口启动 truekeys、五个导出函数跳转到原文件的 DLL），写入图标库，写入或升级 `truekeys.ini`。Windows 上它从旁边的 `truekeys.dll` 读取运行时（按 SHA-256 校验），使用系统 SHA-256（CNG）计算哈希，并使用系统字体绘制窗口，不携带其他程序、哈希代码或字体数据；Linux 应用则是包含全部内容的单文件。按键绑定标签页（`installer/src/editor/` 为编辑器逻辑，`installer/src/ui/` 为界面）：将 `truekeys.ini` 按行保存，因此编辑只改动涉及的行，注释、顺序和换行符保持不变；按玩家状态显示每个按键的功能（分区、父分区和 `[native]`）；并按运行时解析器的规则检查文件。保存（`installer/src/app/engine.rs`）会先备份、原子写入，游戏运行时暂存 `[native]` 改动，并读取 `truekeys-status.txt` 确认文件已被接受，若 truekeys 报告问题行则恢复旧文件。
- **替身启动**（`crates/runtime/src/standin.rs`）：宿主映射游戏 DLL 并在游戏自身入口之前调用其入口；truekeys 的入口检查映像是否为受支持版本（头时间戳和大小），并在任何游戏代码运行前启动插件。
- **运行时**（`crates/runtime`，无依赖的独立 DLL）：通过游戏导入表和已加载系统模块查找所需的 Windows 函数，为所有请求游戏原版图标库的 UI 影片提供图标库，将提示中的手柄图标替换为绑定按键的键帽，并启动控制模块。
- **控制模块**（`crates/controls`）：每帧（在游戏的 pad 更新中）读取按键、判断玩家状态，并将绑定动作的数值交给游戏的动作读取函数。大多数按键是原生绑定：游戏自带的键盘设备挂接到玩家控制上，每个动作以该按键作为来源，由游戏自身决定是否激活。其余通过重定向调用点（以及一个 UI 虚表槽位）调用游戏自身函数，并对照受支持版本校验：镜头视角输入（`camera.rs`）、菜单焦点、设置控件与悬停（`menu.rs`）、世界地图镜头（`worldmap.rs`）、通过游戏装备函数实现的武器槽位（`weapons.rs`）、在游戏 UI 上绘制的小型自制压力表影片（`ui.rs`、`meter.rs`）、游戏帮助文本框中的提示（`toast.rs`），以及动作读取与 pad 写入（`hooks.rs`）。
- **宿主层**（`crates/host`）：无 C 运行时的 Windows 底层封装：分配器、文件、日志、带校验的调用点重定向。在 PengVIn 上（`native.rs`；通过缺少 Windows 模块列表判断），函数通过游戏自身的 `GetProcAddress` 获取，缺少的少数函数由进程内 C 库提供；鼠标通过 PengVIn 自己的 Wayland 连接和自制事件队列读取，或从 X11 原始事件读取。
- **图标库**（`tools/build_icon_library.py`）：使用 `assets/` 中的图片从零编写（SWF / Scaleform GFx 标签、AVM2 字节码）；只有游戏查找图标所用的类名来自游戏。

## 目录结构

```
crates/host       Windows 底层封装（no_std）
crates/controls   控制逻辑
crates/runtime    运行时（键帽、启动）；--features standin 时为安装器放入的 DLL
                  （--features pengvin：供 PengVIn 使用）
installer/        应用：安装器与按键绑定编辑器（Windows 和 Linux）
patcher/          旧版补丁工具，ini_upgrade.py（将旧 truekeys.ini 升级到新版本）
tools/            build_icon_library.py、previous_defaults.py（从 git 生成 config/previous）、package_release.py
assets/keycaps    键帽与摇杆图片（glyphs.bin = 键帽顺序）
assets/kenney     Kenney "Input Prompts" 图片，用于手柄按键
config/           默认 truekeys.ini；previous/：所有历史默认配置（用于升级）
docs/             按键图页面（GitHub Pages）与 README 图片
docs/research     游戏控制系统研究笔记、Ghidra 脚本
data/actions.tsv  游戏动作表：索引、名称哈希、名称（如有）
patches/          仅旧补丁版 exe 需要的 larp-amd 修改
```

## 参与贡献

请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md)：仅限原生键鼠（绝不使用手柄输入），以及一个功能对应一个按键。AI 代理请阅读 [AGENTS.md](AGENTS.md)。

## 许可证

除 [THIRD-PARTY.md](THIRD-PARTY.md) 中列出的第三方内容外，全部采用 [GNU General Public License v3.0](LICENSE)。你可以使用、修改和分享 truekeys，但分发副本或修改版时必须继续遵守 GPL 并提供源码。
