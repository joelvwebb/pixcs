#!/bin/bash
# Builds dist/pixcs-companion-<version>.apk, the phone app, and dist/pixcs-server-<version>.apk, the server on a phone, which needs pkg/build-server.sh first. They are signed with the key in phone/android/companion.jks, which must be kept: a phone takes updates only from the same key.
set -euo pipefail
cd "$(dirname "$0")/.."
export JAVA_HOME="${JAVA_HOME:-$HOME/Android/jdk}"; export PATH="$JAVA_HOME/bin:$PATH"
SDK="${ANDROID_HOME:-$HOME/android-sdk}" BT="$HOME/android-sdk/build-tools/35.0.0"; JAR="$SDK/platforms/android-35/android.jar"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); IFS=. read -r a b c <<< "$V"
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; mkdir -p dist
KEY=phone/android/companion.jks; PASS=phone/android/companion.pass; [ -f $PASS ] || (umask 077; head -c 24 /dev/urandom | base64 | tr -d '\n' > $PASS); [ -f $KEY ] || keytool -genkeypair -keystore $KEY -storepass:file $PASS -alias pixcs -dname CN=PixCS -keyalg RSA -keysize 2048 -validity 10000 2>/dev/null
one() { # the folder of the app, the file, a program to take along
    D="$W/$(basename "$1")"; mkdir -p "$D/classes" "$D/lib/arm64-v8a"
    javac -nowarn -source 8 -target 8 -bootclasspath "$JAR:$BT/core-lambda-stubs.jar" -d "$D/classes" "$1"/*.java 2>&1 | grep -v "^warning\|^[0-9]* warning\|^Note" || true
    [ -d "$D/classes/org" ] || { echo "$1 does not compile"; exit 1; }
    find "$D/classes" -name '*.class' -print0 | xargs -0 "$BT/d8" --release --min-api 24 --lib "$JAR" --output "$D"
    "$BT/aapt2" compile --dir phone/android/res -o "$D/res.zip"
    "$BT/aapt2" link -I "$JAR" --manifest "$1/AndroidManifest.xml" --min-sdk-version 24 --target-sdk-version 34 --version-name "$V" --version-code $((a * 10000 + b * 100 + c)) -o "$D/base.apk" "$D/res.zip"
    [ -z "${3:-}" ] || install -m755 "$3" "$D/lib/arm64-v8a/libpixcs-server.so"
    (cd "$D"; zip -q -r -D base.apk classes.dex lib); "$BT/zipalign" -f 4 "$D/base.apk" "$D/aligned.apk"
    "$BT/apksigner" sign --ks $KEY --ks-pass file:$PASS --v4-signing-enabled false --out "$2" "$D/aligned.apk"
    "$BT/apksigner" verify "$2"; ls -l "$2"
}
one phone/android "dist/pixcs-companion-$V.apk"
one phone/server "dist/pixcs-server-$V.apk" target/server/aarch64-linux-android/release/pixcs-server
