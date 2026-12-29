**Starling 0.9.0：游戏之前的启动器、Horizon 最新的模组 API，以及为你的手机而构建的游戏。**

## 安装

- **已经装了 Starling：** 在游戏内点**更新**。
- **第一次来，或从 Horizon Android 迁移：** 下载下方适合你手机的 APK 并打开它。几乎所有手机都用 **`starling-0.9.0-arm64-v8a.apk`**。较旧的 32 位手机用 `armeabi-v7a`，x86 平板和模拟器用 `x86_64` 或 `x86`。

## 0.9.0 的新内容

### 新增

- **游戏之前的启动器，**来自 Horizon Android：多个配置（profile），每个配置有自己的世界、模组和设置；一个来自 Horizon 和 Modrinth 的模组、资源包与光影包目录；以及你已安装的内容，可以随时启用或停用。
- **皮肤与披风的衣柜，**与你的 Microsoft 账号同步。
- **Calibrate...**（校准……）会逐一尝试你的手机绘制世界的方式，并保留最快的那种。
- **自定义 GPU 驱动**（64 位 ARM，实验性），在图形设置中的 **GPU Drivers...** 里，以及**光线追踪**（实验性）。
- **显示控制与安全区，**让游戏能避开刘海或圆角完整显示。
- **触控操作：** 按钮的标签可以编辑，预设可以删除，中心按钮只会对真正生效的触摸发出点击反馈。
- **Pause in the Background**（后台暂停，Options，Recommended）：离开游戏时，游戏会暂停并静音。
- **鼠标可以点击**标题画面上的卡片，菜单上方还会显示一个小小的 FPS 计数器。
- **手机以 100% 分辨率缩放启动，**远景细节为 "Mobile"。
- **加载画面半秒内出现。**
- **Diagnostics**（诊断，长按应用图标）可以为下一次启动选择图形 API，即使游戏打不开也可以，还能分享它的 ZIP。
- **游戏文件夹里的图片不再出现在相册中，****马来语**的翻译也更完整了。

### 更快

- **Horizon Android 的性能工作：** 地形按 Horizon Android 0.7.8 的方式绘制，暂停菜单不再绘制世界，阴影贴图最大 4096，世界之上的菜单最高 60 FPS，这样它们不会让手机发热。
- **带模组的游戏打开更快：** 在装有约 20 个模组的手机上快了约 6 秒。

### 模组

- **模组使用 Horizon 最新的模组 API。**来自 Horizon 目录的内容模组（`.hmod`）可以加载。**原生模组**可以从启动器或游戏内目录安装；然后 **选项 > 模组 > 编译** 会下载一个为你的确切 Starling 版本构建的库，通常只需几秒（64 位 ARM）。
- **Starling 旧的 `.hnmod` 模组已不再能运行。**为它们制作的模组需要改用其 Horizon 版本。
- **模组开关在关闭 Options 时一次性生效，**并会记住你的选择。
- **某个模组为一种没有任何模组添加的类型所写的配方，不再会阻止世界加载。**

### 修复

- **目录重新列出 Horizon 的模组了，**也不会再把你已经有的模组下载第二遍。
- **世界加载时应用切到后台导致的崩溃**（Mali-G57 等）。
- **PowerVR：** GE8320 在 Vulkan 上的崩溃，以及 BXM 的限制问题。
- **Fujitsu 和其他 32 位手机能重新启动了，**性能较弱的手机也不再在加载后立刻崩溃。
- **崩溃不再会把图形切换到 OpenGL ES，**Diagnostics 也不再在生成第二份报告时崩溃。
- **带计算程序（compute programs）的光影包**不再会在不设防的 GPU 上写到其图像之外。
- **世界升级**在共享游戏文件夹中可以正常工作，新世界在为其模组重启时也会保留其游戏模式。
- **滑杆**不再卡住游戏，也不再在你滚动时抢走你的手指。
- **触控：** 相机和聊天按钮、GoyControl 的潜行、F3+F4 切换器和控制编辑器都恢复正常工作。
- **物品栏中的玩家预览**会跟随虚拟光标，关掉的震动也会保持关闭。

### 最新的 Horizon

Starling 现在基于 Horizon 最新的基线，比 0.8.0 的基线领先约 31,000 个提交，其中大部分就是上面这些模组所基于的新模组 API。

## 报告 bug

打开一个 [issue](https://github.com/starling-client/starling/issues/new/choose)，并附上诊断 ZIP：**选项 > 诊断 > 导出**；如果游戏打不开，则长按应用图标 > **诊断**。在 Discord 上，`/crash` 会一步步引导你完成。

## 不确定该装哪个 APK？

在手机上给本页截个图，发给 ChatGPT 之类的 AI 助手，请它查一下你手机的型号：它会告诉你哪个 APK 适合你的手机。

---

Starling 是非官方的：这不是官方 Minecraft 产品，未经 Mojang 或 Microsoft 批准，也与 Mojang 或 Microsoft 无关。游戏本体是 Ludovic Marie 制作的 [Horizon](https://github.com/ludovic111/horizon)；Starling（Android 移植版，原名 Horizon Android）由其共同创始人 [@JuanLuci](https://github.com/JuanLuci) 和 [@Vasysik](https://github.com/Vasysik) 制作。许可证为 PolyForm Shield 附 Starling 附加条款（变更前代码仍为 MIT，见仓库 LICENSE）。
