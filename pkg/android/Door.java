package org.pixcs.game;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.net.wifi.WifiManager;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.SSLSocketFactory;

/** A door on this device where the game asks for what only Java can do: "tls name port" for an encrypted line, "open address" for a page, "quit". The key in front of it keeps other apps out. */
class Door extends Thread {
    final ServerSocket at;
    final String key = UUID.randomUUID().toString();
    final Activity app;

    Door(Activity a) throws java.io.IOException { app = a; at = new ServerSocket(0, 8, InetAddress.getByName("127.0.0.1")); setDaemon(true); }

    /** Without this the Wi-Fi of many devices drops the calls of other games that look for one to join. */
    WifiManager.MulticastLock ear;

    @Override public void run() {
        try { ear = ((WifiManager) app.getApplicationContext().getSystemService(android.content.Context.WIFI_SERVICE)).createMulticastLock("pixcs"); ear.acquire(); } catch (RuntimeException e) { }
        while (true) try { final Socket s = at.accept(); new Thread() { @Override public void run() { serve(s); } }.start(); } catch (java.io.IOException e) { return; } }

    static String line(InputStream in) throws java.io.IOException { StringBuilder s = new StringBuilder(); for (int b; (b = in.read()) != '\n'; ) { if (b < 0 || s.length() > 4000) throw new java.io.IOException("no line"); s.append((char) b); } return s.toString(); }
    static void say(Socket s, String what) throws java.io.IOException { s.getOutputStream().write((what.replace('\n', ' ') + "\n").getBytes(StandardCharsets.UTF_8)); }

    void serve(Socket s) {
        try {
            s.setTcpNoDelay(true); s.setSoTimeout(10000); String[] w = line(s.getInputStream()).split(" "); s.setSoTimeout(0);
            if (w.length < 2 || !w[0].equals(key)) { s.close(); return; }
            if (w[1].equals("tls") && w.length == 4) {
                SSLSocket t;
                try { t = tls(w[2], Integer.parseInt(w[3])); }
                catch (Exception e) { say(s, w[2] + " does not answer with https that this device trusts. " + e.getMessage()); s.close(); return; }
                say(s, "ok"); pour(s, t); pour(t, s); return;
            }
            if (w[1].equals("open") && w.length == 3 && w[2].startsWith("https://")) app.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(w[2])));
            else if (w[1].equals("quit")) app.runOnUiThread(new Runnable() { @Override public void run() { app.finishAndRemoveTask(); } });
            say(s, "ok"); s.close();
        } catch (Exception e) { try { s.close(); } catch (java.io.IOException f) { } }
    }

    /** An encrypted line to exactly this name: the certificate is checked, and that it belongs to the name. */
    static SSLSocket tls(String name, int port) throws java.io.IOException {
        Socket plain = new Socket(); plain.connect(new java.net.InetSocketAddress(name, port), 5000); plain.setTcpNoDelay(true); plain.setSoTimeout(8000);
        SSLSocket t = (SSLSocket) ((SSLSocketFactory) SSLSocketFactory.getDefault()).createSocket(plain, name, port, true);
        SSLParameters p = t.getSSLParameters(); p.setEndpointIdentificationAlgorithm("HTTPS"); t.setSSLParameters(p); t.startHandshake(); t.setSoTimeout(0); return t;
    }

    /** All that comes in here goes out there, until one side closes; then both do. */
    static void pour(final Socket from, final Socket to) {
        new Thread() { @Override public void run() {
            byte[] b = new byte[16384];
            try { InputStream in = from.getInputStream(); OutputStream out = to.getOutputStream(); for (int n; (n = in.read(b)) > 0; ) { out.write(b, 0, n); out.flush(); } } catch (java.io.IOException e) { }
            try { from.close(); } catch (java.io.IOException e) { } try { to.close(); } catch (java.io.IOException e) { }
        } }.start();
    }
}
