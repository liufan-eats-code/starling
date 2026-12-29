/*
 * The VpnService for built-in Terracotta (陶瓦联机) online play, written
 * for this localized Starling build on 2026-12-19, following Terracotta's
 * Android API guide (sites/docs/android-api.md in
 * https://github.com/burningtnt/Terracotta).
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

import android.content.Intent;
import android.net.VpnService;
import android.os.ParcelFileDescriptor;
import android.util.Log;
import net.burningtnt.terracotta.TerracottaAndroidAPI;

/**
 * Establishes the TUN tunnel EasyTier needs, when Terracotta asks for one.
 * TerracottaManager starts this service from Terracotta's VPN callback; the
 * pending request is taken here and fulfilled with a Builder that only adds
 * the session name and MTU the upstream guide suggests - the virtual
 * address, DNS servers and routes are pre-configured by Terracotta on that
 * Builder and must not be changed. The established descriptor is handed to
 * TerracottaManager to hold (its fd is shared with the native side, not
 * detached) until the room stops or the VPN is revoked.
 *
 * Declared in AndroidManifest.xml with BIND_VPN_SERVICE and no
 * android:process: it must run in the game process, where the Terracotta
 * singleton and the held descriptor live. No foreground-service type: the
 * system keeps a VPN service and shows its own notification, and
 * WorkService already keeps the game process in the foreground.
 */
public final class TerracottaVpnService extends VpnService {
    private static final String TAG = "TerracottaVpnService";

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        TerracottaAndroidAPI.VpnServiceRequest request;
        try {
            request = TerracottaAndroidAPI.getPendingVpnServiceRequest();
        } catch (Throwable t) {
            // No pending request: a restart after the process was killed
            // (START_STICKY below), or the 30 seconds ran out before this
            // service got going. Nothing to establish.
            Log.w(TAG, "no pending VPN request", t);
            stopSelf();
            return START_NOT_STICKY;
        }
        Builder builder = new Builder()
                .setSession("陶瓦联机")
                .setMtu(1400);
        ParcelFileDescriptor descriptor;
        try {
            descriptor = request.startVpnService(builder);
        } catch (Throwable t) {
            // establish() returned null, usually because the player has not
            // authorized the VPN (or another VPN holds it). Reject so the
            // native side stops waiting for the tunnel at once.
            Log.e(TAG, "establishing the VPN tunnel failed", t);
            try {
                request.reject();
            } catch (Throwable rejected) {
                Log.w(TAG, "rejecting the VPN request failed", rejected);
            }
            TerracottaManager.onVpnServiceFailed("vpn_establish_failed");
            stopSelf();
            return START_NOT_STICKY;
        }
        TerracottaManager.holdTun(descriptor);
        // As the upstream guide's example: sticky, so if the system kills
        // the service it is started again - with no pending request then,
        // which the branch above turns into a clean stop. Stopping a room
        // stops this service explicitly (TerracottaManager.stop).
        return START_STICKY;
    }

    @Override
    public void onRevoke() {
        // The player turned the VPN off, or another VPN app took over.
        TerracottaManager.onVpnServiceRevoked();
        super.onRevoke();
    }

    @Override
    public void onDestroy() {
        TerracottaManager.closeTun();
        super.onDestroy();
    }
}
