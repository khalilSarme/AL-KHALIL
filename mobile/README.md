# AL KHALIL Manager (Mobile)

Native Expo/React Native app to manage the AL-KHALIL portfolio **from anywhere** (university, travel, etc.).
It works directly with the **online portfolio source of truth** on GitHub (same as the web dashboard GitHub mode).

- Reads/commits `src/data/content.json` via GitHub Contents API
- Uses your GitHub **PAT/FAT** token (stored securely on-device via Expo SecureStore)
- Uploads/deletes managed project/team images in `public/images/`
- After each commit, your existing GitHub Actions deploy workflow publishes the portfolio

> This app does **not** need your laptop or a local Expo dev server once installed as a native build (dev/preview/production). It only needs internet access to GitHub.

## Features

- Dashboard: load from GitHub, commit changes (SHA-safe), discard, export/import JSON, validation
- Projects: create/edit/delete/reorder/featured, cover upload, live/repo URLs, tags/stack/metrics/story, delete cover image option
- Team: create/edit/delete, photo upload, socials/skills, delete photo option
- Services / Testimonials / Process: full CRUD + reorder
- Site settings: brand/hero/contact/clients/marquee/stats/socials
- Settings: PAT/FAT token + repo/branch/content-path config (same model as desktop dashboard)

## Token (same as desktop dashboard)

Recommended: **Fine-grained PAT (FA)** for this repo only with **Contents: Read and write**.
Classic PAT (PA) also works (`repo` / `public_repo` scope depending on repo visibility).

Token is stored only on-device (SecureStore). Never commit tokens.

## Project setup

```bash
cd mobile
npm install
```

## Run modes (when you need them)

### 1) Expo Go / quick JS dev (needs dev machine running)
```bash
npm run start
```
Use this for fast UI iteration. Expo Go is convenient but not the "install once and use anywhere" native build.

### 2) Native Dev Build (recommended for development)
A Dev Build is a real native app installed on your device, with dev-client support.

```bash
# one-time: login to Expo/EAS
npx eas-cli login

# build and install a development native app (Android APK)
npm run build:dev:android
```
After installing the dev build APK on your phone:
```bash
npm run start:dev-client
```
You can open the installed dev build. (For day-to-day use without your laptop, use a Preview/Production build below.)

### 3) Preview build (recommended for real use away from laptop)
Preview builds are installable native apps (internal distribution) for real testing/use.

```bash
npx eas-cli login
npm run build:preview:android
```
Download/install the APK from EAS, open **AL KHALIL Manager**, add your PAT/FAT token in Settings, and manage the portfolio from anywhere.

### 4) Production build
```bash
# Android Play Store bundle (AAB)
npm run build:prod:android

# iOS (requires Apple account/EAS setup)
npm run build:prod:ios
```

## Local native compile (optional, advanced)

If you have Android Studio/Xcode locally:
```bash
npm run prebuild
npm run android   # expo run:android
npm run ios       # expo run:ios (macOS)
```

## EAS profiles (`eas.json`)

- `development`: dev client + internal APK (for native debugging)
- `preview`: internal APK (real installable app for practice/use)
- `production`: store-ready build (AAB auto-increment)

## Notes

- The app manages the **online GitHub repo content**, so portfolio updates are live after GitHub Actions deploy.
- No local laptop server is required for preview/production builds.
- If you get a GitHub SHA conflict, reload content and retry commit.
- Image delete removes the managed image file from GitHub (when selected) and removes the entry locally; commit content changes to publish.
