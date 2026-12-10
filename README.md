# JackPro Desktop

Aplikasi Android yang membuat **desktop environment di HP** dengan memanfaatkan
**virtual display** — teknik yang sama dengan proyek Dextop: virtual display asli
dari `DisplayManager`, shell desktop (wallpaper, jam, taskbar, launcher) lewat
`Presentation`, aplikasi diluncurkan ke display tersebut, dan input disuntikkan
via **Shizuku**.

![Platform](https://img.shields.io/badge/platform-Android%208.0%2B-blue) ![Kotlin](https://img.shields.io/badge/kotlin-1.9-orange)

## Cara kerja (arsitektur)

| Komponen | Teknik |
|---|---|
| Virtual display | `DisplayManager.createVirtualDisplay()` — layarnya di-render ke `SurfaceView` di layar HP |
| Shell desktop | `Presentation` yang ditampilkan ke display virtual: wallpaper gradient, jam, taskbar, grid launcher |
| Buka aplikasi | `ActivityOptions.setLaunchDisplayId()` (API publik) + fallback Shizuku `am start --display N` |
| Freeform/desktop mode | Shizuku: `settings put global force_desktop_mode_on_external_displays 1` + `enable_freeform_support 1` |
| Input (sentuh) | Injeksi langsung via refleksi `IInputManager.injectInputEvent` (binder Shizuku) + `MotionEvent.setDisplayId`; fallback shell `input -d N tap/swipe` |
| Mode layar luar | Shell + aplikasi pindah ke display HDMI/DisplayPort/Wireless yang terdeteksi (ala DeX) |
| Keep-alive | Foreground service (specialUse) |

## Fitur

- [x] Virtual display dengan preset resolusi/densitas (720p/900p/1080p/1440p/ikut layar HP)
- [x] Shell desktop: wallpaper gradient, jam & tanggal besar, taskbar, grid launcher 5 kolom
- [x] Taskbar: tombol launcher, back/home/recents (via injeksi), daftar app berjalan, jam
- [x] Launcher aplikasi terpasang ke display desktop (jendela bebas bila freeform aktif)
- [x] Input sentuh diteruskan ke display desktop (direct injection atau shell fallback)
- [x] Mode layar luar (HDMI/DisplayPort/Wireless display)
- [x] Workspace: simpan & muat set aplikasi yang sedang berjalan (JSON)
- [x] Quick Settings tile "JackPro Desktop" untuk mulai/stop
- [x] Layar diagnostik: daftar display + flag, status Shizuku, status injector, log freeform
- [x] CI GitHub Actions: build APK debug otomatis di setiap push/PR

## Persyaratan

1. **Android 8.0+ (API 26)**
2. **Shizuku** (WAJIB untuk input & freeform):
   - Install [Shizuku](https://shizuku.rikka.app/)
   - Start via opsi developer "Wireless debugging" (Android 11+) atau ADB/root
   - Buka JackPro Desktop → "Minta izin Shizuku"
3. Untuk mode layar luar: hubungkan HDMI/DisplayPort (USB-C hub) atau wireless display dulu

## Cara pakai

1. Install APK, buka Shizuku, start Shizuku, beri izin ke JackPro Desktop
2. Pilih resolusi (mis. 1600x900 - 160dpi), mode Layar HP
3. Tekan **MULAI SESI** → desktop muncul di pratinjau
4. Ketuk pratinjau = menyentuh desktop; tombol taskbar: ⊞ (launcher), ←, ⌂, □
5. Buka aplikasi dari grid → aplikasi tampil di display desktop
6. **Workspace** → simpan set app yang berjalan; muat kembali kapan saja

Catatan kompatibilitas (sama seperti Dextop): hasil terbaik di Samsung (DeX),
Pixel bagus, sebagian OEM membatasi freeform. Tanpa Shizuku, desktop tetap tampil
dan tombol launcher berfungsi, tapi sentuhan tidak diteruskan ke aplikasi.

## Struktur kode

```
app/src/main/kotlin/com/kerenpandi71/jackprodesktop/
├── MainActivity.kt            # UI kontrol, izin Shizuku, pratinjau + input overlay
├── DesktopSessionService.kt   # Foreground service keep-alive
├── DesktopTileService.kt      # Quick Settings tile
├── core/
│   ├── SessionState.kt        # Virtual display + shell + injector (singleton)
│   ├── AppLauncher.kt         # Daftar & launch app ke display + freeform settings
│   ├── InputInjector.kt       # Refleksi IInputManager + fallback shell `input`
│   ├── ShizukuShell.kt        # Eksekusi shell via Shizuku
│   └── WorkspaceStore.kt      # Simpan/muat workspace JSON
└── shell/
    ├── DesktopShell.kt        # Presentation: taskbar, launcher grid, jam
    └── WallpaperView.kt       # Wallpaper gradient
```

## Build

```bash
./gradlew :app:assembleDebug
```

Output: `app/build/outputs/apk/debug/app-debug.apk`

CI membangun APK otomatis (artifact `jackpro-desktop-apk`) di setiap push/PR.
