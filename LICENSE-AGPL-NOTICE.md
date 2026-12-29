# 许可证说明：汉化版与陶瓦联机（AGPL）

本文件说明这个汉化版仓库里三层许可证如何并存。它不替代任何一份许可证
原文；上游的 `LICENSE` 本体未被改动。写于 2026-12-19，内置陶瓦联机时。

## 三层许可证

1. **上游 Starling**：仓库根目录 `LICENSE` 里的 PolyForm Shield 1.0.0 +
   Starling Additional Terms 1.0；其中 commit `97dd3655` 及以前已按 MIT
   发布的部分仍是 MIT（见 `LICENSES/MIT-Horizon.txt`），第三方部分按
   `THIRD_PARTY_NOTICES.md` 各条目所写的许可证。这些条款对相应代码继续
   有效，不因本文件而改变。
2. **陶瓦联机 Terracotta**：AGPL-3.0-or-later（GNU Affero 通用公共许可
   证第 3 版或更新版），全文见仓库根目录 `LICENSE-AGPL-3.0.txt`。
   陶瓦自带的 AGPL 例外只覆盖「打包未修改二进制且不链接」或「经 IPC
   接口与未修改的陶瓦交互」两种用法；本汉化版把陶瓦的 Java API 与
   `libterracotta.so` 内置进 APK、经 JNI 同进程链接，两个例外都不覆盖，
   所以按 AGPL 的要求处理（与参考汉化版的做法一致）。
3. **本汉化版的改动**：汉化、陶瓦宿主代码与联机页等本仓库新增/修改的
   部分，按 AGPL-3.0-or-later 发布。也就是说，分发这个汉化版的 APK 时，
   整个组合作品按 AGPL-3.0-or-later 提供对应源码；其中上游 Shield/MIT
   部分同时仍受其原条款约束（例如 Shield 的非商用竞争限制），两层条款
   并行适用，不互相取消。

## 哪些文件是 AGPL

- 陶瓦上游文件：`packaging/android/java/net/burningtnt/terracotta/TerracottaAndroidAPI.java`
  （v0.4.2 的 `ffi/TerracottaAndroidAPI.java`，两处修改及原因写在文件头，
  满足 AGPL §5 的修改注明要求），以及构建时从上游 release 下载、sha256
  钉版校验后打进 APK 的 `libterracotta.so`（版本、下载地址与校验值见
  `THIRD_PARTY_NOTICES.md` 的 Terracotta 节与
  `packaging/android/build_apk.py` 的 `TERRACOTTA_ASSETS`）。陶瓦源码：
  <https://github.com/burningtnt/Terracotta>（v0.4.2）。
- 本汉化版自写的宿主代码（文件头有 AGPL 声明）：
  `packaging/android/java/io/github/juanluci/starling/TerracottaManager.java`、
  `TerracottaVpnService.java`，以及 `StarlingActivity.java`、
  `packaging/android/AndroidManifest.xml`、`packaging/android/build_apk.py`
  中的陶瓦相关部分，和游戏内的陶瓦 JNI 桥与联机页。
- 本汉化版的其余改动（汉化文本等）同样按 AGPL-3.0-or-later 发布。

## 发布时要做的

- **附 AGPL 全文**：发布包与源码仓库都要带上 `LICENSE-AGPL-3.0.txt`
  （本仓库根目录已有），并保留各文件的版权与许可证声明、修改注明。
- **提供对应源码**：发布 APK 的同时，公开与该 APK 完全对应的完整源码
  （含汉化与联机改动），免费、无需注册获取；陶瓦部分给出上游源码地址
  与版本（见上）。这是 AGPL §6 的要求，也是上游 Additional Terms 对
  fork 的「Open」要求。
- **网络使用（AGPL §13）**：用户通过网络与本程序交互时应能拿到源码。
  对这个客户端游戏，公开的源码仓库即满足这一条；发布页请链到源码仓库。
- **不要去掉上游声明**：`LICENSE`、`LICENSES/`、`THIRD_PARTY_NOTICES.md`
  里的上游与第三方声明都要保留；陶瓦的版权归陶瓦贡献者，联机页页脚
  标明「联机由陶瓦联机 Terracotta 提供（AGPL-3.0）」。

本文件是项目维护者的许可证安排说明，不是法律意见；正式公开发布前如有
疑问，建议再确认一遍上游 Starling 与陶瓦各自的条款。
