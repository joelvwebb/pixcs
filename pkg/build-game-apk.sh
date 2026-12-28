#!/bin/bash
# Builds dist/pixcs-<version>-android.apk, the whole game for tablets with a mouse and a keyboard. Signed with the companion's key, so keep that.
# "pkg/build-game-apk.sh x86_64" makes target/pixcs-test.apk for the emulator instead.
# Needs the Android NDK in ../roanoke/.toolchain/ndk and the Rust targets for Android.
set -euo pipefail
cd "$(dirname "$0")/.."
. pkg/env.sh
export JAVA_HOME="${JAVA_HOME:-$HOME/Android/jdk}"; export PATH="$JAVA_HOME/bin:$PATH"
SDK="${ANDROID_HOME:-$HOME/android-sdk}" BT="$HOME/android-sdk/build-tools/35.0.0"; JAR="$SDK/platforms/android-35/android.jar" BIN="$T/ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); IFS=. read -r a b c <<< "$V"
case "${1:-arm64}" in arm64) abi=arm64-v8a t=aarch64-linux-android OUT="dist/pixcs-$V-android.apk";; x86_64) abi=x86_64 t=x86_64-linux-android OUT=target/pixcs-test.apk;; *) echo "arm64 or x86_64"; exit 1;; esac
G=target/android; W="$G/apk-$abi"; rm -rf "$W" "$G/miniquad"; mkdir -p "$W/java" "$W/classes" "$W/lib/$abi" dist
# The same source as a library, with miniquad's Android part taught about mice. Miniquad only passes on fingers and keys, and asks for OpenGL ES 2.
python3 - vendor/miniquad "$G" "$W/java" <<'P'
import re, shutil, sys
src, g, java = sys.argv[1:]; shutil.copytree(src, f'{g}/miniquad')
def patch(path, out, *pairs):
    s = open(path).read()
    for a, b in pairs: assert s.count(a) == 1, (path, a); s = s.replace(a, b)
    open(out, 'w').write(s)
n = f'{g}/miniquad/src/native/'
patch(n + 'egl.rs', n + 'egl.rs', ('[EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE]', '[EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE]'))
patch(n + 'android/keycodes.rs', n + 'android/keycodes.rs', ('0x46 => KeyCode::Equal,', '0x45 => KeyCode::Minus, 0x4b => KeyCode::Apostrophe, 0x46 => KeyCode::Equal,'))
patch(n + 'android.rs', n + 'android.rs', ('    Pause,\n    Resume,', '    Mouse(i32, i32, f32, f32),\n    Pause,\n    Resume,'),
  ('            Message::Pause =>', '''            Message::Mouse(what, button, x, y) => { let button = match button { 1 => crate::event::MouseButton::Left, 2 => crate::event::MouseButton::Right, _ => crate::event::MouseButton::Middle };
                match what { 0 => self.event_handler.mouse_motion_event(x, y), 1 => self.event_handler.mouse_button_down_event(button, x, y), 2 => self.event_handler.mouse_button_up_event(button, x, y), _ => self.event_handler.mouse_wheel_event(x, y) } }
            Message::Pause =>'''),
  ('#[no_mangle]\nextern "C" fn Java_quad_1native_QuadNative_surfaceOnKeyDown(', '''#[no_mangle]
extern "C" fn Java_quad_1native_QuadNative_surfaceOnMouse(_: *mut ndk_sys::JNIEnv, _: ndk_sys::jobject, what: ndk_sys::jint, button: ndk_sys::jint, x: ndk_sys::jfloat, y: ndk_sys::jfloat) { send_message(Message::Mouse(what, button, x, y)) }

#[no_mangle]
extern "C" fn Java_quad_1native_QuadNative_surfaceOnKeyDown('''))
patch(f'{src}/java/QuadNative.java', f'{java}/QuadNative.java', ('    public native static void surfaceOnKeyUp', '    public native static void surfaceOnMouse(int what, int button, float x, float y);\n    public native static void surfaceOnKeyUp'))
patch(f'{src}/java/MainActivity.java', f'{java}/MainActivity.java', ('TARGET_PACKAGE_NAME', 'org.pixcs.game'), ('LIBRARY_NAME', 'pixcs'),
  ('        setOnKeyListener(this);\n', '        setOnKeyListener(this);\n        setOnGenericMotionListener(new View.OnGenericMotionListener() { @Override public boolean onGenericMotion(View v, MotionEvent e) { return mouse(e); } });\n'),
  ('    @Override\n    public boolean onTouch(View v, MotionEvent event) {\n', '''    private int held = 0;
    /** Moves, buttons and the wheel of a real mouse. A button is told when it changes, whichever kind of event brings the news. */
    private boolean mouse(MotionEvent e) {
        if (!e.isFromSource(android.view.InputDevice.SOURCE_MOUSE)) return false;
        float x = e.getX(), y = e.getY(); int a = e.getActionMasked();
        if (a == MotionEvent.ACTION_SCROLL) { QuadNative.surfaceOnMouse(3, 0, e.getAxisValue(MotionEvent.AXIS_HSCROLL), e.getAxisValue(MotionEvent.AXIS_VSCROLL)); return true; }
        QuadNative.surfaceOnMouse(0, 0, x, y);
        int now = a == MotionEvent.ACTION_UP || a == MotionEvent.ACTION_CANCEL ? 0 : e.getButtonState() & 7; if (a == MotionEvent.ACTION_DOWN && now == 0) now = 1; if (a == MotionEvent.ACTION_MOVE && now == 0) now = held;
        for (int b = 1; b < 8; b *= 2) if (((now ^ held) & b) != 0) QuadNative.surfaceOnMouse((now & b) != 0 ? 1 : 2, b, x, y);
        held = now; return true;
    }

    @Override
    public boolean onTouch(View v, MotionEvent event) {
        if (event.getToolType(0) == MotionEvent.TOOL_TYPE_MOUSE && mouse(event)) return true;
'''),
  # the right button of some mice also sends "back"; the back of a tablet is the game's Escape; a held key is one push
  ('public boolean onKey(View v, int keyCode, KeyEvent event) {', '''public boolean onKey(View v, int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN || keyCode == KeyEvent.KEYCODE_VOLUME_MUTE) return false;
        if (keyCode == KeyEvent.KEYCODE_BACK) { if (event.isFromSource(android.view.InputDevice.SOURCE_MOUSE)) return true; keyCode = KeyEvent.KEYCODE_ESCAPE; }
        if (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() > 0) return true;'''),
  ('//% MAIN_ACTIVITY_BODY', '''static native void away(boolean gone);
    @Override
    public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus && Build.VERSION.SDK_INT >= 30) { android.view.WindowInsetsController c = getWindow().getInsetsController(); c.setSystemBarsBehavior(android.view.WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE); c.hide(WindowInsets.Type.systemBars()); }
        else if (focus) getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
    }'''),
  ('super.onCreate(savedInstanceState);', '''super.onCreate(savedInstanceState);
        getWindow().addFlags(LayoutParams.FLAG_KEEP_SCREEN_ON);
        try { Door d = new Door(this); d.start(); android.system.Os.setenv("PIXCS_DOOR", d.at.getLocalPort() + " " + d.key, true); android.system.Os.setenv("XDG_DATA_HOME", getFilesDir().getPath(), true); android.system.Os.setenv("HOME", getFilesDir().getPath(), true); } catch (Exception e) { Log.e("PixCS", "no door", e); }'''),
  ('//% MAIN_ACTIVITY_ON_RESUME', 'away(false);'), ('super.onPause();', 'super.onPause();\n        away(true); android.os.SystemClock.sleep(120);      // a few frames, in which the game falls silent'),
  ('        super.onBackPressed();', '        QuadNative.surfaceOnKeyDown(KeyEvent.KEYCODE_ESCAPE); QuadNative.surfaceOnKeyUp(KeyEvent.KEYCODE_ESCAPE);'),
  ('QuadNative.activityOnDestroy();', 'QuadNative.activityOnDestroy(); System.exit(0);      // the game cannot start twice in one process'))
m = open('Cargo.toml').read(); m = re.sub(r'(?m)^(#.*|default-run.*)\n', '', m); m = re.sub(r'\[\[bin\]\]\n(?:.+\n)+', '', m); m, n = re.subn(r'\[patch.crates-io\]\n(?:.+\n)+', '', m); assert n == 1
open(f'{g}/Cargo.toml', 'w').write(m + '\n[lib]\nname = "pixcs"\npath = "../../src/main.rs"\ncrate-type = ["cdylib"]\n[patch.crates-io]\nminiquad = { path = "miniquad" }\nquad-snd = { path = "../../vendor/quad-snd" }\n[workspace]\nexclude = ["miniquad"]\n')
P
cp Cargo.lock "$G/Cargo.lock"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$BIN/aarch64-linux-android24-clang" CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$BIN/x86_64-linux-android24-clang"
# the desktop's sound library must not be offered to this linker; new devices use pages of 16 KB
unset LIBRARY_PATH; CARGO_ENCODED_RUSTFLAGS=$(printf -- '--remap-path-prefix=%s=/rust\037--remap-path-prefix=%s=/pixcs\037-Clink-arg=-Wl,-z,max-page-size=16384' "$T" "$PWD"); export CARGO_ENCODED_RUSTFLAGS
cargo build --offline --release --lib --manifest-path "$G/Cargo.toml" --target $t --target-dir "$G/build"
cp "$G/build/$t/release/libpixcs.so" "$W/lib/$abi/"
javac -nowarn -source 8 -target 8 -bootclasspath "$JAR" -d "$W/classes" "$W"/java/*.java pkg/android/Door.java 2>&1 | grep -v "^warning\|^[0-9]* warning\|^Note" || true
find "$W/classes" -name '*.class' -print0 | xargs -0 "$BT/d8" --release --min-api 24 --lib "$JAR" --output "$W"
"$BT/aapt2" compile --dir pkg/android/res -o "$W/res.zip"
"$BT/aapt2" link -I "$JAR" --manifest pkg/android/AndroidManifest.xml --min-sdk-version 24 --target-sdk-version 34 --version-name "$V" --version-code $((a * 10000 + b * 100 + c)) -o "$W/base.apk" "$W/res.zip"
(cd "$W"; zip -q -9 -r base.apk classes.dex lib); "$BT/zipalign" -f -P 16 4 "$W/base.apk" "$W/aligned.apk"
"$BT/apksigner" sign --ks phone/android/companion.jks --ks-pass file:phone/android/companion.pass --v4-signing-enabled false --out "$OUT" "$W/aligned.apk"
"$BT/apksigner" verify "$OUT"; ls -l "$OUT"
