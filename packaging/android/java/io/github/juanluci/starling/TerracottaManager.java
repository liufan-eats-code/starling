/*
 * Host-side glue for the built-in Terracotta (陶瓦联机) online play, written
 * for this localized Starling build on 2026-12-19.
 * Copyright (C) 2026 the Starling zh-CN contributors.
 *
 * This program is free software: you can redistribute it and/or modify it
 * under the terms of the GNU Affero General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or (at
 * your option) any later version (AGPL-3.0-or-later). The full text is in
 * LICENSE-AGPL-3.0.txt at the repository root; see LICENSE-AGPL-NOTICE.md
 * and THIRD_PARTY_NOTICES.md for how the licences in this build fit
 * together. This program is distributed in the hope that it will be
 * useful, but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
 */
package io.github.juanluci.starling;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.net.VpnService;
import android.os.ParcelFileDescriptor;
import android.util.Log;
import java.io.IOException;
import java.lang.ref.WeakReference;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ThreadFactory;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import net.burningtnt.terracotta.TerracottaAndroidAPI;

/**
 * The Java side of built-in Terracotta online play (EasyTier over a system
 * VPN tunnel), driven from the game over JNI through the static entry points
 * below: {@link #startHost()}, {@link #startGuest(String)}, {@link #stop()},
 * {@link #stateJson()}, {@link #isInitialized()} and {@link #versionInfo()}.
 *
 * Terracotta is a process-wide singleton that can only be initialized once,
 * so it is initialized lazily on the first start, in the game process only:
 * {@link #attach(Activity)} merely remembers the activity (StarlingActivity
 * is only ever created as GameActivity in the game process; the launcher
 * runs LauncherActivity in its own process and never attaches), and nothing
 * here touches TerracottaAndroidAPI - whose class loading loads
 * libterracotta.so - until a start actually runs. On an ABI the APK carries
 * no libterracotta.so for, that first start fails into host_error instead of
 * taking the game down.
 *
 * Every Terracotta API call that can block (initialize, getState,
 * setScanning, setGuesting, setWaiting) runs on one background thread, in
 * order; setWaiting in particular can hang, so stop() never waits for it.
 * The one exception is the VpnService callback, which arrives on
 * Terracotta's own native worker thread while that thread waits up to 30
 * seconds for the tunnel: it starts TerracottaVpnService directly, never
 * through the executor, which may be busy in the very call that asked for
 * the tunnel.
 *
 * stateJson() returns the most recent getState() JSON, refreshed by a
 * 500 ms poll on the executor once initialized (the upstream guide's
 * suggested interval), so the game's render thread never blocks on it.
 * Before initialization it returns a waiting state. Two fields of our own
 * may be added to that JSON: "host_pending":"vpn_permission" while the
 * system VPN authorization page is up, and "host_error" with one of
 * vpn_denied, vpn_prepare_failed, vpn_establish_failed, vpn_revoked,
 * invalid_room, guest_rejected, init_failed, start_failed, not_attached or
 * no_activity when something on this side went wrong; the native "state"
 * field stays Terracotta's own.
 */
public final class TerracottaManager {
    private static final String TAG = "TerracottaManager";

    /** StarlingActivity's request code for the system VPN authorization page. */
    public static final int REQUEST_VPN = 4102;

    private static final long POLL_MS = 500L;
    private static final String WAITING_JSON = "{\"state\":\"waiting\",\"index\":0}";

    /** Guards activityRef, the pending start below and tun. */
    private static final Object LOCK = new Object();

    private static WeakReference<Activity> activityRef;
    private static volatile Context appContext;

    /** The single thread every blocking Terracotta call runs on, in order. */
    private static final ScheduledExecutorService EXECUTOR =
            Executors.newSingleThreadScheduledExecutor(new ThreadFactory() {
                @Override
                public Thread newThread(Runnable runnable) {
                    Thread thread = new Thread(runnable, "terracotta-manager");
                    thread.setDaemon(true);
                    return thread;
                }
            });

    private static volatile boolean initialized;
    private static final AtomicBoolean polling = new AtomicBoolean(false);
    private static volatile String versionInfo = "";
    private static volatile String cachedState = WAITING_JSON;
    private static volatile String hostError;
    private static volatile String hostPending;

    /** A start waiting for the player to answer the VPN authorization page. */
    private static boolean pendingAction;
    private static boolean pendingHost;
    private static String pendingRoom;

    /**
     * The established tunnel, held here for as long as EasyTier uses it: the
     * fd is shared with the native side, not detached, so closing this early
     * would cut the tunnel under it. Closed on stop, on revoke and when the
     * service goes away.
     */
    private static ParcelFileDescriptor tun;

    private TerracottaManager() {
    }

    /**
     * Remember the game activity (weakly) and its application context, for
     * the VPN authorization page and for initialize. Called from
     * StarlingActivity.onCreate; does not initialize Terracotta.
     */
    public static void attach(Activity activity) {
        if (activity == null) {
            return;
        }
        synchronized (LOCK) {
            activityRef = new WeakReference<Activity>(activity);
            appContext = activity.getApplicationContext();
        }
    }

    /** Open a room as host (setScanning with a fresh room code). */
    public static void startHost() {
        requestStart(true, null);
    }

    /**
     * Join the room named by an invitation code. False when the code is
     * empty, when no activity is attached, or - once Terracotta is
     * initialized and the code can be checked on the spot - when
     * parseRoomCode rejects it. Before the first initialization the code
     * cannot be parsed yet (parsing needs the native side up), so a
     * non-empty code is accepted here and checked on the executor after
     * initialize; an invalid one then surfaces as host_error
     * "invalid_room" in stateJson() and nothing is joined. True means the
     * join was accepted, not that it has connected: watch stateJson().
     */
    public static boolean startGuest(String room) {
        if (room == null) {
            return false;
        }
        String code = room.trim();
        if (code.isEmpty()) {
            return false;
        }
        if (appContext == null) {
            hostError = "not_attached";
            return false;
        }
        if (initialized) {
            try {
                if (TerracottaAndroidAPI.parseRoomCode(code) == null) {
                    hostError = "invalid_room";
                    return false;
                }
            } catch (Throwable t) {
                Log.w(TAG, "parseRoomCode failed", t);
                hostError = "invalid_room";
                return false;
            }
        }
        requestStart(false, code);
        return true;
    }

    /**
     * Stop hosting or guesting and go back to waiting. Any start still
     * waiting on the VPN authorization page is dropped (if the player then
     * grants it, nothing starts). setWaiting runs on the executor because
     * it can block; the tunnel is closed and the service stopped after it.
     * Stopping before ever starting does not initialize Terracotta.
     */
    public static void stop() {
        synchronized (LOCK) {
            pendingAction = false;
            pendingRoom = null;
        }
        hostPending = null;
        hostError = null;
        if (!initialized) {
            closeTun();
            return;
        }
        EXECUTOR.execute(new Runnable() {
            @Override
            public void run() {
                try {
                    TerracottaAndroidAPI.setWaiting();
                } catch (Throwable t) {
                    Log.e(TAG, "setWaiting failed", t);
                } finally {
                    closeTun();
                    stopVpnService();
                    refreshState();
                }
            }
        });
    }

    /**
     * The latest Terracotta state JSON (see the class comment), or a
     * waiting state before initialization. Never blocks.
     */
    public static String stateJson() {
        String state = cachedState;
        String pending = hostPending;
        String error = hostError;
        if (pending == null && error == null) {
            return state;
        }
        if (state == null || state.length() <= 2 || !state.endsWith("}")) {
            state = WAITING_JSON;
        }
        // pending and error are our own constants above, never player text,
        // so they need no JSON escaping.
        StringBuilder out = new StringBuilder(state.length() + 64);
        out.append(state, 0, state.length() - 1);
        if (pending != null) {
            out.append(",\"host_pending\":\"").append(pending).append('"');
        }
        if (error != null) {
            out.append(",\"host_error\":\"").append(error).append('"');
        }
        out.append('}');
        return out.toString();
    }

    /** Whether Terracotta has been initialized in this process. */
    public static boolean isInitialized() {
        return initialized;
    }

    /**
     * Terracotta's versions from its Metadata, as
     * "0.4.2 (EasyTier x.y.z, built <compile time in ms>)"; empty before
     * initialization.
     */
    public static String versionInfo() {
        return versionInfo;
    }

    /**
     * StarlingActivity forwards the VPN authorization page's answer here.
     * A granted start that was stashed in requestStart now runs; a refused
     * one is dropped and reported as host_error "vpn_denied".
     */
    public static void onVpnPermissionResult(boolean granted) {
        boolean had;
        boolean host;
        String room;
        synchronized (LOCK) {
            had = pendingAction;
            host = pendingHost;
            room = pendingRoom;
            pendingAction = false;
            pendingRoom = null;
        }
        hostPending = null;
        if (!had) {
            return;
        }
        if (!granted) {
            hostError = "vpn_denied";
            return;
        }
        enqueueStart(host, room);
    }

    /**
     * A start, once the VPN side is settled: ask the system first, because
     * triggering setScanning/setGuesting before the player has authorized
     * the VPN leaves the native side waiting on a tunnel that cannot be
     * established. Unauthorized, the start is stashed and the authorization
     * page shown; onVpnPermissionResult runs it if granted. A second start
     * while the page is already up replaces the stashed one without
     * showing the page again.
     */
    private static void requestStart(final boolean host, final String room) {
        hostError = null;
        Context context = appContext;
        if (context == null) {
            hostError = "not_attached";
            Log.w(TAG, "start before attach: no context");
            return;
        }
        Intent prepare;
        try {
            prepare = VpnService.prepare(context);
        } catch (Throwable t) {
            Log.e(TAG, "VpnService.prepare failed", t);
            hostError = "vpn_prepare_failed";
            return;
        }
        if (prepare == null) {
            enqueueStart(host, room);
            return;
        }
        Activity activity;
        boolean launch;
        synchronized (LOCK) {
            launch = !pendingAction;
            pendingAction = true;
            pendingHost = host;
            pendingRoom = room;
            activity = activityRef == null ? null : activityRef.get();
        }
        hostPending = "vpn_permission";
        if (activity == null || activity.isFinishing()) {
            synchronized (LOCK) {
                pendingAction = false;
                pendingRoom = null;
            }
            hostPending = null;
            hostError = "no_activity";
            return;
        }
        if (!launch) {
            return;
        }
        final Activity target = activity;
        final Intent intent = prepare;
        target.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    target.startActivityForResult(intent, REQUEST_VPN);
                } catch (Throwable t) {
                    Log.e(TAG, "showing the VPN authorization page failed", t);
                    synchronized (LOCK) {
                        pendingAction = false;
                        pendingRoom = null;
                    }
                    hostPending = null;
                    hostError = "vpn_prepare_failed";
                }
            }
        });
    }

    /** Initialize if needed, then setScanning/setGuesting, on the executor. */
    private static void enqueueStart(final boolean host, final String room) {
        EXECUTOR.execute(new Runnable() {
            @Override
            public void run() {
                try {
                    if (!ensureInitialized()) {
                        return;
                    }
                    if (host) {
                        TerracottaAndroidAPI.setScanning(null, null);
                    } else {
                        if (TerracottaAndroidAPI.parseRoomCode(room) == null) {
                            hostError = "invalid_room";
                            return;
                        }
                        if (!TerracottaAndroidAPI.setGuesting(room, null)) {
                            // Not in the waiting state, most likely: a room
                            // is already open or joining.
                            hostError = "guest_rejected";
                            return;
                        }
                    }
                    refreshState();
                } catch (Throwable t) {
                    Log.e(TAG, host ? "setScanning failed" : "setGuesting failed", t);
                    hostError = "start_failed";
                }
            }
        });
    }

    /**
     * The one initialize, on the executor. False (with host_error set) when
     * it failed - no libterracotta.so for this ABI, or the native side
     * would not start - so a later start may try again.
     */
    private static boolean ensureInitialized() {
        if (initialized) {
            return true;
        }
        Context context = appContext;
        if (context == null) {
            hostError = "not_attached";
            return false;
        }
        try {
            TerracottaAndroidAPI.Metadata metadata = TerracottaAndroidAPI.initialize(context,
                    new TerracottaAndroidAPI.VpnServiceCallback() {
                        @Override
                        public void onStartVpnService() {
                            startVpnService();
                        }
                    });
            versionInfo = metadata.getTerracottaVersion()
                    + " (EasyTier " + metadata.getEasyTierVersion()
                    + ", built " + metadata.getTerracottaCompileTime() + ")";
        } catch (IllegalStateException e) {
            // Already started: an earlier attempt got the native side up but
            // did not finish here. Carry on without the Metadata.
            Log.w(TAG, "Terracotta was already initialized", e);
        } catch (Throwable t) {
            Log.e(TAG, "Terracotta initialize failed", t);
            hostError = "init_failed";
            return false;
        }
        initialized = true;
        startPolling();
        refreshState();
        return true;
    }

    /** The 500 ms state poll, started once after initialize. */
    private static void startPolling() {
        if (!polling.compareAndSet(false, true)) {
            return;
        }
        EXECUTOR.scheduleWithFixedDelay(new Runnable() {
            @Override
            public void run() {
                refreshState();
            }
        }, POLL_MS, POLL_MS, TimeUnit.MILLISECONDS);
    }

    /** Cache the newest getState() JSON. Executor thread only. */
    private static void refreshState() {
        if (!initialized) {
            return;
        }
        try {
            String state = TerracottaAndroidAPI.getState();
            if (state != null && !state.isEmpty()) {
                cachedState = state;
            }
        } catch (Throwable t) {
            Log.w(TAG, "getState failed", t);
        }
    }

    /**
     * Terracotta's native worker thread asks for the tunnel here and waits
     * up to 30 seconds for it. Start the service at once, on this thread:
     * the executor may be blocked in the setScanning/setGuesting that led
     * here, and queueing behind it would run the 30 seconds out. If the
     * service cannot be started, reject the request so the native side
     * fails the tunnel now instead of at the timeout.
     */
    private static void startVpnService() {
        Context context = appContext;
        if (context == null) {
            rejectPending();
            return;
        }
        try {
            context.startService(new Intent(context, TerracottaVpnService.class));
        } catch (Throwable t) {
            Log.e(TAG, "starting TerracottaVpnService failed", t);
            hostError = "vpn_establish_failed";
            rejectPending();
        }
    }

    private static void rejectPending() {
        try {
            TerracottaAndroidAPI.getPendingVpnServiceRequest().reject();
        } catch (Throwable t) {
            Log.w(TAG, "rejecting the VPN request failed", t);
        }
    }

    private static void stopVpnService() {
        Context context = appContext;
        if (context == null) {
            return;
        }
        try {
            context.stopService(new Intent(context, TerracottaVpnService.class));
        } catch (Throwable t) {
            Log.w(TAG, "stopping TerracottaVpnService failed", t);
        }
    }

    /** TerracottaVpnService hands the established tunnel over to be held. */
    static void holdTun(ParcelFileDescriptor descriptor) {
        ParcelFileDescriptor previous;
        synchronized (LOCK) {
            previous = tun;
            tun = descriptor;
        }
        if (previous != null && previous != descriptor) {
            closeQuietly(previous);
        }
    }

    /** Close the held tunnel, if any. Safe to call more than once. */
    static void closeTun() {
        ParcelFileDescriptor descriptor;
        synchronized (LOCK) {
            descriptor = tun;
            tun = null;
        }
        closeQuietly(descriptor);
    }

    private static void closeQuietly(ParcelFileDescriptor descriptor) {
        if (descriptor == null) {
            return;
        }
        try {
            descriptor.close();
        } catch (IOException e) {
            Log.w(TAG, "closing the TUN descriptor failed", e);
        }
    }

    /** TerracottaVpnService could not establish the tunnel. */
    static void onVpnServiceFailed(String error) {
        hostError = error;
        closeTun();
    }

    /**
     * The system took the VPN away (the player turned it off, or another
     * VPN app took over): the tunnel is gone, so report it and put
     * Terracotta back to waiting, ready for a fresh start - which will ask
     * for authorization again through requestStart.
     */
    static void onVpnServiceRevoked() {
        hostError = "vpn_revoked";
        closeTun();
        if (!initialized) {
            return;
        }
        EXECUTOR.execute(new Runnable() {
            @Override
            public void run() {
                try {
                    TerracottaAndroidAPI.setWaiting();
                } catch (Throwable t) {
                    Log.e(TAG, "setWaiting after revoke failed", t);
                } finally {
                    refreshState();
                }
            }
        });
    }
}
