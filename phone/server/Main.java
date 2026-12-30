package org.pixcs.server;

import android.app.Activity;
import android.content.*;
import android.net.Uri;
import android.os.*;
import android.view.Gravity;
import android.widget.*;
import java.io.*;
import java.net.*;
import java.util.*;

/** One button that starts and stops the server, and what the players have to type. */
public class Main extends Activity {
    static final int PORT = 19981; static final String SITE = "https://pixcs.joelvwebb.com";
    TextView note; Button run, admin; Handler clock = new Handler(Looper.getMainLooper()); volatile String news = "";

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b); getWindow().setStatusBarColor(0xff14161d); getWindow().setNavigationBarColor(0xff14161d);
        int gap = (int) (16 * getResources().getDisplayMetrics().density); LinearLayout all = new LinearLayout(this); all.setOrientation(LinearLayout.VERTICAL); all.setGravity(Gravity.CENTER); all.setPadding(gap * 2, gap * 3, gap * 2, gap * 3);
        TextView name = new TextView(this); name.setText("PixCS Server"); name.setTextSize(28); name.setTextColor(0xffefeadb); name.setGravity(Gravity.CENTER); all.addView(name);
        note = new TextView(this); note.setTextSize(17); note.setTextColor(0xffb9b6aa); note.setGravity(Gravity.CENTER); note.setPadding(0, gap, 0, gap); all.addView(note);
        run = new Button(this); run.setAllCaps(false); all.addView(run); run.setOnClickListener(v -> { Intent i = new Intent(this, Host.class); if (Host.now != null) stopService(i); else { Host.trouble = ""; if (Build.VERSION.SDK_INT >= 26) startForegroundService(i); else startService(i); } clock.postDelayed(this::show, 300); });
        admin = new Button(this); admin.setText("Open the admin page"); admin.setAllCaps(false); all.addView(admin); admin.setOnClickListener(v -> open("http://127.0.0.1:" + PORT + "/"));
        ScrollView roll = new ScrollView(this); roll.setFillViewport(true); roll.setBackgroundColor(0xff14161d); roll.addView(all); setContentView(roll);
        if (Build.VERSION.SDK_INT >= 33) requestPermissions(new String[] { "android.permission.POST_NOTIFICATIONS" }, 1);
        new Thread(this::updates).start();
    }
    @Override protected void onResume() { super.onResume(); show(); }
    @Override protected void onPause() { super.onPause(); clock.removeCallbacksAndMessages(null); }
    void show() {
        clock.removeCallbacksAndMessages(null); boolean on = Host.now != null; String at = home(); run.setText(on ? "Stop the server" : "Start the server"); admin.setEnabled(on);
        note.setText((on ? at == null ? "The server is running, but this phone is not on a Wi-Fi network." : "The server is running.\n\nPlayers on this network open Multiplayer, press Address and type\n" + at + ":" + PORT + "\n\nAdmin password\n" + Host.word + "\n\nKeep the phone on its charger. The screen may go dark."
            : Host.trouble.isEmpty() ? "Your phone keeps one lasting war for everybody on the same Wi-Fi. The war is kept when you stop." : Host.trouble) + "\n\nVersion " + mine() + news);
        clock.postDelayed(this::show, 2000);
    }
    void open(String to) { try { startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(to))); } catch (ActivityNotFoundException e) { Toast.makeText(this, "No browser on this phone. Open " + to, Toast.LENGTH_LONG).show(); } }
    /** The address of this phone on the home network, or on the hotspot it opens itself. */
    static String home() {
        String best = null;
        try { for (NetworkInterface n : Collections.list(NetworkInterface.getNetworkInterfaces())) if (n.isUp() && !n.isLoopback() && !n.isPointToPoint()) for (InetAddress a : Collections.list(n.getInetAddresses())) if (a instanceof Inet4Address && a.isSiteLocalAddress() && (best == null || n.getName().startsWith("wlan"))) best = a.getHostAddress(); } catch (SocketException e) { return null; }
        return best;
    }
    String mine() { try { return getPackageManager().getPackageInfo(getPackageName(), 0).versionName; } catch (android.content.pm.PackageManager.NameNotFoundException e) { return "0.0.0"; } }
    static int size(String v) { int n = 0; for (String s : v.split("\\.")) n = n * 100 + Integer.parseInt(s); return n; }
    /** Ask the website for the newest release; without an answer there is nothing to say. */
    void updates() {
        try {
            HttpURLConnection c = (HttpURLConnection) new URL(SITE + "/version.txt").openConnection(); c.setConnectTimeout(6000); c.setReadTimeout(6000);
            try (BufferedReader r = new BufferedReader(new InputStreamReader(c.getInputStream()))) { String v = r.readLine(); if (v != null && v.matches("[0-9]{1,2}\\.[0-9]{1,2}\\.[0-9]{1,2}") && size(v) > size(mine())) news = "\n\nVersion " + v + " is out. Get it at pixcs.joelvwebb.com. Games and server need the same version."; } finally { c.disconnect(); }
        } catch (IOException e) { /* no network, no news */ }
    }
}
