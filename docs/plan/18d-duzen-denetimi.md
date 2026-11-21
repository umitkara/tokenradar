# Adım 18d — Düzen denetimi: kayma ve taşma

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18c | 1–2 oturum | ✅ |

## Amaç

Pencere boyutu, dil ve ölçek değiştikçe ortaya çıkan konum kaymalarını ve taşmaları bulmak ve gidermek. Sayfa düzenleri her boyutta tutarlı olmalı.

## Kullanıcıyla kararlaştırılanlar (2026-11-21)

- **Kapsam:** ana pencere sayfaları, ayar bölümleri (18c'den sonraki yerinde) ve tray paneli. Onboarding kapsam dışı.
- **Yöntem:** önce denetim, sonra onay. Bulgular liste halinde sunulur; hangilerinin düzeltileceğine kullanıcı karar verir.
- **Karar:** sunulan bulguların tümü düzeltilir (ayar bölümlerine genişlik sınırı dahil).

## Önce oku

- `docs/plan/18c-ayarlar-ana-pencerede.md` devir notu
- `docs/design-language.md` (boşluk ve tipografi token'ları, §5 düzenler)
- Bellek notları: WebView'ı CDP ile sürmek, ekran görüntüsü incelemesinde dürüstlük, git'e gerçek veri girmemesi

## Kapsam

- **18d-a, denetim:** Her yüzey şu ızgarada taranır ve görüntülenir:
  - Ana pencere ve ayarlar: 900×600 (en küçük), 1180×760 (varsayılan), büyütülmüş; TR ve EN; açık ve koyu.
  - Tray paneli: Özet ve Ayrıntı; limitli, limitsiz ve boş durumlar; TR ve EN.
  - Bakılacaklar: taşan veya kesilen metin, üst üste binen öğeler, veri gelince zıplayan düzen (iskelet → içerik), kaydırma çubuğu belirince kayan içerik, hizasız sütunlar, boş kalan alan, uzun adlar (proje yolu, model adı), büyük sayılar.
  - Çıktı: yüzey başına bulgu listesi (konum, koşul, önerilen düzeltme). Görüntüler gerçek veri içerir; git'e girmez.
- **18d-b, düzeltme:** Kullanıcının onayladığı bulgular giderilir. Ortak kökler (ör. `min-width: 0` eksikliği, `scrollbar-gutter`, sabit yükseklikli iskeletler) bileşen düzeyinde çözülür.

## Kapsam dışı

- Yeni özellik, yeni sayfa, görsel dilin değişmesi (renk, tipografi).
- Onboarding ve native widget.
- %150 ölçek ve yüksek kontrast: kullanıcının sistem ayarını değiştirmeyi gerektirir; yalnızca CDP ile öykünülebildiği kadar bakılır.

## Görevler

- [x] Denetim betiği: CDP ile boyut, dil ve tema ızgarasında görüntü alma (git dışında bir klasöre).
- [x] Otomatik taşma taraması: `scrollWidth > clientWidth` ve görünüm alanı dışına çıkan öğeler.
- [x] Bulgu listesi ve kullanıcı onayı.
- [x] Onaylanan düzeltmeler; önce/sonra görüntüleri (git dışında, ızgaranın tamamı).
- [x] Kalıcı koruma: ipucu yerleşimi testi; düzen için denetim betiği.

## Teknik notlar ve tuzaklar

- Bu makinede "Animasyon efektleri" kapalı; geçişler `Emulation.setEmulatedMedia` ile denenir.
- Görüntü `PrintWindow(hwnd, hdc, 2)` ile alınır; tuş gönderilmez.
- Dev derlemesi kurulu uygulamayla aynı anda çalışamayabilir; kurulu uygulamayı kapatmak kullanıcı onayı ister.

## Kabul kriterleri

- [x] Izgaradaki hiçbir birleşimde yatay taşma veya kesilmiş metin kalmaz (bilinçli kısaltmalar hariç, ipucu ile). İstisna: statusline düzenleyicisi (açık konular).
- [x] Veri geldiğinde ve kaydırma çubuğu belirdiğinde düzen kaymaz. İstisna: pencere çekmecesi (açık konular).
- [x] Onaylanan her bulgu ya giderilmiş ya da devir notunda gerekçesiyle açık bırakılmıştır.

## Doğrulama

```powershell
pnpm -C app check
pnpm -C app lint
pnpm -C app test
pnpm -C app build; node scripts/check-bundle-size.mjs
pnpm dev   # denetim betiği ızgarayı yeniden çeker
```

## Devir notu

**Yapılanlar (2026-11-21, ADR-074)**

- **Denetim betiği:** `scripts/audit-layout.mjs` (+ `audit-layout-win.ps1`). Debug derlemesinin taşınabilir kopyasını CDP ile sürer; her durumu taşma, kırpılma, üst üste binme ve `layout-shift` için tarar, `PrintWindow` ile görüntüler. Çıktı `%TEMP%\tr-audit\out` altındadır (git dışı).
- **Izgara:** ana pencere ve ayarlar 21 durum × 3 boyut × TR/EN × açık/koyu = 252; panel 16 sahte sahne × 2 görünüm × 2 dil × 2 tema = 128; gerçek veriyle panel 8.
- **Bulgular kullanıcıya sunuldu; kullanıcı tümünün düzeltilmesini istedi.** Düzeltilenler:
  - Ortak kökler: `scrollbar-gutter: stable` (ana içerik, sanal liste, panel); sanal liste başlığının hizası (`em` sütunlar + çubuk payı); ipucu üst katmanda (`popover`, `tipPosition`); ekran okuyucu metinleri belgeyi uzatmıyor (`main` kapsayan blok).
  - Oturumlar, Projeler, Pencereler listesi: 860 px altında dar düzen (ikincil sütun adın altında). Model rozetleri üç noktayla kısalır, "+N" kırpılmaz. Filtre kutuları sabit genişlikte.
  - Haftalık döngüler: 900 px'te yatay kaydırma yok; kırılım ikinci satırda. 1180'de kırılım tek satır.
  - Yükleme zıplamaları: grafiğin oturum şeridi, Örüntüler kartları, statusline önizlemesi ve font bağlantısı.
  - Genel Bakış: eşit boylu kart çifti, kesintisiz satır çizgileri, kısalan alt etiketlerde ipucu. Pencere çekmecesinde bağlantı rengi.
  - Ayar bölümleri en çok 880 px. Sayfa başlığının odak halkası metin kadar.
  - Panel: Özet ↔ Ayrıntı geçişinde başlık ve sekmeler kaymıyor; grafik açıklamasının işaretleri ilk satırda.
- **Son koşu:** yatay taşma, belge kaydırması ve kırpılmış metin bulgusu yok. Kalan `ellipsis` bulgularının tümü ipuçlu bilinçli kısaltma (aşağıdaki iki istisna dışında). Yükleme kayması yalnızca pencere çekmecesinde kaldı.
- **Kalıcı koruma:** `tooltip.test.ts` (yerleşim ve pencere içinde kalma); düzen kuralları için denetim betiğinin kendisi (jsdom düzen hesaplamaz).
- **Doğrulama:** `check`, `lint`, `test` (255) temiz; ana pencere JS **179,2 KB / 180** (pay 0,8 KB), panel 46,2 KB / 60; `cargo fmt`, `clippy` temiz.

**Sapmalar**

- `TOKENRADAR_NO_PIPE` (yalnızca debug, `core_bridge.rs`): planda yoktu. Kopya, kurulu uygulamanın statusline pipe'ını devralmasın diye eklendi (kullanıcı onayı, ADR-074).
- Kurulu uygulama denetim ve düzeltme sırasında iki kez kapatılıp açıldı (kullanıcı onayı). Okumalar spool'dan içe alındı.
- Önce/sonra görüntüleri gerçek veri içerdiği için depoda değil, `%TEMP%\tr-audit\out` altında (`main`/`panel` önce, `after-*` sonra). Veritabanı kopyası silindi.

**Açık konular**

- **Pencere çekmecesi:** içerik gelince "Kapat" satırı aşağı kayıyor (iskelet 320 px, içerik veriye göre uzun). Çekmecenin yüksekliği veriye bağlı; sabit yer tutucu çözmüyor.
- **Statusline düzenleyicisi, 900 px:** terminal önizlemesi yatay kaydırıyor (120 sütun bilinçli); öğe satırlarındaki örnek metin ipucusuz kısalıyor.
- **Başlığın üstündeki şerit:** `PrintWindow` görüntülerinde, kaydırılmış bir sayfadan sonra başlığın üstünde önceki sayfadan bir parça görünüyor. DOM'da ve CDP görüntüsünde yok; yakalama kusuru sayıldı, ekranda gözle doğrulanmadı.
- Taranmayanlar: statusline diyalogları (şablonlar, içe aktar, terminal fontu, öğe ekleme), %150 ölçek, yüksek kontrast, onboarding, native widget.
- Düzen dışı gözlem: Bildirimler'de 5 saatlik eşik satırı, 5 saatlik penceresi olmayan hesapta da görünüyor.
- Ana pencere JS bütçesinde 0,8 KB kaldı; sonraki eklemede bütçe konuşulmalı.
- Düzeltmeler kurulu sürümde değil; yeni sürüm gerekli.

**Sonraki adıma notlar**

- Betik: `pnpm -C app dev` açıkken `node scripts/audit-layout.mjs prepare --real`, sonra `main` / `panel` / `panel --real`. Kurulu uygulama kapalı olmalı. `--only`, `--sizes`, `--locales`, `--themes` ile daraltılır.
- Yeni bir liste sayfası `COMPACT_LIST_WIDTH` ve `VirtualList`'in `bind:width` çıkışını kullanmalı; sütun şablonunda `em` artık satırın yazı boyutuna göre çözülür.
- Kaydırılan bir kabın içine `.visually-hidden` konuyorsa kap `position: relative` olmalı.
