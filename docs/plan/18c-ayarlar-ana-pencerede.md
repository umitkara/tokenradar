# Adım 18c — Ayarlar ana pencerede

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 15, 11 | 1 oturum | ✅ (2026-11-21) |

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

- [x] `router.ts`: `settings` rotası, bölüm ayrıştırma, testler.
- [x] i18n: sonradan mesaj ekleme (`extendI18n`); ayarlar kataloğu rota modülüyle gelir.
- [x] `routes/Settings.svelte`: sekme içeriği, hata bandı, bölüm isteği (`?section=`) → sekme + çapa.
- [x] `Main.svelte`: ayarlar gezinmesi, Geri, başlık, statusline için dolduran içerik alanı.
- [x] Rust: `main_window` ayarlar hedefini açar; `settings.rs` pencereyi oluşturmaz; tray ve widget çağrıları.
- [x] Eski pencerenin dosyaları, Vite girişi ve capability kaydı kaldırılır.
- [x] Ölçüm: bundle boyutu, soğuk açılış, ayarlar açıkken bellek → `docs/perf/`.
- [x] ADR-073 ve doküman güncellemeleri.

## Teknik notlar ve tuzaklar

- **Bundle bütçesi:** Bugün ana pencere 124,8 KB (tüm tembel sayfalarla), ayarlar girişi ≈ 57 KB. Toplam 180 KB sınırına dayanır. Aşarsa önce ayarlar mesajları dile göre ayrı yüklenir (yalnızca etkin dil). Bütçeyi büyütmek kullanıcı onayı ister.
- **Otomatik kayıt:** Statusline düzenleyicisi kapanırken taslağı yazar (`editor.flush`). Rota değişince bileşen yok edilir; yazma bu yolda da çalışmalı.
- **Mesaj çakışması:** `main.ftl` + `panel.ftl` + `settings.ftl` aynı bundle'a girer; aynı anahtar iki dosyada olmamalı (test).
- **Açık pencerede bölüm isteği:** Bölümsüz istek (tray → Ayarlar) kullanıcı zaten ayarlardaysa sekmeyi değiştirmemeli.
- `100vh` kullanan diyaloglar ana pencerede de doğru: pencere yine tam görünüm alanı.

## Kabul kriterleri

- [x] Hiçbir yol ayrı bir ayarlar penceresi açmaz; `settings` etiketi kodda yoktur.
- [x] Panel, tray ve widget bağlantıları doğru sekmeye ve çapaya gider (pencere kapalıyken ve açıkken). (Komut yolu canlı denendi; tray ve widget menüleri elle denenmedi.)
- [x] Geri önceki sayfaya döner; geri/ileri (Alt+←/→) sekmeler arasında çalışır.
- [x] Statusline düzenleyicisi 900 px pencerede iki sütunla sığar; taslak rota değişiminde kaybolmaz.
- [x] Ana pencere JS ≤ 180 KB; ilk boyamanın bundle'ı ayarlar yüzünden büyümez.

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

**Tarih:** 2026-11-21 · **Karar:** ADR-073 · **Ölçüm:** `docs/perf/2026-11-21-settings-in-main.md`

### Yapılanlar
- **Yönlendirme:** `router.ts` `settings` rotasını tanır (`#settings/<bölüm>`, `#settings?section=<ad>`). Bölüm adları `pages/settings/tabs.ts`'te; kabuk bunları ayar sayfalarını yüklemeden listeler.
- **Kabuk (`Main.svelte`):** Ayarlar sayfasındayken sol sütun "Geri" + "Ayarlar" etiketi + altı bölüm. Geri, gelinen sayfaya (parametre ve filtreleriyle) döner. `Ctrl+,` ayarları açar. Alttaki Ayarlar öğesi artık bir bağlantıdır.
- **`routes/Settings.svelte`:** bölüm içeriği, hata bandı, bölüm isteğini sekme + çapaya çevirme. Eski `Settings.svelte`, `settings.html` ve `pages/settings/main.ts` silindi.
- **i18n:** `extendI18n` sonradan mesaj ekler; `settings.ftl` ayarlar rotasıyla birlikte yüklenir.
- **Rust:** `main_window::Target` (`Route` | `Settings`), `show_target`; `settings::show` ana pencereyi açar. `SettingsSectionRequested` artık `Option<SettingsSection>` taşır. `settings` capability kaydı ve Vite girişi kaldırıldı.
- **Paket:** Vite eklentisi `.ftl?raw` içe aktarmalarını yorumsuz verir (`lib/i18n/strip.ts`, testli).
- **Dokümanlar:** ADR-073, architecture §2, design-language §5, performance-budget.

### Sapmalar
- **Bundle bütçesi aşıldı ve plandaki çare işe yaramazdı.** Ayarlarla ana pencere 181,0 KB oldu. Planın önerdiği "mesajları dile göre ayrı yükle" çözümü bütçeye yansımaz, çünkü denetim betiği tüm tembel parçaları sayar. Onun yerine `.ftl` yorumları paketten çıkarıldı: 177,8 KB. Bütçe değişmedi.
- **Plan dışı iki düzeltme:**
  - Yüklenen sayfa kendi parametresini görür. Önceden, yeni sayfanın modülü yüklenirken eski sayfa yeni adresin parametresini okuyordu (ör. Oturumlar `#settings/statusline`'ı oturum kimliği sanardı).
  - Bölüm isteğinde hedef, veri geldikçe yerinde tutulur (2 sn ya da kullanıcı etkileşimine kadar). Eski pencerede de var olan sorun: sayfa veri gelmeden kaydırılıyor, "API'ye izin ver" kartı ekranın altında kalıyordu.
- **Statusline bölümünde sayfa başlığı görsel olarak gizli** (düzenleyicinin kendi başlık satırı var). Kullanıcıya sorulmadı; öneridir.
- **Bölüm satırlarında simge yok**, adlar sayfa adlarıyla hizalı. Kullanıcıya sorulmadı; öneridir.

### Doğrulama
- `cargo fmt`, `clippy -D warnings` temiz; `cargo test --workspace` geçti. `pnpm -C app check`, `lint`, `test` (250 test) temiz. Bundle denetimi geçti.
- **Canlı (debug, sahte limitler, CDP; kurulu uygulama kullanıcı onayıyla kapatılıp yeniden başlatıldı):**
  - Pencere yokken panelden `open_settings(api)` → ana pencere `#settings/sources`'ta açıldı, odak API kartında.
  - Pencere açıkken `updates`, `widget`, `diagnostics`, `plan` istekleri doğru bölüme ve çapaya gitti.
  - `tokenradar://main/sessions` ayarlardan Oturumlar'a geçirdi; Geri önceki sayfaya döndü; geçmişte geri bölümler arasında çalıştı.
  - Statusline taslağı, otomatik kayıt beklenmeden sayfadan çıkılınca kaydedildi.
  - 900×595'te altı bölümde yatay taşma yok; düzenleyici iki sütun (318 + 318 px).
  - Yalnızca `main.html` ve `panel.html` WebView'ları vardı.

### Açık konular
- **Elle denenmedi:** tray menüsündeki Ayarlar, Hakkında ve güncelleme öğeleri ile widget menüsü. Aynı `settings::show` yolunu kullanırlar; tıklama sürülemedi.
- **Türkçe arayüz canlıda görülmedi** (portable kopya İngilizce açıldı); Türkçe gezinme yalnızca tarayıcıda görüldü.
- **Ölçülmeyenler:** süreçteki ilk WebView olarak ayarların açılışı; gerçek veriyle ayarlar açıkken bellek.
- **Bundle payı 2,2 KB.** Ana pencereye yeni sayfa ekleyen ilk adım (19 ya da 20) bütçeyi aşar. Seçenekler: bütçeyi yükseltmek ya da ayarları ayrı saymak; ikisi de kullanıcı kararıdır.
- `tokenradar open settings` ve `tokenradar://main/settings` yok (kapsam dışı).
- Yeni sürüm gerekli: kurulu v0.2.0 hâlâ ayrı pencereyi açar.

### Sonraki adıma (18d) notlar
- Bu adımda görülen, dokunulmayan düzen sorunları:
  - Statusline düzenleyicisinde sağ üstteki içe/dışa aktar düğmelerinin ipuçları pencerenin sağ kenarından taşıyor (ana alanın `scrollWidth`'i 37 px fazla).
  - 900 px'te öğe listesinde "not on this account" rozeti kelime ortasında kesiliyor, üç nokta yok.
  - Gizlilik bölümünde 1 px yatay taşma.
- Denetim için hazır araçlar `target/` altında kaldı (git dışı): CDP sürücüsü ve taşma taraması. 18d bunları `scripts/` altına kalıcı bir betik olarak alabilir.
- Sahte modda analiz sayfaları boştur; gerçekçi denetim için Adım 14b'nin sentetik veritabanı ya da gerçek verinin portable kopyası gerekir.
- Kabuk artık sayfaya `shown` konumunu verir; sayfalar `where`'i doğrudan okumamalı.
