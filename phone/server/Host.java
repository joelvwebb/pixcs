package org.pixcs.server;

import android.app.*;
import android.content.*;
import android.net.wifi.WifiManager;
import android.os.*;
import java.io.*;

/** Keeps the server program running while the screen is off. The program is the same as on a Raspberry Pi: see pkg/build-server.sh. */
public class Host extends Service {
    static volatile java.lang.Process now; static volatile String word = "", trouble = "";      // the admin password it told, and why it stopped
    PowerManager.WakeLock awake; WifiManager.WifiLock wifi; WifiManager.MulticastLock heard;

    @Override public IBinder onBind(Intent i) { return null; }
    @Override public int onStartCommand(Intent i, int flags, int id) {
        if (i != null && "stop".equals(i.getAction())) { stopSelf(); return START_NOT_STICKY; }
        NotificationManager m = (NotificationManager) getSystemService(NOTIFICATION_SERVICE); Notification.Builder b;
        if (Build.VERSION.SDK_INT >= 26) { m.createNotificationChannel(new NotificationChannel("on", "Server is running", NotificationManager.IMPORTANCE_LOW)); b = new Notification.Builder(this, "on"); } else b = new Notification.Builder(this);
        PendingIntent open = PendingIntent.getActivity(this, 0, new Intent(this, Main.class), PendingIntent.FLAG_IMMUTABLE), stop = PendingIntent.getService(this, 1, new Intent(this, Host.class).setAction("stop"), PendingIntent.FLAG_IMMUTABLE);
        startForeground(1, b.setSmallIcon(android.R.drawable.stat_sys_upload_done).setContentTitle("PixCS server is running").setContentText("Tap for the address").setContentIntent(open).setOngoing(true).addAction(new Notification.Action.Builder(null, "Stop", stop).build()).build());
        if (now != null) return START_STICKY;
        try {
            ProcessBuilder p = new ProcessBuilder(getApplicationInfo().nativeLibraryDir + "/libpixcs-server.so").redirectErrorStream(true); p.environment().put("PIXCS_DATA", new File(getFilesDir(), "war").getPath()); java.lang.Process q = now = p.start(); trouble = "";
            awake = ((PowerManager) getSystemService(POWER_SERVICE)).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "pixcs:server"); awake.acquire();
            WifiManager w = (WifiManager) getApplicationContext().getSystemService(WIFI_SERVICE); wifi = w.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "pixcs:server"); wifi.acquire(); heard = w.createMulticastLock("pixcs:server"); heard.acquire();      // players who search for a game shout to the whole network
            new Thread(() -> {
                String last = ""; try (BufferedReader r = new BufferedReader(new InputStreamReader(q.getInputStream()))) { for (String s; (s = r.readLine()) != null; last = s) if (s.startsWith("Admin password: ")) word = s.substring(16); } catch (IOException e) { /* it has been stopped */ }
                if (now == q) { now = null; trouble = "The server stopped. " + last; stopSelf(); }
            }).start();
        } catch (IOException e) { now = null; trouble = "The server could not start: " + e.getMessage(); stopSelf(); }
        return START_STICKY;
    }
    @Override public void onDestroy() {
        java.lang.Process q = now; now = null; if (q != null) q.destroy();
        if (awake != null) awake.release(); if (wifi != null) wifi.release(); if (heard != null) heard.release();
    }
}
