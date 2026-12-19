//! 内置陶瓦联机（Terracotta）的 Rust 侧状态层。
//!
//! 陶瓦联机以 AGPL-3.0-or-later 授权，本内置实现同为 AGPL-3.0-or-later。
//!
//! 分层原因：本模块在 `horizon-client-lib` 里（`client_lib.rs` 有
//! `#![forbid(unsafe_code)]`，且该 crate 不依赖 `jni`，也拿不到游戏进程的
//! activity），所以这里只放安全代码：状态快照、JSON 解析、中文文案、后台
//! 轮询线程。真正的 JNI 桥（经 activity 的 classloader 加载
//! `io.github.juanluci.starling.TerracottaManager` 并调其静态方法）在游戏
//! crate 的 `game/starling/mobile_controls/terracotta_jni.rs`，它在启动时
//! 通过 [`register_backend`] 把函数指针注册进来；未注册时（桌面、宿主机
//! 测试）所有操作都是空操作、状态恒为待机。
//!
//! Java 侧契约（`TerracottaManager` 静态方法）：`startHost()V`、
//! `startGuest(String)Z`、`stop()V`、`stateJson()String`（未初始化时返回
//! `{"state":"waiting","index":0}` 一类 JSON，可能带 `"host_error"` 附加
//! 字段）、`isInitialized()Z`、`versionInfo()String`。状态 JSON 的字段与
//! 上游陶瓦 `getState()` 一致：`index` 单调递增，`state` 取值见
//! [`TerracottaState`]，`host-starting`/`host-ok` 带 `room` 邀请码，
//! `guest-ok` 带 `url` 直连地址，`host-ok`/`guest-ok` 带 `profiles[]`，
//! `guest-starting` 带 `difficulty`，`exception` 带 `type` 0–5。
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// 陶瓦联机状态（上游 `state` 字段的取值，未知值归 [`TerracottaState::Unknown`]）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TerracottaState {
    /// 待机：没有在联机，可以创建或加入房间。
    #[default]
    Waiting,
    /// 房主：等游戏对局域网开放，扫描本机 MC 端口中。
    HostScanning,
    /// 房主：已扫到端口，正在建房（此时已有房间号）。
    HostStarting,
    /// 房主：房间已创建，成员可加入。
    HostOk,
    /// 加入方：正在连接房主。
    GuestConnecting,
    /// 加入方：正在建立连接（带 NAT 难度 `difficulty`）。
    GuestStarting,
    /// 加入方：已连上，`url` 是直连地址。
    GuestOk,
    /// 出错（`exception_type` 给原因），须停止联机回待机后重试。
    Exception,
    /// 上游返回了不认识的状态字符串。
    Unknown,
}

impl TerracottaState {
    fn from_json(state: &str) -> Self {
        match state {
            "waiting" => Self::Waiting,
            "host-scanning" => Self::HostScanning,
            "host-starting" => Self::HostStarting,
            "host-ok" => Self::HostOk,
            "guest-connecting" => Self::GuestConnecting,
            "guest-starting" => Self::GuestStarting,
            "guest-ok" => Self::GuestOk,
            "exception" => Self::Exception,
            _ => Self::Unknown,
        }
    }

    /// 是否待机（只有待机时能创建/加入房间）。
    pub fn is_waiting(self) -> bool {
        self == Self::Waiting
    }
}

/// 房间成员（上游 `profiles[]` 的一项；`kind` 为 `HOST`/`LOCAL`/`GUEST`）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerracottaProfile {
    pub name: String,
    pub kind: String,
}

impl TerracottaProfile {
    /// 成员身份的中文说法。
    pub fn kind_label(&self) -> &'static str {
        match self.kind.as_str() {
            "HOST" => "房主",
            "LOCAL" => "本人",
            _ => "成员",
        }
    }
}

/// 一次状态轮询的快照。字段缺失时为 `None`/空，解析永不 panic。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TerracottaSnapshot {
    pub state: TerracottaState,
    /// 房间邀请码（`U/XXXX-XXXX-XXXX-XXXX`），房主建房后有。
    pub room: Option<String>,
    /// 直连地址（`127.0.0.1` 或 `127.0.0.1:端口`），加入方连上后有。
    pub url: Option<String>,
    /// 成员列表（`profiles[0]` 恒为房主/本人）。
    pub profiles: Vec<TerracottaProfile>,
    /// NAT 难度（`UNKNOWN`/`EASIEST`/`SIMPLE`/`MEDIUM`/`TOUGH`）。
    pub difficulty: Option<String>,
    /// `exception` 的原因编号 0–5。
    pub exception_type: Option<i64>,
    /// 宿主侧附加错误（如 `"vpn_denied"` 未授予 VPN 权限）。
    pub host_error: Option<String>,
    /// 宿主侧等待中标记（如 `"vpn_permission"` 等 VPN 授权）。
    pub host_pending: Option<String>,
    /// 上游单调递增的序号；轮询忽略未增大的响应。
    pub raw_index: u64,
}

/// 游戏 crate 注册进来的 JNI 后端（函数指针，无状态）。
pub struct TerracottaBackend {
    pub start_host: fn(),
    pub start_guest: fn(&str) -> bool,
    pub stop: fn(),
    pub state_json: fn() -> Option<String>,
    pub version_info: fn() -> Option<String>,
}

static BACKEND: OnceLock<TerracottaBackend> = OnceLock::new();
static SNAPSHOT: Mutex<TerracottaSnapshot> = Mutex::new(TerracottaSnapshot {
    state: TerracottaState::Waiting,
    room: None,
    url: None,
    profiles: Vec::new(),
    difficulty: None,
    exception_type: None,
    host_error: None,
    host_pending: None,
    raw_index: 0,
});
static POLLER: OnceLock<()> = OnceLock::new();
static VERSION: Mutex<Option<String>> = Mutex::new(None);

/// 注册 JNI 后端（只生效一次）。安卓游戏进程在移动控制初始化时调用。
pub fn register_backend(backend: TerracottaBackend) {
    let _ = BACKEND.set(backend);
}

/// 后端是否已注册（安卓游戏进程里为真，桌面/测试里为假）。
pub fn backend_registered() -> bool {
    BACKEND.get().is_some()
}

/// 创建房间（房主）。须先在游戏里对局域网开放；非待机时 Java 侧静默忽略。
pub fn start_host() {
    ensure_poller();
    if let Some(backend) = BACKEND.get() {
        (backend.start_host)();
    }
}

/// 用房间号加入房间。格式错误或非待机时返回 `false`。
pub fn start_guest(room: &str) -> bool {
    ensure_poller();
    BACKEND
        .get()
        .is_some_and(|backend| (backend.start_guest)(room))
}

/// 停止联机，回待机。异常状态也靠它复位。
pub fn stop() {
    ensure_poller();
    if let Some(backend) = BACKEND.get() {
        (backend.stop)();
    }
}

/// 当前状态快照（后台线程 500ms 轮询维护，绘制只读这里）。
/// 首次调用且后端已注册时懒启动轮询线程。
pub fn snapshot() -> TerracottaSnapshot {
    ensure_poller();
    SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// 陶瓦版本信息（Java `versionInfo()`），拿到后缓存，不每帧过 JNI。
pub fn version_info() -> Option<String> {
    if let Some(version) = VERSION.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return Some(version);
    }
    let version = BACKEND.get().and_then(|backend| (backend.version_info)())?;
    let version = version.trim().to_owned();
    if version.is_empty() {
        return None;
    }
    *VERSION.lock().unwrap_or_else(|e| e.into_inner()) = Some(version.clone());
    Some(version)
}

fn ensure_poller() {
    if BACKEND.get().is_none() {
        return;
    }
    POLLER.get_or_init(|| {
        // getState() 在 EasyTier 初始化期可能阻塞约 1 秒，只能在后台线程调。
        let spawned = std::thread::Builder::new()
            .name("terracotta-poll".into())
            .spawn(poll_loop);
        if let Err(error) = spawned {
            log::warn!("Terracotta: 轮询线程启动失败: {error}");
        }
    });
}

fn poll_loop() {
    loop {
        if let Some(backend) = BACKEND.get()
            && let Some(json) = (backend.state_json)()
            && let Some(next) = parse_state_json(&json)
        {
            let mut current = SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner());
            // index 未增大的是旧响应，忽略；但 host_error（如 VPN 被拒）可能
            // 在 index 不变时出现，它的变化要放行。
            if next.raw_index > current.raw_index
                || next.host_error != current.host_error
                || next.host_pending != current.host_pending
            {
                *current = next;
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// 解析 `stateJson()` 的 JSON。容错：字段缺失/类型不对只让对应字段为空，
/// 只有整体不是 JSON 对象时返回 `None`。
pub fn parse_state_json(json: &str) -> Option<TerracottaSnapshot> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let object = value.as_object()?;
    let text = |key: &str| {
        object
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let profiles = object
        .get("profiles")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| TerracottaProfile {
                    name: item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_owned(),
                    kind: item
                        .get("kind")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_owned(),
                })
                .collect()
        })
        .unwrap_or_default();
    Some(TerracottaSnapshot {
        state: object
            .get("state")
            .and_then(|v| v.as_str())
            .map_or(TerracottaState::Unknown, TerracottaState::from_json),
        room: text("room"),
        url: text("url"),
        profiles,
        difficulty: text("difficulty"),
        exception_type: object.get("type").and_then(|v| v.as_i64()),
        host_error: text("host_error"),
        host_pending: text("host_pending"),
        raw_index: object.get("index").and_then(|v| v.as_u64()).unwrap_or(0),
    })
}

/// 状态的中文文案（联机页状态行）。
pub fn state_label(snapshot: &TerracottaSnapshot) -> String {
    // VPN 被拒时状态多半停在待机/异常，先把这个原因说清；已连上时不让
    // 可能残留的 host_error 盖掉成功状态。
    if matches!(
        snapshot.state,
        TerracottaState::Waiting | TerracottaState::Exception | TerracottaState::Unknown
    ) {
        if snapshot.host_pending.as_deref() == Some("vpn_permission") {
            return "等待 VPN 授权…".into();
        }
        if let Some(label) = snapshot.host_error.as_deref().and_then(host_error_label) {
            return label.into();
        }
    }
    match snapshot.state {
        TerracottaState::Waiting => "待机".into(),
        TerracottaState::HostScanning => "等待对局域网开放".into(),
        TerracottaState::HostStarting => "正在创建房间".into(),
        TerracottaState::HostOk => "房间已创建".into(),
        TerracottaState::GuestConnecting => "正在连接房主".into(),
        TerracottaState::GuestStarting => match snapshot.difficulty.as_deref() {
            Some(difficulty) => {
                format!("正在建立连接（NAT 难度：{}）", difficulty_label(difficulty))
            }
            None => "正在建立连接".into(),
        },
        TerracottaState::GuestOk => "已连上".into(),
        TerracottaState::Exception => {
            format!("联机异常：{}", exception_label(snapshot.exception_type))
        }
        TerracottaState::Unknown => "状态未知".into(),
    }
}

/// Java 侧 `host_error` 附加字段的中文原因（TerracottaManager 写入）。
fn host_error_label(error: &str) -> Option<&'static str> {
    match error {
        "vpn_denied" => Some("未授予 VPN 权限，无法联机"),
        "vpn_prepare_failed" => Some("VPN 授权请求失败"),
        "vpn_establish_failed" => Some("VPN 隧道建立失败"),
        "vpn_revoked" => Some("VPN 已被系统撤销，联机已断开"),
        "invalid_room" => Some("房间号格式不对"),
        "guest_rejected" => Some("加入被拒绝（先停止当前联机再试）"),
        "init_failed" => Some("陶瓦联机初始化失败"),
        "start_failed" => Some("联机启动失败"),
        "not_attached" | "no_activity" => Some("联机组件未就绪，请重进游戏再试"),
        _ => None,
    }
}

fn difficulty_label(difficulty: &str) -> &str {
    match difficulty {
        "EASIEST" => "很容易",
        "SIMPLE" => "简单",
        "MEDIUM" => "中等",
        "TOUGH" => "困难",
        "UNKNOWN" => "未知",
        other => other,
    }
}

fn exception_label(exception_type: Option<i64>) -> &'static str {
    match exception_type {
        Some(0) => "连不上房主",
        Some(1) => "连接中断",
        Some(2) => "加入方 EasyTier 崩溃",
        Some(3) => "房主 EasyTier 崩溃",
        Some(4) => "房主游戏失联（未对局域网开放或已退出）",
        Some(5) => "脚手架协议错误",
        _ => "未知错误",
    }
}

/// 粗校验粘贴来的房间号：`U/` 开头（陶瓦邀请码）或含 `-` 的邀请码，
/// 只允许字母数字与 `/`、`-`、`_`，长度 5–64。真正的格式判定在 Java 侧
/// `startGuest` 返回值里，这里只挡明显粘错的内容。
pub fn valid_room_code(room: &str) -> bool {
    let room = room.trim();
    (5..=64).contains(&room.len())
        && (room.starts_with("U/") || room.starts_with("u/") || room.contains('-'))
        && room
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_'))
}

/// 把粘贴文本整理成房间号：去首尾空白，合法才返回。
pub fn normalize_room_code(text: &str) -> Option<String> {
    let room = text.trim();
    valid_room_code(room).then(|| room.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_host_ok_with_room_and_profiles() {
        let snap = parse_state_json(
            r#"{"index":7,"state":"host-ok","room":"U/AAAA-BBBB-CCCC-DDDD",
                "profiles":[{"machine_id":"m1","name":"房主甲","vendor":"x","kind":"HOST"},
                            {"machine_id":"m2","name":"乙","vendor":"x","kind":"GUEST"}],
                "profile_index":0}"#,
        )
        .expect("valid json");
        assert_eq!(snap.state, TerracottaState::HostOk);
        assert_eq!(snap.raw_index, 7);
        assert_eq!(snap.room.as_deref(), Some("U/AAAA-BBBB-CCCC-DDDD"));
        assert_eq!(snap.profiles.len(), 2);
        assert_eq!(snap.profiles[0].kind_label(), "房主");
        assert_eq!(snap.profiles[1].kind_label(), "成员");
        assert_eq!(state_label(&snap), "房间已创建");
    }

    #[test]
    fn parses_guest_and_exception_states() {
        let snap =
            parse_state_json(r#"{"index":3,"state":"guest-starting","difficulty":"MEDIUM"}"#)
                .expect("valid json");
        assert_eq!(state_label(&snap), "正在建立连接（NAT 难度：中等）");
        let snap = parse_state_json(r#"{"index":9,"state":"guest-ok","url":"127.0.0.1:25566"}"#)
            .expect("valid json");
        assert_eq!(snap.url.as_deref(), Some("127.0.0.1:25566"));
        assert_eq!(state_label(&snap), "已连上");
        let snap =
            parse_state_json(r#"{"index":10,"state":"exception","type":4}"#).expect("valid json");
        assert_eq!(snap.exception_type, Some(4));
        assert!(state_label(&snap).contains("房主游戏失联"));
    }

    #[test]
    fn tolerates_missing_fields_and_host_error() {
        let snap = parse_state_json(r#"{"state":"waiting","index":0}"#).expect("valid json");
        assert!(snap.state.is_waiting());
        assert_eq!(state_label(&snap), "待机");
        let snap = parse_state_json(r#"{"state":"waiting","index":0,"host_error":"vpn_denied"}"#)
            .expect("valid json");
        assert_eq!(state_label(&snap), "未授予 VPN 权限，无法联机");
        assert!(parse_state_json("not json").is_none());
        let snap = parse_state_json(r#"{"state":"something-new"}"#).expect("valid json");
        assert_eq!(snap.state, TerracottaState::Unknown);
        assert_eq!(snap.raw_index, 0);
    }

    #[test]
    fn room_code_validation() {
        assert_eq!(
            normalize_room_code("  U/AAAA-BBBB-CCCC-DDDD \n").as_deref(),
            Some("U/AAAA-BBBB-CCCC-DDDD")
        );
        assert!(valid_room_code("AAAA-BBBB-CCCC"));
        assert!(!valid_room_code("hello"));
        assert!(!valid_room_code("U/AA BB"));
        assert!(normalize_room_code("随便一段话").is_none());
    }
}
