package org.pixcs.companion;

import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.Bundle;
import android.text.InputType;
import android.view.Gravity;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.webkit.*;
import android.widget.*;
import java.net.*;
import java.util.*;

/** Finds the game on the home network and shows the screens it serves. Everything else lives in phone/index.html. */
public class Main extends Activity {
    static final int PORT = 19980; static final String SITE = "https://pixcs.joelvwebb.com";
    WebView web; LinearLayout find; ScrollView screen; TextView note; EditText address; SharedPreferences kept; int search;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        getWindow().setStatusBarColor(0xff0a0b10); getWindow().setNavigationBarColor(0xff0a0b10);
        kept = getPreferences(MODE_PRIVATE);
        web = new WebView(this); web.setBackgroundColor(0xff14161d);
        web.getSettings().setJavaScriptEnabled(true); web.getSettings().setDomStorageEnabled(true);
        web.getSettings().setAllowFileAccess(false); web.getSettings().setAllowContentAccess(false);
        web.setWebViewClient(new WebViewClient() {
            // the game's pages have no links out, so nothing else is ever opened
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) { return true; }
            @Override public void onReceivedError(WebView v, WebResourceRequest r, WebResourceError e) { if (r.isForMainFrame()) look("The game did not answer at that address."); }
        });
        int gap = dp(16);
        find = new LinearLayout(this); find.setOrientation(LinearLayout.VERTICAL); find.setGravity(Gravity.CENTER); find.setPadding(gap * 2, gap, gap * 2, dp(48)); find.setBackgroundColor(0xff14161d);
        TextView name = new TextView(this); name.setText("PixCS Companion"); name.setTextSize(28); name.setTextColor(0xffefeadb); name.setGravity(Gravity.CENTER); find.addView(name);
        note = new TextView(this); note.setTextSize(16); note.setTextColor(0xffb9b6aa); note.setGravity(Gravity.CENTER); note.setPadding(0, gap, 0, gap); find.addView(note);
        Button again = new Button(this); again.setText("Search again"); again.setAllCaps(false); again.setOnClickListener(v -> look(null)); find.addView(again);
        address = new EditText(this); address.setHint("Or type the address"); address.setSingleLine(); address.setTextColor(Color.WHITE); address.setHintTextColor(0xff8a8d92); address.setGravity(Gravity.CENTER);
        address.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI); address.setImeOptions(EditorInfo.IME_ACTION_GO); address.setText(kept.getString("address", "")); address.setOnEditorActionListener((v, a, e) -> { typed(); return true; }); find.addView(address);
        Button go = new Button(this); go.setText("Connect"); go.setAllCaps(false); go.setOnClickListener(v -> typed()); find.addView(go);
        Button fresh = new Button(this); fresh.setText("Check for updates"); fresh.setAllCaps(false); fresh.setOnClickListener(v -> updates(true)); find.addView(fresh);
        FrameLayout all = new FrameLayout(this); all.addView(web);
        // on a tablet the form stays a comfortable width in the middle; on a phone lying down it scrolls
        ScrollView roll = new ScrollView(this); roll.setFillViewport(true); roll.setBackgroundColor(0xff14161d); FrameLayout hold = new FrameLayout(this); hold.addView(find, new FrameLayout.LayoutParams(dp(Math.min(getResources().getConfiguration().smallestScreenWidthDp, 460)), -2, Gravity.CENTER));
        TextView version = new TextView(this); version.setText("Version " + mine());
        version.setTextSize(14); version.setTextColor(0xffb9b6aa); version.setPadding(0, gap, 0, gap); hold.addView(version, new FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL)); roll.addView(hold); all.addView(roll); screen = roll; setContentView(all);
        look(null); if (b == null) updates(false);
    }
    String mine() { try { return getPackageManager().getPackageInfo(getPackageName(), 0).versionName; } catch (android.content.pm.PackageManager.NameNotFoundException e) { return "0.0.0"; } }
    static int[] parts(String v) { if (!v.matches("[0-9]{1,5}\\.[0-9]{1,5}\\.[0-9]{1,5}")) return null; String[] s = v.split("\\."); return new int[] { Integer.parseInt(s[0]), Integer.parseInt(s[1]), Integer.parseInt(s[2]) }; }
    /** Ask the website which release is the newest. Without being asked, only a newer one is worth a word. */
    void updates(boolean asked) {
        new Thread(() -> {
            String v = null; HttpURLConnection c = null;
            try { c = (HttpURLConnection) new URL(SITE + "/version.txt").openConnection(); c.setConnectTimeout(6000); c.setReadTimeout(6000); c.setUseCaches(false); if (c.getResponseCode() == 200) try (java.io.InputStream in = c.getInputStream()) { byte[] b = new byte[64]; int n = 0, k; while (n < b.length && (k = in.read(b, n, b.length - n)) > 0) n += k; v = new String(b, 0, n).trim(); } } catch (Exception e) { /* no way to the website: said below, if anyone asked */ } finally { if (c != null) c.disconnect(); }
            String s = v; int[] a = v == null ? null : parts(v), m = parts(mine()); boolean newer = a != null && m != null && (a[0] != m[0] ? a[0] > m[0] : a[1] != m[1] ? a[1] > m[1] : a[2] > m[2]);
            runOnUiThread(() -> { if (isDestroyed() || isFinishing() || !newer && !asked) return; android.app.AlertDialog.Builder d = new android.app.AlertDialog.Builder(this, android.R.style.Theme_Material_Dialog_Alert);
                if (newer) d.setTitle("A new release").setMessage("PixCS Companion " + s + " is out. You have " + mine() + ". The app and the game should have the same version.").setPositiveButton("Download", (x, y) -> { try { startActivity(new android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(SITE + "/download.html"))); } catch (android.content.ActivityNotFoundException e) { note.setText("Open " + SITE + " in a browser."); } }).setNegativeButton("Later", null).show();
                else d.setMessage(a != null ? "This is the newest release, " + mine() + "." : "The website did not answer.").setPositiveButton("OK", null).show(); });
        }).start();
    }
    int dp(int n) { return (int) (n * getResources().getDisplayMetrics().density); }
    void typed() { String s = address.getText().toString().trim(); if (s.matches("[A-Za-z0-9.-]+(:[0-9]{1,5})?")) open(s.contains(":") ? s : s + ":" + PORT); else note.setText("An address looks like 192.168.1.20"); }
    void open(String at) {
        search++; kept.edit().putString("address", at).apply(); address.setText(at);
        ((android.view.inputmethod.InputMethodManager) getSystemService(INPUT_METHOD_SERVICE)).hideSoftInputFromWindow(address.getWindowToken(), 0);
        screen.setVisibility(android.view.View.GONE); web.loadUrl("http://" + at + "/");
    }
    /** Ask the whole network for the game, six times in three seconds. `why` is what went wrong before, if anything. */
    void look(String why) {
        int me = ++search; screen.setVisibility(android.view.View.VISIBLE); String help = "Start PixCS on the computer and switch on the phone link in its Settings. Phone and computer must be on the same network.";
        note.setText((why == null ? "Looking for the game" : why) + "\n\n" + help); if (why != null) return;
        new Thread(() -> {
            String at = null;
            try (DatagramSocket s = new DatagramSocket()) {
                s.setBroadcast(true); s.setSoTimeout(500); byte[] ask = "PIXCS?".getBytes();
                Set<InetAddress> to = new LinkedHashSet<>(); to.add(InetAddress.getByName("255.255.255.255"));
                for (NetworkInterface n : Collections.list(NetworkInterface.getNetworkInterfaces())) for (InterfaceAddress a : n.getInterfaceAddresses()) if (a.getBroadcast() != null) to.add(a.getBroadcast());
                for (int i = 0; i < 6 && at == null; i++) {
                    for (InetAddress a : to) try { s.send(new DatagramPacket(ask, ask.length, a, PORT)); } catch (Exception e) { /* this way out is closed, try the others */ }
                    DatagramPacket p = new DatagramPacket(new byte[16], 16);
                    try { s.receive(p); if (new String(p.getData(), 0, p.getLength()).equals("PIXCS!")) at = p.getAddress().getHostAddress() + ":" + PORT; } catch (SocketTimeoutException e) { /* ask again */ }
                }
            } catch (Exception e) { /* no network: same answer as no game */ }
            String found = at; runOnUiThread(() -> { if (me != search || isDestroyed()) return; if (found != null) open(found); else note.setText("No game found.\n\n" + help); });
        }).start();
    }
    @Override protected void onPause() { super.onPause(); web.onPause(); }
    @Override protected void onResume() { super.onResume(); web.onResume(); }
    /** Back goes to the search screen first, then out. */
    @Override public void onBackPressed() { if (screen.getVisibility() == android.view.View.VISIBLE) super.onBackPressed(); else { web.loadUrl("about:blank"); look("Disconnected."); } }
}
