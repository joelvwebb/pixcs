#!/bin/bash
# Builds dist/pixcs-companion-<version>.apk, the phone app. It is signed with the key in phone/android/companion.jks, which must be kept: a phone takes updates only from the same key.
set -euo pipefail
cd "$(dirname "$0")/.."
export JAVA_HOME="${JAVA_HOME:-$HOME/Android/jdk}"; export PATH="$JAVA_HOME/bin:$PATH"
SDK="${ANDROID_HOME:-$HOME/android-sdk}" BT="$HOME/android-sdk/build-tools/35.0.0"; JAR="$SDK/platforms/android-35/android.jar"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1); IFS=. read -r a b c <<< "$V"
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT; mkdir -p "$W/classes" dist
javac -nowarn -source 8 -target 8 -bootclasspath "$JAR:$BT/core-lambda-stubs.jar" -d "$W/classes" phone/android/Main.java 2>&1 | grep -v "^warning\|^[0-9]* warning\|^Note" || true
find "$W/classes" -name '*.class' -print0 | xargs -0 "$BT/d8" --release --min-api 24 --lib "$JAR" --output "$W"
"$BT/aapt2" compile --dir phone/android/res -o "$W/res.zip"
"$BT/aapt2" link -I "$JAR" --manifest phone/android/AndroidManifest.xml --min-sdk-version 24 --target-sdk-version 34 --version-name "$V" --version-code $((a * 10000 + b * 100 + c)) -o "$W/base.apk" "$W/res.zip"
(cd "$W"; zip -q base.apk classes.dex); "$BT/zipalign" -f 4 "$W/base.apk" "$W/aligned.apk"
KEY=phone/android/companion.jks; PASS=phone/android/companion.pass; [ -f $PASS ] || (umask 077; head -c 24 /dev/urandom | base64 | tr -d '\n' > $PASS); [ -f $KEY ] || keytool -genkeypair -keystore $KEY -storepass:file $PASS -alias pixcs -dname CN=PixCS -keyalg RSA -keysize 2048 -validity 10000 2>/dev/null
"$BT/apksigner" sign --ks $KEY --ks-pass file:$PASS --v4-signing-enabled false --out "dist/pixcs-companion-$V.apk" "$W/aligned.apk"
"$BT/apksigner" verify "dist/pixcs-companion-$V.apk"; ls -l "dist/pixcs-companion-$V.apk"
