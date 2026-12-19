//! 内置陶瓦联机（AGPL-3.0-or-later）的 JNI 桥：调 Java 侧
//! `io.github.juanluci.starling.TerracottaManager` 的静态方法。
//!
//! 为什么放在这里而不是 `terracotta.rs`：状态层在 `horizon-client-lib`
//! （`#![forbid(unsafe_code)]`、不依赖 `jni`、拿不到 activity），本文件在
//! 游戏 crate（安卓目标才编译，unsafe 允许），经 `crate::android::with_activity`
//! 拿到 NativeActivity 的 activity 与 VM，并把函数指针注册给状态层
//! （`horizon_client::terracotta::register_backend`）。与
//! `ha_launcher/platform.rs` 的区别：那边调的都是 `android/*` 系统类、
//! `find_class` 就够；自有 Java 类在 app 的 classloader 里，原生线程的
//! boot classloader 找不到，必须经 `activity.getClassLoader().loadClass(...)`
//! 拿 `JClass` 并以 `GlobalRef` 缓存，之后用 `call_static_method` 的
//! `JClass` 重载调用。这是本移植最需要真机验证的一环。
//!
//! 异常纪律同 platform.rs：调用失败立即 `?` 往外抛，`with_activity` 统一
//! `exception_clear` + 记录，绝不让 Java 异常挂着穿回原生层（SIGABRT 坑）。
use horizon_client::terracotta::TerracottaBackend;
use jni::objects::{GlobalRef, JClass, JObject, JString, JValue};
use std::sync::{Mutex, OnceLock};

/// `TerracottaManager` 的类对象缓存（进程级，classloader 加载一次）。
static MANAGER_CLASS: Mutex<Option<GlobalRef>> = Mutex::new(None);
/// stateJson 轮询失败只记一次日志，避免 500ms 一条刷屏。
static STATE_JSON_WARNED: OnceLock<()> = OnceLock::new();

/// 把本桥注册给状态层（`mobile_init` 里调，注册只生效一次）。
pub(super) fn register() {
    horizon_client::terracotta::register_backend(TerracottaBackend {
        start_host,
        start_guest,
        stop,
        state_json,
        version_info,
    });
}

fn start_host() {
    if call_void("startHost", "()V").is_none() {
        log::warn!("Terracotta: startHost 调用失败（类未加载或 Java 侧抛异常）");
    }
}

fn start_guest(room: &str) -> bool {
    let ok = with_manager(|env, class| {
        let room = JObject::from(env.new_string(room)?);
        env.call_static_method(
            class,
            "startGuest",
            "(Ljava/lang/String;)Z",
            &[JValue::Object(&room)],
        )?
        .z()
    })
    .unwrap_or(false);
    if !ok {
        log::warn!("Terracotta: startGuest 返回 false（房间号格式或状态不对）");
    }
    ok
}

fn stop() {
    if call_void("stop", "()V").is_none() {
        log::warn!("Terracotta: stop 调用失败（类未加载或 Java 侧抛异常）");
    }
}

fn state_json() -> Option<String> {
    let json = call_string("stateJson");
    if json.is_none() {
        STATE_JSON_WARNED.get_or_init(|| {
            log::warn!("Terracotta: stateJson 调用失败，联机页将停在待机（只记一次）");
        });
    }
    json
}

fn version_info() -> Option<String> {
    call_string("versionInfo")
}

fn call_void(name: &str, sig: &str) -> Option<()> {
    with_manager(|env, class| {
        env.call_static_method(class, name, sig, &[])?;
        Ok(())
    })
}

fn call_string(name: &str) -> Option<String> {
    with_manager(|env, class| {
        let value = env
            .call_static_method(class, name, "()Ljava/lang/String;", &[])?
            .l()?;
        if value.is_null() {
            return Ok(String::new());
        }
        let value = JString::from(value);
        Ok(env.get_string(&value)?.into())
    })
    .filter(|text| !text.is_empty())
}

/// 在当前线程 attach VM、拿到 `TerracottaManager` 的 `JClass` 后执行 `f`。
/// 轮询线程与游戏线程都走这里（`with_activity` 的 APP 是进程级全局，
/// 不是 thread_local）。
fn with_manager<R>(
    f: impl FnOnce(&mut jni::JNIEnv<'_>, JClass<'_>) -> jni::errors::Result<R>,
) -> Option<R> {
    crate::android::with_activity(|env, activity| {
        env.with_local_frame(16, |env| {
            let class = manager_class(env, activity)?;
            f(env, class)
        })
    })
}

/// 经 activity 的 classloader 加载 `TerracottaManager` 并缓存 GlobalRef；
/// 每次返回一个新的 local ref 包装的 `JClass`（在调用方的 local frame 里）。
fn manager_class<'local>(
    env: &mut jni::JNIEnv<'local>,
    activity: &JObject<'_>,
) -> jni::errors::Result<JClass<'local>> {
    let mut cache = MANAGER_CLASS.lock().unwrap_or_else(|e| e.into_inner());
    if cache.is_none() {
        let loader = env
            .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
            .l()?;
        let name = JObject::from(env.new_string("io.github.juanluci.starling.TerracottaManager")?);
        let class = env
            .call_method(
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&name)],
            )?
            .l()?;
        *cache = Some(env.new_global_ref(&class)?);
        log::info!("Terracotta: TerracottaManager 类已加载");
    }
    let class = cache.as_ref().expect("just loaded or already cached");
    // SAFETY: 缓存的是 GlobalRef，进程内一直有效；这里只是借它的指针包装
    // 成 JClass 供 call_static_method 用，不删除、不持有（同 platform.rs
    // 包装 activity 全局引用的做法）。local frame 弹出也不会动 GlobalRef。
    Ok(JClass::from(unsafe {
        JObject::from_raw(class.as_obj().as_raw())
    }))
}
