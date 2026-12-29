---
name: dev-react-native
description: Activate locally when implementing or reviewing an Expo or React Native app feature in the current repository. Extends dev-ts with expo-router boundaries, release-config blast radius, simulator gates, and iOS launch-crash debugging.
extends: dev-ts
---

# dev-react-native

First read and apply [../dev-ts/SKILL.md](../dev-ts/SKILL.md). This file adds the mobile-specific contract.

## 1. Architecture & Folder Conventions

- Use Expo and expo-router conventions already present in the app. Route files stay thin; feature logic belongs in feature modules.
- `expo prebuild` generated `ios/` and `android/` output is generated code. Never hand-edit generated native projects unless the repository explicitly commits them as source and the approved plan says to edit them.
- Release configuration is a deploy-config blast-radius slice: `eas.json`, `app.config.ts`, signing, entitlements, native build settings, store metadata, and submission workflow changes.
- When changing a version, build number, bundle identifier, or release channel, search both the plain string and regex-escaped forms. Native config can duplicate the same value across JSON, TypeScript, plist, Gradle, and environment files.
- Store submission, TestFlight release, and production rollout are human-only actions. An agent may prepare evidence and commands but must not submit or release.

## 2. Implementation & Code Style

- React and TypeScript rules: [guides/react-code-style.md](../../../guides/react-code-style.md).
- Test placement: use the mobile and React Native row in [guides/testing.md](../../../guides/testing.md).
- Keep secure storage, device APIs, notifications, camera, location, and native module access behind thin adapters. Unit-test pure decisions; do not hand-mock the whole platform.
- Treat app-config evaluation as code. Cover dynamic config behavior with tests where practical.
- Do not hide a crash by broadening exception handling. Preserve the original error and report the boundary clearly.

## 3. Delivery & Verification

Minimum gates in addition to `dev-ts`:

```text
format/lint       repository commands → exit 0
unit tests        changed pure logic covered → exit 0
app-config tests  config evaluation or fixture tests → exit 0 when config changed
simulator e2e     changed flow in a clean simulator state → pass
```

A real-device check is a `[정성]` human boundary unless the project has an explicit automated device farm. Record it as a human gate; do not claim it as automated evidence.

## 4. iOS launch-crash debugging checklist

Use this when the app dies at or immediately after launch:

1. Do not trust the crash-reporting dashboard alone. Crashes in the first second can occur before the reporting SDK initializes.
2. Inspect Xcode Organizer or device `.crash` files directly. Match crash time, device, OS version, app version, and build number. Do not assume the bundle identifier; read it from the project's own config.
3. Check `DTSDKName` in the built app bundle or archive. A simulator SDK inside a device build, or the reverse, is a build configuration failure.
4. Check `UIApplicationSceneManifest` and UIScene wiring when the crash mentions scene configuration. Expo or native config changes can leave stale scene class names or storyboard references.
5. Run:

```bash
EXPO_OFFLINE=1 npx expo-doctor
```

6. Reproduce with a cold launch in Release configuration on the simulator at least three times. Kill the app fully between launches; a warm resume is not evidence.
7. If the crash happens only on device, compare Debug and Release signing, entitlements, embedded frameworks, and environment variables. Do not randomly toggle settings; change one variable per experiment.

## Human Reference

For people, not for agents to recite. Inherits the [Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html) from `dev-ts`.

- [Expo Docs](https://docs.expo.dev/)
