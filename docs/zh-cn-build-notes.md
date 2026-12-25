# Starling 简体中文汉化（基于上游最新版）

基线：`starling-client/starling` 默认分支 `starling`，HEAD `1541394`（2026-12-18）。
参考：`wenrongxx/starling-zh-cn`（基于 0.9.0 的汉化）。上游自 0.9.0 后代码基本未变
（仅许可证、README、CI），所以旧汉化可平移；本包在此基础上做了更全面的补全。

本包是**改动文件包**：把包内文件按原路径覆盖到上游源码树即可。字体文件较大
（4 个 Noto Sans SC，约 44 MB），是中文能显示的前提，不要漏。

## 覆盖范围（比参考汉化更全面的部分标 ★）

- 启动器界面：映射表 960 → 1669 条（精确 1436 + 模板 233）★
  - ★ 模板匹配：含 `{}` 的动态文案（如「已安装 3 个项目…」）旧版永远命不中，现可译
  - ★ 补全 browser/skins、触控编辑器、快捷键面板等旧版漏译约 700 条
  - ★ 三条绘制路径全挂钩子（两套 Ui + 快捷键面板按钮），测宽/截断/折行与绘制同译
  - 结果缓存 + `i18n_missing:` 日志（logcat 可查漏翻）
- 游戏内语言：`zh_cn.json` 补全到与 en_us 同键集 1686/1686（上游自带缺 547 键）★
  - ★ 触控设置整页 31 条 caption 补键（en+zh 同步，旧版整页英文）
  - lowbudget pack 的 `zh_cn.json` + pack.mcmeta language 段
  - 默认语言 zh_cn + 首次运行一次性迁移（之后玩家自选语言保留）
- 游戏内硬编码直译约 283 处 ★：触控设置、控制布局/编辑器、keypad、资源包页、
  更新弹窗、皮肤/衣柜、聊天过滤封禁提示等（旧版只译了其中几处）
- Android 原生层 ★：Java 硬编码对话框/Toast/通知 22 条直译；
  诊断页新增 `values-zh-rCN`（随系统语言）
- 光影包 Starling Visuals ★：新建 `shaders/lang/zh_cn.lang`（+ en_us.lang，
  英文界面也不再显示 `SUN_STRENGTH` 原始标识）
- 随包模组 wrench 9 条 ★；账号/目录/好友/Discord 状态等错误文案 81 条 ★
- 桌面启动器 `launcher/lang/zh.json` ★：补 155 条缺失 + 译 109 条未译（共 1509 条）
- 文档 ★：`README.zh-CN.md`、发布说明与 PLAY 的中文版
- 字体：Geist 四件套替换为 Noto Sans SC（400/500/600，OFL 许可证随附）。
  与参考汉化的合并字体不同，这里是纯 Noto（拉丁字母也是 Noto 风格）。

## 功能移植（参考汉化版同款，2026-12-19 晚追加）

- **微软登录**：旧版 MSA 设备码流程（微软自家 Minecraft 客户端 id +
  `login.live.com/oauth20_connect.srf` / `oauth20_token.srf`），登录链接带
  `otc`+`client_id` 自动填码。已 curl 实测设备码申请返回 200；
  真人账号完整链路需真机验证。注意：用微软自家 public client id 不是官方
  授权渠道，微软随时可能收紧（参考版 docs/LOGIN.md 有说明）。
- **IPv6 联机**：「对局域网开放」双栈监听（IPv4+IPv6 同端口），聊天栏给出
  公网 IPv6 直连地址（可点复制、第一条自动复制）；好友邀请码解析在安卓
  启动时注册；启动器设置新增「联机中继（可选）」框（写 horizon.txt friendsRelay）。
- **陶瓦联机（内置，实验）**：游戏内 hub 第 6 页「联机」——创建房间（先对
  局域网开放）、粘贴房间号加入、复制房间号/直连地址、停止联机；连上后用
  `127.0.0.1:端口` 直接连接。组件 Terracotta v0.4.2（.so 构建时下载 +
  sha256 钉版，不进仓库；arm64/armeabi-v7a）。首次加入/开房需允许 Android
  VPN 请求；回启动器会断联。
- **许可证随之变化**：陶瓦 AGPL-3.0 的例外不覆盖 JNI 内置链接，故本汉化版
  整体按 **AGPL-3.0-or-later** 公开源码（用户 2026-12-19 确认接受）。
  三层说明见仓库根 `LICENSE-AGPL-NOTICE.md` + `LICENSE-AGPL-3.0.txt`，
  第三方声明见 `THIRD_PARTY_NOTICES.md` 陶瓦节。发布时须公开对应源码。

## 未覆盖 / 已知问题

- 未做真机验证，也未构建 APK（本机无 Android NDK；完整构建建议走 GitHub Actions）。
  已验证：语言文件覆盖率工具（游戏 1686/1686、桌面启动器 1509 条无洞）、
  `cargo test -p horizon-client-core lang::` 18 项通过、
  `cargo check` 通过 horizon-client / horizon-client-render / starling-account /
  starling-catalog / horizon-friends / horizon-discord 等改动 crate（宿主机目标；
  ha_launcher 为 Android-only，未被宿主机 check 覆盖，仅 rustfmt 解析校验）。
- 缺字问题（切后台回来整片文字消失）参考汉化也未根治，本包未改图集逻辑，需真机复现后再修。
- F3 调试界面、专用服务器控制台、开发者文档（docs/ 367 文件）未译——原版 F3 亦英文。
- 运行时透传的下层英文错误（如 io/ureq 错误原文）仍会露英文。
- 预设名 `Default` 等存档标识保留英文（改名会破坏存档兼容）。
- 参考汉化的更新提示（读其官网 version.json）未移植——那是对方的发行渠道。

## 许可证注意

上游 2026-11-29 起改为 PolyForm Shield + Starling Additional Terms（变更前代码仍 MIT）。
发布汉化版 fork 需满足其第 3 节条件：源码公开、免费无广告、标注非官方等。
参考汉化仓库的 AGPL/MIT 说法已过时，不要沿用。

## 构建提示

覆盖文件后按上游 README 的 Build from source / packaging/android/build_apk.py 构建；
或推到自己的 fork 用仓库自带 GitHub Actions（android.yml）出 APK。
签名与上游不同，覆盖安装需先卸载（存档在 Starling 文件夹，不受影响）。

<!-- CI 触发：fork Actions 重新启用后补跑 cadfacb 的 checks/android。 -->
