> **说明**：本文是非官方简体中文汉化版的说明文档，基于 [Starling](https://github.com/starling-client/starling) 翻译，并非官方发布，与 Starling 官方无隶属关系。英文原文见 [README.md](README.md)。

<p align="center">
  <img src="https://img.shields.io/badge/Minecraft-Java%2026.3-5D9C3F" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="https://github.com/ludovic111/horizon"><img src="https://img.shields.io/badge/fork%20of-Horizon-F0795A" alt="Fork of Horizon"></a>
  <img src="https://img.shields.io/badge/platform-Android-2A2470" alt="Android">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-PolyForm%20Shield%20%2B%20Starling%20terms-3B2F7E" alt="PolyForm Shield 许可证，附 Starling Additional Terms（Starling 附加条款）"></a>
  <a href="https://discord.gg/7xcp8Y5nkv"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p align="center">
  <a href="#下载"><b>下载</b></a> ·
  <a href="https://discord.gg/7xcp8Y5nkv"><b>Discord</b></a> ·
  <a href="#android-现状"><b>Android 现状</b></a> ·
  <a href="roadmap/starling.md"><b>路线图</b></a> ·
  <a href="#模组"><b>模组</b></a> ·
  <a href="#从源码构建"><b>从源码构建</b></a> ·
  <a href="CONTRIBUTING.md"><b>参与贡献</b></a> ·
  <a href="https://github.com/ludovic111/horizon"><b>Horizon</b></a>
</p>

# Starling

**Starling（原名 Horizon Android）是 Minecraft: Java Edition 26.3 的一个轻量级 Android 移植版。**由 Starling 创始人 [JuanLuci](https://github.com/JuanLuci) 与 Horizon Android 创始人 [Vasysik](https://github.com/Vasysik) 共同创立。它是 [Horizon](https://github.com/ludovic111/horizon) 的一个分支（fork）——Horizon 是用 Rust 重写的 Java 版游戏：它读取相同的世界、遵循相同的规则、生成与 Java Edition 相同的地形，并通过差分测试工具（differential harnesses）与原版逐项比对校验。你用自己那份 Minecraft 的文件来游玩；它免费、开源、非官方。而且它原生运行，中间没有 Java 虚拟机，也没有 OpenGL 转译层，因此在手机上启动快、运行流畅。

> 这不是官方 Minecraft 产品，未经 Mojang 或 Microsoft 批准，也与 Mojang 或 Microsoft 无关。Starling 不包含任何 Minecraft 代码、资源或数据：你需要自己合法获得的 Minecraft: Java Edition 26.3。

## 下载

**加入我们的 [Discord](https://discord.gg/7xcp8Y5nkv)**，获取帮助、反馈 bug、了解最新消息。

**[Starling v0.9.0](https://github.com/starling-client/starling/releases/latest)**。已经装了 Starling？在游戏内点**更新**即可。第一次来？从[发布页面](https://github.com/starling-client/starling/releases)下载 `starling-0.9.0-arm64-v8a.apk`，在手机上打开它（Android 会要求你允许从浏览器或文件管理器安装应用）。

**Starling Preview** 是下一代 Starling，基于 [Sunrise](https://github.com/sunrise-org/sunrise) 构建：这是一个测试版，以预发布（pre-release）形式发布在[发布页面](https://github.com/starling-client/starling/releases)（`starling-preview-arm64-v8a.apk`）。它是一个独立的应用，与正式版并排安装，有自己的 `StarlingPreview` 文件夹、世界、模组和登录状态，并且可以覆盖安装在旧版 Preview 之上。

**你需要** Android 8 或更高版本、兼容的图形驱动，以及约 2 GB 可用空间。ABI、GPU 与资源准备方面的限制见 [Android 架构](docs/android-armv7.md)；32 位 x86 需要导入预先准备好的资源。用拥有 Minecraft: Java Edition 的 Microsoft 账号登录，或者离线游玩（大多数服务器需要登录）。不需要电脑：首次启动时，Starling 会从 Mojang 的服务器下载游戏文件，并在手机上一次性准备好（在 POCO F6 Pro 上用时 79 秒，性能较弱的手机会更久）。等待期间可以去钓鱼，或者改改设置。

开发在 [starling-client/starling](https://github.com/starling-client/starling) 进行，Starling 与 Horizon Android 现在已合并为同一个应用；基于 Sunrise 的 Starling 在 `sync-sunrise-1` 分支上。每次推送（push）的构建都是 **Starling Preview**，位于 [GitHub Actions](https://github.com/starling-client/starling/actions/workflows/android.yml)（某次运行的 `starling-apk-<abi>` 构建产物；GitHub 要求登录后才能下载）：它是一个独立的应用，与正式版并排安装，有自己的 `StarlingPreview` 文件夹和登录状态。你也可以[从源码构建](#从源码构建)。

## 现在能玩到什么

- **游戏之前的启动器：** 多个配置（profile），每个配置有自己的世界、模组和设置；一个来自 Horizon 和 Modrinth 的模组、资源包与光影包目录；以及你已安装的内容，可以随时启用或停用。
- **在手机上完成准备：** 用 Microsoft 账号登录，游戏文件从 Mojang 下载并在手机上准备好——为此临时获取一个 Java 运行时，用完即删除；游戏的全部语言都包含在内。准备期间，你可以在小池塘里钓鱼，或者在这个专为该界面制作的手绘界面皮肤里修改设置（游戏本身的界面外观正是正在准备的内容之一）。在电脑上预先准备好的资源同样可以打开。
- **游戏本体：** 单人游戏，带原版（vanilla）的世界生成、生物、村民、袭击、红石、全部命令、HUD 和配方书；存档采用原版格式，应用一离开屏幕就立即保存。1.8 到 26.2 的世界会像原版一样升级。Starling 紧跟 Horizon 的进度。
- **触控操作：** 屏幕上完成每一个动作，从移动摇杆到快捷栏、聊天、命令和 F3；布局可以在游戏内移动、缩放、调透明度，进入世界之前也可以调整；潜行（Sneak）可选按住（Hold）或切换（Toggle）。提供基岩版（Bedrock）的操作模式：摇杆（浮动或固定）或方向键（D-pad）；点按交互（点按会攻击手指下的生物或使用手指下的方块，长按会破坏方块、与生物交互或在空中使用物品），或者瞄准准星。按住 F3 会弹出它的组合键（区块边界、碰撞箱、工具提示……）；选取方块（Pick Block）和玩家列表是可开关的按钮；方块被破坏或一叠物品被拆分时手机会震动；还可以转手机瞄准（陀螺仪，默认关闭）。按钮使用基岩版自己的按钮样式，在资源准备完成后从 Mojang 的示例仓库下载到手机上（Starling 不自带这些按钮，只带它们的名字和哈希值），下载不到时则用 Starling 自己的按钮。
- **自定义控制：** 打开 **H > 控制 > 自定义控制**，或 **选项 > 控制 > 自定义布局**。Horizon Android 的编辑器支持 MCPE 和 GoyControl、独立的预设、撤销/重做、按钮尺寸、颜色、可见性，以及最多三个输入绑定。**Look while interacting**（交互时环视）包含攻击与使用/放置手势；**360-degree movement**（360 度移动）默认关闭。见 [Android 控制](docs/android-controls.md)。
- **基岩版物品栏（Bedrock Inventory）：** 创造模式物品栏把物品和你的物品栏并排显示，有六行物品和一个 2x2 合成格，点按一下就拿一整组。默认开启；在 **选项 > 控制** 中关闭即可切回 Java 版布局。
- **你的名字和皮肤：** 在 选项 > 皮肤自定义 中，设置你的世界所用的名字，以及一个来自你的文件（或 `Starling/skins`）的皮肤，经典（classic）或纤细（slim）均可；用 Starling 打开一个皮肤 PNG，它会立刻被穿上。
- **手机自带键盘：** 点按文本框弹出键盘，点按旁边收起，每个界面都如此。聊天、告示牌和书里有它的联想、自动纠正、滑动输入和剪贴板（命令和搜索不带自动纠正）；聊天栏上有一个粘贴（Paste）按钮；当只有一个补全结果时，按回车即可执行命令（`/gamemode c` 会执行 `/gamemode creative`）。
- **从 Horizon Android 迁移：** Starling 会提议把它的世界和资源包带过来——在初次设置时，或在标题画面上——而且是复制：Horizon Android 会保留它自己的那份。
- **你的文件触手可及：** 世界、资源包、光影包、模组和截图都放在手机存储的 `Starling` 文件夹里，任何文件管理器都能打开（首次启动时若拒绝了授权，之后点「打开包文件夹」按钮会再次询问）。用 Starling 打开 `.starling` 或 `.hmod` 文件，即可添加一个包、一个世界或一个模组。
- **为手机而做：** 首次启动时为你的设备挑选合适的设置，还有一个显示 FPS、内存和温度的统计浮层。
- **Horizon 自己的额外功能：** 新菜单（原版菜单只差一个设置）、图形预设等等；凡是会改变原版外观的，默认全部关闭。见[设置](https://playhorizon.dev/docs/settings)。
- **资源包与数据包：** 资源包可以正常工作；数据包可以加载函数（functions）、谓词（predicates）和物品修饰器（item modifiers）。
- **服务器：** 支持离线模式服务器，也支持 Velocity 等代理后面的服务器，带它们的资源包、彩色聊天、Boss 血条、告示牌、工作站菜单（附魔、铁砧、锻造……）、飞行，以及服务器设定的属性。插件服务器的对话框、聊天按钮、自定义盔甲（ItemsAdder、Nexo）、骑在生物身上的模型（ModelEngine、BetterModel）和可点击的家具都能工作；触控摇杆的移动方式也能被各服务器的反作弊（GrimAC 之类）接受：自由方向（Free Direction）、方向键（D-pad）或模拟（Analog），按服务器分别记住。
- **光影包：** Iris 和 OptiFine 的光影包——如 Complementary、MakeUp、BSL、Photon 和 Bliss——可以在手机上运行，加载时即完成转译：把它们放进 `Starling/shaderpacks`，在 **视频设置 > 光影包** 中选择；那里的 **自动** 配置档会让光影适配你的手机，旁边还有 **光影选项**、**分辨率** 和 **帧率上限**。在骁龙 8 Gen 2 上用自动档：MakeUp 87 fps、Complementary Reimagined 59、BSL 54、Complementary Unbound 39、Photon 27 到 39。见[路线图](roadmap/starling.md)。
- **Starling Visuals：** Starling 自己的光影包，为手机而作，随应用附带：在 **视频设置 > 光影包** 中选择它（[packaging/shaderpacks/starling-visuals](packaging/shaderpacks/starling-visuals)，发布页面上也有 `StarlingVisuals.zip`）。阳光与阴影、带波浪和深度的水、低处和黎明时更浓的雾气、穿过树木和云层的太阳光线、辉光（bloom），以及手中火把的光。
- **模组：** Horizon 的模组，基于它最新的模组 API：内容模组（`.hmod`），以及带为你的确切 Starling 版本构建的库的原生模组，从手机上下载。见[模组](#模组)。

## Android 现状

Android 移植版目前覆盖到什么程度；现在和接下来在做什么，见[路线图](roadmap/starling.md)。游戏本体是 Horizon 的：它的一致性审计（parity audit）在桌面端测得，见 [Horizon 的项目状态](https://github.com/ludovic111/horizon#project-status)（[以 Starling 的基线为准](docs/horizon-parity.md)）。

| 部分 | 进度 | 说明 |
| --- | --- | --- |
| 游戏本体（单人） | <img src="docs/media/progress/100.svg" alt="100%"> | Horizon 的游戏，与桌面端相同 |
| 触控操作 | <img src="docs/media/progress/100.svg" alt="100%"> | 每一个动作都有，布局可编辑、按钮可自定义；在服务器上可用摇杆、方向键或自由方向；基岩版按钮从 Mojang 下载 |
| Starling 文件夹、`.starling` 与 `.hmod` 文件 | <img src="docs/media/progress/100.svg" alt="100%"> | 包、世界、模组和游戏文件，都能用 Starling 打开 |
| 资源包 | <img src="docs/media/progress/100.svg" alt="100%"> | 服务器资源包也支持，加载时不卡住游戏 |
| 性能调优 | <img src="docs/media/progress/95.svg" alt="95%"> | 按手机挑选设置，分辨率最低可降到 25% 以照顾性能较弱的手机；中端手机尚未测量 |
| 设置 | <img src="docs/media/progress/100.svg" alt="100%"> | 不起作用的选项会置灰，手机用不了的选项会隐藏 |
| 模组 | <img src="docs/media/progress/95.svg" alt="95%"> | Horizon 的目录，启动器和游戏内都有：内容模组，以及带为每个 Starling 版本构建的库的原生模组（64 位 ARM） |
| 服务器 | <img src="docs/media/progress/100.svg" alt="100%"> | 离线模式服务器与代理、对话框、聊天按钮与链接、用已登录账号的安全聊天 |
| 服务器插件 | <img src="docs/media/progress/100.svg" alt="100%"> | 来自任何包的自定义盔甲、骑在生物身上的动画模型、方块与物品展示实体、可点击的家具、物品冷却、无阴影的 HUD 文字 |
| 反作弊服务器上的移动 | <img src="docs/media/progress/95.svg" alt="95%"> | 按服务器选择自由方向、方向键或模拟；测试中在 GrimAC 和 Pika 上没有回拉；破坏方块的方式与原版预测一致（先挖掘，再移入其空间）；ViaVersion 后面的某些旧版本服务器仍会回拉 |
| 光影包 | <img src="docs/media/progress/95.svg" alt="95%"> | Complementary、MakeUp、BSL、Photon 和 Bliss 能在手机上运行，带 Auto 配置档和 Shader Options；部分效果仍有差异 |
| APK 构建与更新 | <img src="docs/media/progress/100.svg" alt="100%"> | 发布页面上有签名的正式版，自 v0.1.0.1 起由游戏自己提议并安装更新（第一个被提议的版本是 v0.1.1）；每次推送也会在 GitHub Actions 中构建一个 APK |
| 对局域网开放与邀请 | <img src="docs/media/progress/95.svg" alt="95%"> | Horizon 的功能，游戏内已有；在手机上还很少尝试 |
| 实体手柄 | <img src="docs/media/progress/100.svg" alt="100%"> | Android 的手柄，已在手机上试过 |
| 在手机上完成准备 | <img src="docs/media/progress/100.svg" alt="100%"> | 用官方 26.3 文件在手机上 79 秒准备完成，Java 为此临时下载；准备期间可以钓鱼和改手绘设置 |
| Microsoft 账号登录 | <img src="docs/media/progress/100.svg" alt="100%"> | 首次启动时和游戏内（标题画面角落）均可；验证码与所有权校验在手机上可正常工作 |

标题画面的账号按钮还可以管理已保存的 Microsoft、Ely.by 和离线配置。切换、注册与服务商兼容性见 [Android 账号](docs/android-accounts.md)。

ARMv7 的构建说明以及 GPU/内存限制记录在 [Android 架构](docs/android-armv7.md) 中。正式版 APK 为 ARM64、ARMv7、x86 和 x86_64 发布；请安装与你的设备匹配的那个。

本地崩溃报告、Android 退出历史，以及可选的 CPU/GPU 性能记录，可在 **Options → Diagnostics** 下找到。导出一个诊断 ZIP，检查一遍，再随 bug 报告一起分享。内容、限制与控制项见 [Android 诊断](docs/android-diagnostics.md)。在安装之前或启动早期失败之后，Diagnostics 也会在一个独立窗口中打开；长按应用图标即可在不启动游戏的情况下进入。

## 模组

Starling 运行 Horizon 的模组，基于 Horizon 最新的模组 API。从目录安装——在启动器里或游戏内都可以——或者用 Starling 打开一个模组文件：它会出现在 **选项 > 模组** 中。

- **原生模组（仅 64 位 ARM）：** 从目录安装一个，然后点 **选项 > 模组 > 编译**。Starling 会下载一个为你的确切 Starling 版本构建的库，通常只需几秒，然后带着它重启。这需要联网；更新之后需要重新编译。其他应用架构会说明这一限制，并且不提供编译选项。
- **`.hmod` 内容模组：** 纯数据模组，无需编译任何东西。见[模组](docs/mods.md)。

Starling 旧的 `.hnmod` 模组和 WebAssembly 模组已不再能运行：为它们制作的模组需要改用其 Horizon 版本。

**Starling 正在迁移到 Sunrise 的模组 API。**下一代 Starling 基于 Sunrise 构建，新模组应为 Sunrise 制作。今天能在 Starling 上运行的 Horizon 模组会继续运行，为 Starling 0.9.0 制作的模组也一样。

## 从源码构建

面向开发者。要求：Rust 1.90 或更新版本（带 `aarch64-linux-android` 目标）、[cargo-ndk](https://github.com/bbqsrc/cargo-ndk)、Android SDK（build-tools 35.0.0、platform 36、NDK r28c）、JDK 25，以及 Python 3.10 或更新版本。

```sh
git clone -b starling https://github.com/starling-client/starling.git
cd starling
python packaging/android/build_apk.py            # the APK lands in target/android/
```

构建过程用宿主机的 JDK 编译 Horizon 原创的导出器类，并打包其已校验的捆绑包。设置了 `HORIZON_MINECRAFT_DIR` 时，它将其用作只读来源；否则，它会把校验和（checksum）锁定的编译输入下载到一个被忽略的构建缓存中。Minecraft 的 jar、库和资源永远不会被打包进去。

初次设置的手绘界面皮肤由 `python packaging/lowbudget/make.py`（使用 Pillow）生成到 `packaging/lowbudget/pack`，APK 会原样带上它。

APK 不包含任何游戏文件。在手机上，Starling 从 Mojang 的服务器下载它们并在手机上准备好。若改为在电脑上准备，它会从**你自己的** Minecraft: Java Edition 26.3 构建资源，并按 `research-lock.json` 中的校验和验证，方式与 Horizon 相同：

1. **客户端：** 用官方启动器安装 Java Edition，并游玩一次 26.3。Horizon 从启动器的游戏目录读取 `versions/26.3/`、`libraries/` 和 `assets/`。如果你的目录在别处，传入 `--minecraft-dir` 或设置 `HORIZON_MINECRAFT_DIR`。
2. **服务器 jar：** 26.3 的服务器 jar，来自你启动器中 `versions/26.3/26.3.json` 里的 `downloads.server.url`。用 `--server-jar` 传入，或设置 `HORIZON_SERVER_JAR`。

```sh
cargo run --release -p horizon-prepare -- --prepare --server-jar ~/Downloads/server.jar   # needs JDK 25
```

准备好的文件落在被 git 忽略的 `.local/horizon-client/26.3` 中。把该文件夹压缩成 zip，把 zip 改名为 `.starling`，再用 Starling 打开它。它衍生自游戏本身：永远不要提交或分享它。

## 参与贡献

欢迎提交 issue 和 pull request：见 [CONTRIBUTING.md](CONTRIBUTING.md)。游戏本体本身的改动应提交到上游 [Horizon](https://github.com/ludovic111/horizon)；Starling 是它外面的 Android 应用。

## 许可证

[PolyForm Shield 许可证，附 Starling Additional Terms（Starling 附加条款）](LICENSE)，改编自 Sunrise 的版本。在许可证变更之前发布的代码（包括 Horizon 的代码）仍沿用其 [MIT 许可证](LICENSES/MIT-Horizon.txt)。各依赖保留其各自的许可证。本简体中文汉化版内置陶瓦联机（Terracotta，AGPL-3.0），故汉化版整体按 AGPL-3.0-or-later 发布，见 `LICENSE-AGPL-NOTICE.md` 与 `THIRD_PARTY_NOTICES.md`。Minecraft 是 Mojang Synergies AB 的商标；Minecraft 的代码与资源归 Mojang 和 Microsoft 所有，受 [Minecraft EULA](https://www.minecraft.net/en-us/eula) 约束。准备好的资源只留在你的设备上，永远不会发布。

第三方致谢与许可证：[第三方声明](THIRD_PARTY_NOTICES.md)。

## 作者

Starling（Android 移植版）由 JuanLuci（[@JuanLuci](https://github.com/JuanLuci)）制作。Horizon 由 [Ludovic Marie](https://lu4ovic.com)（[@ludovic111](https://github.com/ludovic111)）制作。

已在 POCO F6 Pro（骁龙 8 Gen 2、Adreno 740、12 GB 内存、Android 16）上测试。它也曾在 Tecno Pova 7、Mali-G57 和 Mali-G68 GPU、Redmi Note 8（Mali-G52）以及许多其他设备上运行。
