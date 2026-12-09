# Rust JackPro 🗡️

Game petualangan 2D **full Rust** (tanpa aset eksternal — semua grafis digambar secara prosedural dengan [macroquad](https://macroquad.rs)), dengan update **fixed timestep 60 FPS**.

![Build](https://github.com/kerenpandi71-collab/Rust-jackpro/actions/workflows/build.yml/badge.svg)

## Cara Main

Kamu adalah kesatria biru di sebuah pulau misterius. Lewati **3 level** (peta baru tiap level): kumpulkan **12 permata** cyan sambil mengalahkan slime hijau, slime merah bermahkota, dan **slime pemanah** (ungu, menembak proyektil). Di akhir level 3, **Raja Slime** muncul — kalahkan dia untuk menang. Setiap 9 detik (makin singkat tiap level) gelombang musuh baru muncul — makin lama makin banyak!

- Setiap permata yang diambil: **+50 skor** dan memulihkan 1 HP
- Setiap musuh dikalahkan: **+10 skor** (kadang menjatuhkan hati +1 HP); Raja Slime: **+250 skor** + 3 hati
- HP habis = game over; Raja Slime dikalahkan = menang
- **Rekor skor** tersimpan otomatis dan ditampilkan di menu & HUD

## Kontrol

### Desktop

| Tombol | Aksi |
|---|---|
| `WASD` / Panah | Bergerak |
| `SPASI` / `J` | Serang (ayunan pedang) |
| `SHIFT` / `E` | Dash (cepat + kebal sesaat) |
| `P` | Jeda / lanjut |
| `R` | Restart |
| `ESC` | Kembali ke menu |

### Android (layar sentuh)

| Sentuhan | Aksi |
|---|---|
| Sentuh & seret sisi **kiri** layar | Virtual joystick untuk bergerak |
| Ketuk sisi **kanan** layar | Serang |
| Ketuk sisi **kanan** layar | Serang |
| Ketuk layar | Mulai / main lagi / lanjut dari jeda |

## Fitur

- ✅ Full Rust (macroquad), nol aset eksternal — binary hasil build hanya ~1.1 MB
- ✅ **Fixed timestep 60 FPS** — logika game selalu deterministik di setiap frame
- ✅ **3 level dengan peta baru** + boss fight **Raja Slime** (proyektil kipas & cincin, HP bar besar)
- ✅ 4 jenis musuh: slime biasa, **slime pemanah** (menembak & menjaga jarak), slime elite bermahkota, dan boss
- ✅ Peta dunia ter-prosedural (rumput, pohon, batu, air yang beranimasi) dengan seed acak tiap main
- ✅ AI musuh: mengejar pemain, wander saat jauh, knockback saat dipukul
- ✅ Sistem combat: ayunan pedang dengan arc, dash, invulnerability frames
- ✅ **Pickup hati** dari musuh yang dikalahkan, **high score persisten**, **mode jeda (P)**
- ✅ Partikel, screen shake, HUD (hati HP, skor, rekor, level, cooldown dash, minimap real-time, HP bar boss), counter FPS

## Menjalankan

Butuh [Rust](https://rustup.rs) terinstall:

```bash
cargo run --release
```

## Android 🤖

Game ini bisa di-build ke **APK Android (arm64)**:

**Cara cepat** — unduh dari CI: buka tab **[Actions → Build](https://github.com/kerenpandi71-collab/Rust-jackpro/actions/workflows/build.yml)** → pilih run terbaru → unduh artifact **`rust-jackpro-android`** → install `rust-jackpro.apk` di HP Android (perlu mengizinkan "install dari sumber tidak dikenal").

**Build lokal** (butuh [Android SDK + NDK](https://developer.android.com/studio)):

```bash
cargo install --locked cargo-apk
rustup target add aarch64-linux-android
cargo apk build --release --target aarch64-linux-android --lib
# hasil: target/aarch64-linux-android/release/apk/rust-jackpro.apk
cargo apk run    # install + jalankan di HP yang terhubung via adb
```

> Catatan: APK hasil CI ditandatangani dengan **keystore dev self-signed** (di-generate otomatis setiap run CI) — cukup untuk sideload dan testing, bukan untuk upload ke Google Play. Untuk rilis resmi, buat keystore production sendiri.

## Build GitHub Actions

Repo ini punya workflow CI (`.github/workflows/build.yml`) yang otomatis melakukan `cargo check` + `cargo build --release` di **Linux, Windows, macOS**, plus **APK Android (arm64)** pada setiap push/PR, lalu mengunggah semuanya sebagai artifact. Binary bisa diunduh dari tab **Actions → Build → Artifacts**.

## Struktur Kode

```
src/
├── main.rs    # Entry desktop yang memanggil lib.rs
├── game.rs    # Logika inti: level, skor, gelombang musuh, permata, proyektil, pickup, partikel, kamera
├── player.rs  # Kesatria: gerak, dash, serangan pedang, rendering prosedural
├── enemy.rs   # Slime (biasa, pemanah, elite) & Raja Slime: AI kejar/wander, tembak, knockback, HP
├── input.rs   # Input keyboard + touch (virtual joystick)
├── lib.rs     # Entry Android (cdylib) + game loop + state (menu, main, jeda, menang/kalah) + rekor skor
├── world.rs   # Peta tile 48x32 ter-prosedural + collision detection
└── hud.rs     # HUD: hati, skor, rekor, level, HP bar boss, minimap, joystick overlay, layar menang/kalah
```
