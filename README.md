# BARAKUDA — Simulator Fisika 3D Desktop (Rust)

**BARAKUDA** adalah aplikasi desktop simulasi fisika 3D interaktif yang dibangun menggunakan **Rust**, dengan tampilan bergaya **Neo-Brutalism** (warna cerah kontras tinggi, tipografi tegas, garis tepi hitam pekat, dan hard drop shadow tanpa blur).
dibuat 100% pakai gemini helium 3

---

## Teknologi Utama

- **Bahasa**: Rust (edisi 2021)
- **Rendering 3D**: `three-d` (OpenGL lintas platform, pencahayaan PBR, shadow map)
- **Antarmuka Desktop (UI)**: `egui` (terintegrasi via `three-d` `egui-gui`) dengan tema kustom Neo-Brutalism
- **Engine Fisika**: `rapier3d` + lapisan arsitektur plugin `PhysicsModule` yang dapat diperluas
- **Konfigurasi**: `serde` + `serde_json` (skema JSON berversi)
- **Dialog File Native**: `rfd` (Simpan / Buka file `.json`)

---

## Fitur Utama

### 1. Scene 3D Interaktif
- Bentuk objek: **Bola (Sphere)**, **Balok (Box)**, **Silinder (Cylinder)**, dan **Kapsul (Capsule)**.
- **Orbit Camera**, **Zoom**, dan **Pan** yang halus + tombol preset sudut pandang (**Iso**, **Depan**, **Samping**, **Atas**, **Reset**).
- **Grid lantai**, **Sumbu koordinat (X/Y/Z)**, pencahayaan terarah, serta **bayangan (shadow map)**.
- Overlay diagnostik opsional: **vektor kecepatan**, **vektor gaya total**, dan **jejak lintasan (trail)**.
- Pilihan tema viewport: **Studio Terang**, **Biru Blueprint**, dan **Karbon Gelap**.

### 2. Engine Fisika & Kontrol Simulasi
- Kontrol **Play**, **Pause**, **Step** (1 frame fisika), **Reset**, dan **Kecepatan Waktu (`0.05x` – `5.0x`)**.
- Simulasi rigid body 3D konsisten menggunakan *fixed timestep accumulator* dan *sub-stepping*:
  - Gravitasi lingkungan (`gx, gy, gz`) + preset Bumi, Bulan, Mars, Jupiter, Luar Angkasa (0g)
  - Massa, kecepatan linear & sudut, percepatan terukur, gaya kontinu, dan impuls sesaat
  - Tumbukan (restitusi / kelentingan) dan gesekan
  - Perhitungan real-time: **Momentum (`p = m · v`)**, **Energi Kinetik (`½ m v²`)**, **Energi Potensial (`m g h`)**, dan **Energi Mekanik Total**

### 3. Arsitektur Modul/Plugin Fisika (`src/physics/modules/`)
**Sudah Diimplementasikan:**
- **Hambatan Udara / Drag (`drag.rs`)**: `F_d = -½ · ρ · C_d · A · |v| · v`
- **Gravitasi Antar-Benda / N-Body (`nbody.rs`)**: `F = G · (m₁ · m₂) / (r² + ε²)`

**Rencana Lanjutan (Belum Diimplementasikan):**
- Elektromagnetisme (Coulomb / Lorentz)
- Fluida & Apung (SPH / Archimedes)
- Pegas & Sendi (Hooke / Joints)
- Termodinamika Dasar

### 4. Kustomisasi & Skenario Preset
- Tambah, duplikat, edit, dan hapus objek.
- Edit nama, bentuk, jenis benda (Dinamis/Statis), ukuran, posisi, rotasi, massa, kecepatan, gaya kontinu, warna, gesekan, dan restitusi.
- Simpan dan buka konfigurasi simulasi dalam format JSON.
- 5 skenario bawaan:
  1. **Tumbukan & Pantulan**
  2. **Kekekalan Momentum**
  3. **Orbit N-Body (0g)**
  4. **Jatuh Bebas + Drag**
  5. **Area Kosong**

---

## Kontrol Keyboard & Mouse

| Input | Aksi |
|---|---|
| `Drag Kiri` (di area 3D) | Orbit kamera |
| `Drag Kanan` / `Shift + Drag Kiri` / `Drag Tengah` | Pan kamera |
| `Scroll Mouse` | Zoom in / out |
| `Space` | Play / Pause simulasi |
| `R` | Reset simulasi ke kondisi awal |
| `G` | Tampilkan / sembunyikan grid |
| `Delete` | Hapus objek yang dipilih |

---

## Cara Membangun & Menjalankan di Visual Studio Code

1. Buka folder proyek `d:\Programs\Antigravity Projects\Project barakuda` di VS Code.
2. Instal ekstensi yang direkomendasikan (`.vscode/extensions.json`), khususnya **rust-analyzer**.
3. Jalankan melalui terminal atau menu **Terminal → Run Task**:
   - Build Debug: `cargo build`
   - Jalankan Debug: `cargo run`
   - Jalankan Release (lebih cepat): `cargo run --release`
   - Jalankan Unit Test: `cargo test`

---

## Struktur Proyek

```text
src/
├── main.rs                 # Entry point, window OpenGL, render loop
├── app.rs                  # State utama BARAKUDA & integrasi UI/Fisika/Render
├── config.rs               # Skema konfigurasi JSON, preset skenario, save/load
├── physics/
│   ├── mod.rs              # PhysicsEngine (rapier3d), telemetry, fixed timestep
│   └── modules/
│       ├── mod.rs          # Trait PhysicsModule & ModuleRegistry
│       ├── drag.rs         # Modul hambatan udara kuadratik
│       ├── nbody.rs        # Modul gravitasi antar-benda (N-Body)
│       └── planned.rs      # Daftar jujur modul fisika yang belum diimplementasikan
├── render/
│   ├── mod.rs              # Mesh 3D, grid, sumbu, vektor, trail, shadow map
│   └── camera.rs           # Orbit/pan/zoom camera & preset sudut pandang
└── ui/
    ├── mod.rs              # Tema & komponen Neo-Brutalism
    ├── top_bar.rs          # Kontrol Play/Pause/Step/Reset, time scale, Save/Open
    ├── left_panel.rs       # Hierarchy objek, quick-add, tab modul fisika
    ├── right_panel.rs      # Inspector objek & lingkungan + telemetri real-time
    └── hud.rs              # HUD status & preset kamera di sudut viewport
```

---

## Status Lisensi & Aset

Seluruh kode ditulis secara orisinal untuk proyek **BARAKUDA**. Tidak ada aset berlisensi pihak ketiga yang disalin secara tidak sah.
