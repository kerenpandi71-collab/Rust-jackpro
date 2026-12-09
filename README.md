# GTA JackPro City

Game open-world 2D top-down gaya GTA, dibuat 100% Rust dengan macroquad, fixed timestep 60 FPS.
Jalan-jalan di kota, curi mobil, selesaikan misi kurir, kumpulkan uang, dan lolos dari polisi.

![Rust](https://img.shields.io/badge/rust-1.75%2B-orange) ![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-blue)

## Fitur

- **Kota prosedural**: jalan raya dengan lajur dua arah, trotoar, gedung, taman, dan plaza pusat kota
- **8 kendaraan**: sedan, sport, taksi, polisi, motor, van, truk, ambulance — tiap kendaraan punya ukuran, kecepatan, dan nyetelan sendiri
- **4 senjata**: Pistol, SMG, Shotgun (5 pellet sebar), Rifle — amunisi terpisah per senjata
- **Toko di plaza kota**: Gun Shop (senjata/armor/HP), Pay'n'Spray ($200 hapus wanted + perbaiki mobil), Rumah Sakit (heal $100)
- **Traffic AI**: mobil lalu lintas berjalan di lajur kanan, berhenti kalau ada halangan, belok di persimpangan
- **Pejalan kaki & geng**: warga jalan santai dan panik saat ada tembakan; anggota geng mengejar & menembak kalau dekat
- **Sistem wanted 5 bintang**: nembak, tabrak lari, curi mobil, dan habisi polisi menaikkan level buronan
- **Polisi**: mobil patroli mengejar & menembak, polisi jalan kaki muncul di wanted 3+
- **4 jenis misi bergantian otomatis**:
  - **Kurir**: ambil paket (kuning) → antar (cyan), hadiah $350+
  - **Taxi**: jemput penumpang dengan mobil → antar, hadiah sesuai jarak
  - **Hitman**: buru & habisi target berlingkar merah, +$800
  - **Rampage**: habisi 8 geng dalam 40 detik, +$1000
- **Armor**: menyerap 70% damage sebelum HP
- **Ledakan**: mobil punya HP; nembak sampai meledak merusak sekitar
- **Siklus siang-malam**: langit gelap, jendela gedung menyala, lampu sorot mobil
- **HUD lengkap**: minimap + blip toko/misi, bintang wanted, uang, HP, armor, senjata+amunisi, panel belanja, FPS
- **Kontrol sentuh twin-stick**: joystick kiri gerak, stick kanan bidik+tembak, tombol TEMBAK/MASUK/TURUN/GANTI senjata
- **Rekor uang tersimpan** otomatis

## Kontrol Desktop

| Tombol | Aksi |
|---|---|
| WASD / Panah | Gerak relatif kamera / Ngemudi (gas-rem-belok) |
| SPASI / J | Tembak / Rem tangan (di mobil) |
| 1-4 | Pilih senjata (Pistol/SMG/Shotgun/Rifle) |
| 1-6 (di toko) | Beli barang |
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
├── game.rs      # orkestrasi: misi, toko, wanted system, peluru, ledakan, spawn
├── world.rs     # generator kota prosedural + collision + render ter-cull
├── vehicle.rs   # fisika ngemudi 8 kendaraan + AI traffic + mobil polisi
├── weapons.rs   # tabel senjata (damage, rate, spread, harga)
├── ped.rs       # pejalan kaki, geng, target hitman
├── cop.rs       # polisi jalan kaki
├── player.rs    # pemain: HP, armor, senjata, uang
├── input.rs     # keyboard + sentuh (joystick, tombol, baris toko)
└── hud.rs       # HUD, minimap, panel toko, judul, jeda, WASTED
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
