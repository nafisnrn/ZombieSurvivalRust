# Android release signing

A release APK must be signed with a keystore that you control. Keep the keystore and its password private. Never commit either one to the repository, place them in a public artifact, or paste them into an issue or chat.

## 1. Create one persistent release keystore

On a computer with a Java JDK installed, run:

    keytool -genkeypair -v -keystore zombie-release.keystore -alias zombie-release -keyalg RSA -keysize 2048 -validity 10000

Choose a strong keystore password. When prompted for the key password, use the same password so apksigner can use the store password. Keep a secure backup of the keystore and password. Losing them prevents signing compatible future app updates.

## 2. Add repository Actions secrets

In the GitHub repository, open **Settings → Secrets and variables → Actions**, then create these repository secrets:

- ANDROID_RELEASE_KEYSTORE_BASE64: the entire keystore file encoded as one Base64 string.
- ANDROID_RELEASE_KEYSTORE_PASSWORD: the keystore password.

To produce the Base64 value:

- Linux: base64 -w 0 zombie-release.keystore
- macOS: base64 zombie-release.keystore | tr -d '\n'

Copy the command output directly into the GitHub secret field. Do not add the keystore file to Git.

## 3. Build

Push to main, run the Android Release workflow manually, or push a version tag such as v0.1.0. The workflow fails early with a clear message when either signing secret is missing. With both secrets configured, it creates an optimized signed APK and uploads it as zombie-survival-android-release.

A version tag also creates a GitHub Release and attaches the same APK.

## Signing continuity

Use the same keystore for every future release. Replacing the keystore changes the signing identity and prevents Android from installing a new build as an update over the previous installation.
