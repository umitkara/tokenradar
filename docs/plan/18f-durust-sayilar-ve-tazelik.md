# Adım 18f — Dürüst sayılar, tazelik ve hata durumları

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18e | 1 oturum | ✅ |

## Amaç

"Dürüst sayılar" ilkesinin v0.2 sayfalarında yarım kalan yerlerini tamamlamak: güven düzeyi her yerde görünür, verinin ne kadar taze olduğu bilinir, başarısız bir yükleme sessiz kalmaz.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Bu tema yapılır (bkz. 18e, dizinin kapsamı).

Adımın başında (2026-11-22) kullanıcı önerilen kararların hepsini onayladı:

1. **Tahmini yüzdeler tam sayıya yuvarlanır** (`≈%95`), ölçülenlerle aynı biçimde. Ondalık yalnızca %10'un altındaki değerlerde kalır (`≈%3,1`). Her zaman tam sayı ve bugünkü biçim seçilmedi.
2. **Tazelik satırı:** her sayfanın başlık satırında "Güncellendi 14:32" ve bir yenile düğmesi. Yenileme başarısızsa satır uyarı rengine döner ve "Yenilenemedi · Yeniden dene" der; eski veri ekranda kalır. Saat arka uç damgasından gelir; damgası olmayan sorgulara `generated_at` eklenir. Göreli süre ("2 dk önce") ve yalnızca hatada görünen satır seçilmedi.
   - **Ek (2026-11-22, bir yan ajanın notu üzerine):** Damga sorgunun çalıştığı andır, verinin yaşı değil. Bu yüzden satır "Güncellendi" değil **"Yenilendi 14:32"** der. İpucu bunun sayfanın en son okunduğu an olduğunu, limit okumasının yaşının ise Genel Bakış'taki kaynak rozetinde durduğunu söyler. Her sayfaya "son limit okuması" eklemek ve açıklamasız bırakmak seçilmedi.
3. **Hata durumu bölüm düzeyindedir:** bir kart yüklenemezse yalnızca o kart hata gösterir ("Yeniden dene" ile); sayfanın geri kalanı çalışır.
4. **Eski kalibrasyon işareti:** `basis.stale` olan değerlerin yanında küçük bir "yeniden hesaplanıyor" işareti; ipucu nedenini açıklar.
5. **Bildirimler'de 5 saatlik eşik satırı**, 5 saatlik penceresi olmayan hesapta gizlenir (ayar silinmez).
6. **"API" öneki:** başlıkta bir kez, hücrede çıplak. Sütun ve kart başlıkları "API karşılığı maliyet" der, ipucu "fatura değildir" açıklamasını taşır; değerler her yerde `$12,40`. Genel Bakış'taki `API $` kalkar. Her değerde önek ve önekin tamamen kalkması seçilmedi.

## Önce oku

- `docs/plan/14-atif-ve-pencereler.md` devir notu (14b: `Basis`, "şüpheli" ipucu arayüze bırakılmıştı)
- `docs/plan/17-pencereler-oruntuler-v0.2.md` devir notu (17a açık konular)
- `docs/decisions.md`: ADR-064, ADR-065 (`Basis`), ADR-041, ADR-060
- `docs/design-language.md`: tahmin işaretleri, soluk değerler, kaynak rozeti

## Kapsam

- **Güven düzeyi, Pencereler ve Örüntüler:**
  - `WindowRow.basis` (yöntem, güven, `dim`, `stale`) liste, haftalık döngüler ve çekmecede okunur; düşük güvenli değerler soluk çizilir. Bugün yalnızca `estimated` bayrağına bakılıyor.
  - `WeekCycles.day_basis` ve `Heatmap.basis` kullanılır.
- **"Diğer" tahmini:** çekmecede `OtherView.suspect`, `other_excess` ve `breakdown_other` gösterilir (Genel Bakış'taki notların karşılığı).
- **Kalibrasyon kayması:** `CalibrationView.drift` Genel Bakış'taki kalibrasyon satırında.
- **Yuvarlama tutarlılığı** (önerilen karar 1).
- **Tazelik ve yenileme** (önerilen karar 2): beş sayfa ve pencere çekmecesi. Çekmece açıkken canlı yenilenir.
- **Hata durumları** (önerilen karar 3):
  - Sayfa modülü yüklenemezse "Yeniden dene".
  - Pencereler'de tek hata bütün sekmeleri gizlemez.
  - Örüntüler'de kısmi hata kartında görünür.
  - Listelerde sonraki sayfa yüklenemezse listenin sonunda satır içi hata ve yeniden deneme.
  - Örüntüler `limits_updated` olayını da dinler.
- **5 saatlik eşik satırı** (önerilen karar 5).
- **Yazım tutarlılığı (veri):** model adları her yerde `modelLabel` ile ("Opus 5.5"); maliyetin "API" öneki için tek kural.

## Kapsam dışı

- Yeni ölçüm ya da yeni sorgu; yalnızca var olan alanlar bağlanır.
- Düzen ve boşluk düzeltmeleri (18j).

## Görevler

- [x] `basis`'i okuyan ortak bir görünüm yardımcısı; Pencereler listesi, döngüler, çekmece, ısı haritası.
- [x] Çekmecede "Diğer" notları.
- [x] Kalibrasyon kayması satırı.
- [x] Tahmini yüzdelerin yuvarlanması (biçimlendirici ve testleri; TR ve EN).
- [x] Tazelik satırı bileşeni ve yenile düğmesi; beş sayfa ve çekmece.
- [x] Bölüm düzeyinde hata ve "Yeniden dene"; liste sonu hatası.
- [x] Eşik satırının gizlenmesi.
- [x] Model adı ve maliyet öneki kuralı; `design-language.md` sözlüğü.
- [x] Galeri: düşük güven, eski kalibrasyon, şüpheli "Diğer" ve hata sahneleri.

## Teknik notlar ve tuzaklar

- Arayüz hesap yapmaz: soluklaştırma kararı `basis.dim`'den gelir, arayüzde eşik tanımlanmaz.
- Tazelik saati `generated_at` gibi arka uç damgasından okunur; istemci saati kullanılmaz. Damga taşımayan sorgulara alan eklemek gerekebilir (küçük çekirdek değişikliği).
- 10 sn'lik canlı yenileme kısması (ADR-067, ADR-068) korunur; elle yenileme kısmayı atlar.
- Yuvarlama dışa aktarmayı etkilemez; dosyalarda tam değer kalır.
- "API" öneki ADR-067 ile gelen bir dürüstlük işaretidir (fatura değil, API karşılığı). Kaldırılacaksa her sayfada bir kez açıklanmalıdır; karar kullanıcıya sorulur.

## Kabul kriterleri

- [x] `dim` olan her atıf değeri beş sayfada da soluktur; `stale` olanlar işaretlidir.
- [x] Tahmini ve ölçülen yüzdeler aynı basamak kuralıyla yazılır.
- [x] Her sayfa son güncelleme anını gösterir; başarısız yenileme görünür ve yeniden denenebilir.
- [x] Tek bir sorgunun düşmesi sayfanın tamamını boşaltmaz.
- [x] 5 saatlik penceresi olmayan hesapta 5 saatlik eşik satırı görünmez.

## Doğrulama

```powershell
pnpm check:all
pnpm -C app build; node scripts/check-bundle-size.mjs
cargo test --workspace
node scripts/audit-layout.mjs main   # yeni satırlar taşma üretmemeli
```

## Devir notu

**Yapılanlar**

- **Çekirdek:** on iki sorgu görünümüne `generated_at` (`QueryContext::now`) eklendi: `WeekCycles`, `WindowStrip`, `LimitRisk`, `MixTrend`, `ProjectPage`, `ProjectTree`, `ProjectDetail`, `Heatmap`, `SessionPage`, `SessionDetail`, `WindowPage`, `WindowDetail`. Bağlamalar yeniden üretildi.
- **Ortak parçalar (`app/src/pages/main/`):**
  - `basis.ts` (`basisStyle`, `peakStyle`).
  - `live.svelte.ts` (`createLive`, `fresh`, `refreshPage`): kısma, olaylar, görünürlüğe dönüş ve başlık sahipliği tek yerde. `active` seçeneği oturum ayrıntısının "yalnızca canlıyken" kuralını korur.
  - `Freshness.svelte`, `LoadError.svelte` (satır içi biçimiyle), `Stale.svelte`. `VirtualList`'e `footer` parçası eklendi.
- **Biçim:** `estimateDigits` ve `percentText`. Tüm `value-pct` kullanımları ona geçti (`limit.ts`, grafik ipucu ve ekran okuyucu cümlesi dahil). Panelin ölçülen değerleri ve ayarların eşik çipleri değişmedi, çünkü onlar zaten tam sayı.
- **Sayfalar:** Genel Bakış, Pencereler (döngüler, şerit, liste, çekmece), Oturumlar (liste, ayrıntı), Projeler (liste, ağaç, ayrıntı) ve Örüntüler `createLive` + `LoadError` kullanıyor.
  - Pencereler'de şerit ya da ana sorgu tek başına düşebilir; Örüntüler'de her kart kendi hatasını gösterir. Listelerde sonraki sayfa hatası liste sonunda çıkar.
  - Güven ve eski kalibrasyon şuralarda okunuyor: pencere listesi (tepe ve "Diğer"), döngüler (tepe, gün çubukları, proje payları), çekmece (tepe, paylar, "Diğer" ve "Paylar yaklaşıktır" notu), oturum listesi ve ayrıntısı, proje ayrıntısının en pahalı oturumları ve ısı haritası.
- Çekmecede "Diğer" notları; Genel Bakış'ta kalibrasyon kayması satırı; Bildirimler'de 5 saatlik eşik satırının gizlenmesi.
- **Yazım:** maliyet sütunlarının başlığı "API karşılığı" ve ipucu; Genel Bakış'ta `API $` kalktı. Genel Bakış'ın model satırları ve proje ayrıntısındaki model ipucu `modelLabel`'a geçti. Aile adlarının dört kopya yazımı `familyLabel`'da toplandı. Artık kullanılmayan `shareStyle` kaldırıldı.
- **Galeri:** "Zayıf sayılar ve hatalar" bölümü: iki tazelik durumu, iki hata biçimi, düşük güvenli, eski kalibrasyonlu ve şüpheli "Diğer"li bir çekmece.
- **Testler:** `estimate.test.ts` (TR/EN, 9,95 sınırı, negatifler), `basis.test.ts`.
- **Belgeler:** ADR-076 (adım sonunda kabul edildi), `design-language.md` (yeni bölüm ve sözlük), `docs/perf/2026-11-22-honest-numbers.md`.

**Sapmalar**

- Dar sütunlarda başlık "API karşılığı maliyet" yerine kısa form **"API karşılığı"** (EN "API cost") oldu; "fatura değildir" ipucu duruyor. Kartlarda ve sözlükte uzun form kalıyor.
- Proje satırları (`ProjectRow`, `ProjectNode`) `basis` taşımıyor; haftalık ortalamaları soluklaştırılmadı. Bunun için sorguya alan eklemek gerekir, bu da kapsam dışıydı.

**Açık konular**

- `node scripts/audit-layout.mjs main` 18g oturumunun başında, kurulu uygulama kullanıcı onayıyla kapatılarak çalıştırıldı (12 bileşim). Yeni satırlar taşma üretmedi; `ellipsis` bulguları ipuçlu bilinçli kısaltmalar ve 18d'nin iki istisnası (statusline öğe listesi). `hscroll` statusline terminal önizlemesinin kendi kaydırması.
  - Örüntüler'de yüzde ölçüsüne geçişte bir yükleme kayması var: yüzde verisi boş gelince ızgaranın yerini boş durum alıyor. `main`'deki `PatternsPage.svelte` ile aynı durum tekrar tarandı, kayma orada da var; 18f'ten gelmiyor. 18j'ye not.
- Tepsi ipucu ve widget 10'un altındaki tahminleri de tam sayı yazıyor (`≈%3`); ana pencere `≈%3,1` yazıyor. Birleştirilecekse Rust tarafı (`tray/tooltip.rs`, `widget/model.rs`) ve ortak vektörler değişir.
- ADR-076'daki uygulama seçimleri 18g oturumunun başında kullanıcı tarafından onaylandı; ADR "Kabul edildi".

**Sonraki adıma notlar**

- İlk yüklemede 6,5 KB pay kaldı (93,5 / 100 KB).
- Yeni bir sayfa ya da kart, `createLive` ile yüklenmeli ve hatasını `LoadError` ile kendi yerinde göstermeli. Yüzde yazımı için `percentText`, güven için de `basisStyle`/`peakStyle` + `Stale` kullanılmalı.
