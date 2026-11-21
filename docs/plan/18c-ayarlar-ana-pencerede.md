# Adım 18c — Ayarlar ana pencerede

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 15, 11 | 1 oturum | 🟨 |

## Amaç

Ayarların ayrı bir pencere olarak açılmasına son vermek. Ayarlar ana pencerenin bir sayfası olur; ayrı `settings` WebView penceresi kaldırılır.

## Kullanıcıyla kararlaştırılanlar (2026-11-21)

- Ayarlar ayrı pencere olmayacak.
- **Gezinme dönüşür:** Ayarlar'a girince sol gezinme ayar bölümlerine dönüşür, en üstte "Geri" bulunur (Windows 11 Ayarlar gibi). İçerik tam genişlikte kalır. Üstte yatay sekmeler ve pencere üstü katman seçenekleri reddedildi.
- 19'a (çoklu hesap ve WSL) geçmeden önce bu adım ve düzen denetimi (18d) yapılır.

## Önce oku

- `docs/plan/15-ana-pencere-genel-bakis.md` devir notu (kabuk, yaşam döngüsü, yönlendirme)
- `docs/decisions.md`: ADR-034 (ayarlar penceresi), ADR-050 (statusline düzenleyicisi ve pencere boyutu), ADR-066/067 (ana pencere)
- `docs/architecture.md` §2 (pencereler, yaşam döngüsü), `docs/design-language.md` §5 (ana pencere kabuğu)
- `docs/performance-budget.md` (ana pencere JS ≤ 180 KB, bellek ≤ 180 MB)
- Kod: `app/src/pages/main/{Main.svelte,router.ts}`, `app/src/pages/settings/`, `app/src-tauri/src/{main_window.rs,settings.rs}`

## Kapsam

- **Yönlendirme:** `#settings/<bölüm>` ana pencerenin rotasıdır (`general`, `sources`, `statusline`, `notifications`, `privacy`, `about`). Geri/ileri çalışır. Bilinmeyen bölüm `general` sayılır.
- **Gezinme:** Ayarlar rotasında sol sütun "Geri" + ayar bölümlerini gösterir. "Geri", ayarlara girilmeden önceki sayfaya döner (yoksa Genel Bakış). `Ctrl+,` ayarları açar; `Ctrl+1..5` ayarlardayken de sayfalara gider.
- **Tembel yükleme:** Ayar sayfaları ve `settings.ftl` yalnızca ayarlara girilince yüklenir; ana pencerenin ilk boyaması büyümez.
- **Giriş noktaları:** `open_settings(section)` komutu, tray menüsü (Ayarlar, Hakkında, güncelleme), widget menüsü ve paneldeki bağlantılar ana pencereyi ayarlar rotasında açar. Bölüm → sekme + çapa eşlemesi (`targetFor`) frontend'de kalır.
- **Kaldırılanlar:** `settings.html`, `pages/settings/main.ts`, `Settings.svelte` kabuğu, `settings` pencere etiketi (capability dahil).
- **Dokümanlar:** ADR-073; architecture §2; design-language §5.

## Kapsam dışı

- Ayar sekmelerinin içeriğini veya düzenini değiştirmek. Kayma ve taşma düzeltmeleri **18d**'dedir.
- `tokenradar open settings` ve `tokenradar://main/settings` derin bağlantısı.
- Onboarding penceresi (ayrı pencere olarak kalır).

## Görevler

- [ ] `router.ts`: `settings` rotası, bölüm ayrıştırma, testler.
- [ ] i18n: sonradan mesaj ekleme (`extendI18n`); ayarlar kataloğu rota modülüyle gelir.
- [ ] `routes/Settings.svelte`: sekme içeriği, hata bandı, bölüm isteği (`?section=`) → sekme + çapa.
- [ ] `Main.svelte`: ayarlar gezinmesi, Geri, başlık, statusline için dolduran içerik alanı.
- [ ] Rust: `main_window` ayarlar hedefini açar; `settings.rs` pencereyi oluşturmaz; tray ve widget çağrıları.
- [ ] Eski pencerenin dosyaları, Vite girişi ve capability kaydı kaldırılır.
- [ ] Ölçüm: bundle boyutu, soğuk açılış, ayarlar açıkken bellek → `docs/perf/`.
- [ ] ADR-073 ve doküman güncellemeleri.

## Teknik notlar ve tuzaklar

- **Bundle bütçesi:** Bugün ana pencere 124,8 KB (tüm tembel sayfalarla), ayarlar girişi ≈ 57 KB. Toplam 180 KB sınırına dayanır. Aşarsa önce ayarlar mesajları dile göre ayrı yüklenir (yalnızca etkin dil). Bütçeyi büyütmek kullanıcı onayı ister.
- **Otomatik kayıt:** Statusline düzenleyicisi kapanırken taslağı yazar (`editor.flush`). Rota değişince bileşen yok edilir; yazma bu yolda da çalışmalı.
- **Mesaj çakışması:** `main.ftl` + `panel.ftl` + `settings.ftl` aynı bundle'a girer; aynı anahtar iki dosyada olmamalı (test).
- **Açık pencerede bölüm isteği:** Bölümsüz istek (tray → Ayarlar) kullanıcı zaten ayarlardaysa sekmeyi değiştirmemeli.
- `100vh` kullanan diyaloglar ana pencerede de doğru: pencere yine tam görünüm alanı.

## Kabul kriterleri

- [ ] Hiçbir yol ayrı bir ayarlar penceresi açmaz; `settings` etiketi kodda yoktur.
- [ ] Panel, tray ve widget bağlantıları doğru sekmeye ve çapaya gider (pencere kapalıyken ve açıkken).
- [ ] Geri önceki sayfaya döner; geri/ileri (Alt+←/→) sekmeler arasında çalışır.
- [ ] Statusline düzenleyicisi 900 px pencerede iki sütunla sığar; taslak rota değişiminde kaybolmaz.
- [ ] Ana pencere JS ≤ 180 KB; ilk boyamanın bundle'ı ayarlar yüzünden büyümez.

## Doğrulama

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pnpm -C app check
pnpm -C app lint
pnpm -C app test
pnpm -C app build; node scripts/check-bundle-size.mjs
pnpm dev   # tray → Ayarlar; panel → "API'ye izin ver"; Ctrl+, ; Geri
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
