# GTA JackPro City

Game open-world 2D top-down gaya GTA, dibuat 100% Rust dengan macroquad, fixed timestep 60 FPS.
Jalan-jalan di kota, curi mobil, selesaikan misi kurir, kumpulkan uang, dan lolos dari polisi.

![Rust](https://img.shields.io/badge/rust-1.75%2B-orange) ![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-blue)

## Fitur

- **Kota prosedural**: jalan raya dengan lajur dua arah, trotoar, gedung, taman, dan plaza pusat kota
- **Mobil bisa dipinjem**: sedan, sport, taksi, dan mobil polisi — masuk/keluar dengan satu tombol
- **Traffic AI**: mobil lalu lintas berjalan di lajur kanan, berhenti kalau ada halangan, belok di persimpangan
- **Pejalan kaki**: jalan santai, panik & kabur saat ada tembakan
- **Sistem wanted 5 bintang**: nembak, tabrak lari, curi mobil, dan habisi polisi menaikkan level buronan
- **Polisi**: mobil patroli mengejar & menembak, polisi jalan kaki muncul di wanted 3+
- **Misi kurir**: ambil paket (marker kuning) lalu antar (marker cyan) untuk hadiah uang
- **Pickup**: uang, kesehatan, dan amunisi tersebar di kota
- **Ledakan**: mobil punya HP; nembak sampai meledak merusak sekitar
- **HUD lengkap**: minimap, bintang wanted, uang, HP, amunisi, FPS
- **Kontrol sentuh**: joystick virtual + tombol TEMBAK / MASUK-TURUN untuk Android
- **Rekor uang tersimpan** otomatis

## Kontrol Desktop

| Tombol | Aksi |
|---|---|
| WASD / Panah | Gerak relatif kamera / Ngemudi (gas-rem-belok) |
| SPASI / J | Tembak / Rem tangan (di mobil) |
| E | Masuk / Keluar mobil |
| SHIFT | Lari |
| P | Jeda |
| R | Restart |
| ESC | Menu |

## Kamera

Third-person chase cam: kamera mengikuti dan berputar mengikuti arah pemain / mobil
(ala GTA 3), dengan look-ahead saat ngebut dan zoom-out halus di kecepatan tinggi.
Minimap tetap utara ke atas.

## Kontrol Android (twin-stick, ala gamepad)

- **Stick kiri** (separuh kiri layar): gerak relatif kamera saat jalan kaki, gas-rem-belok saat nyetir
- **Stick kanan** (kanan atas layar): bidik arah + auto tembak sambil tetap jalan (twin-stick)
- Tombol **TEMBAK** (kanan bawah): tembak ke arah hadap / rem tangan di mobil
- Tombol **MASUK**/**TURUN**: ambil atau tinggalkan mobil
- Tombol **II** pojok kanan atas: jeda

## Struktur Kode

```
src/
├── main.rs      # entry desktop
├── lib.rs       # entry Android + game loop + state (Title/Playing/Paused/Wasted)
├── game.rs      # orkestrasi: wanted system, misi, peluru, ledakan, spawn/despawn
├── world.rs     # generator kota prosedural + collision + render ter-cull
├── vehicle.rs   # fisika ngemudi + AI traffic + mobil polisi
├── ped.rs       # pejalan kaki (jalan & kabur)
├── cop.rs       # polisi jalan kaki
├── player.rs    # pemain jalan kaki / di mobil
├── input.rs     # keyboard + sentuh (joystick & tombol)
└── hud.rs       # HUD, minimap, judul, jeda, WASTED
```

## Build Desktop

```bash
cargo run --release
```

## Build Android (APK)

Menggunakan `cargo-quad-apk` (glue resmi macroquad). Nama crate **wajib** `rustjackpro`
tanpa hyphen karena glue Java memanggil `loadLibrary("rustjackpro")`.

```bash
docker run --rm -v "$PWD":/root/src --workdir /root/src notfl3/cargo-apk \
  cargo quad-apk build --release
```

Output APK: `target/android/artifacts/apk/arm64/release/apk.apk`
(lib di dalam APK: `lib/arm64-v8a/librustjackpro.so`).

Metadata Android ada di `Cargo.toml` bagian `[package.metadata.android]`
(paket `com.kerenpandi71.rustjackpro`, `android:exported` wajib untuk targetSdk 31+).

## CI

`.github/workflows/build.yml` membangun APK Android (arm64) di setiap push ke PR,
dengan artifact `rust-jackpro-android` yang bisa diunduh dan langsung dipasang.
