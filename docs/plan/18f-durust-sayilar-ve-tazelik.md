# Adım 18f — Dürüst sayılar, tazelik ve hata durumları

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18e | 1 oturum | ⬜ |

## Amaç

"Dürüst sayılar" ilkesinin v0.2 sayfalarında yarım kalan yerlerini tamamlamak: güven düzeyi her yerde görünür, verinin ne kadar taze olduğu bilinir, başarısız bir yükleme sessiz kalmaz.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Bu tema yapılır (bkz. 18e, dizinin kapsamı).

## Önerilen kararlar (kullanıcı onayı bekliyor)

1. **Tahmini yüzdeler tam sayıya yuvarlanır** (`≈%95`), ölçülenlerle aynı biçimde. Ondalık yalnızca %10'un altındaki paylarda kalır (`≈%3,1`).
2. **Tazelik satırı:** her sayfanın başlık satırında "Güncellendi: 14:32" ve bir yenile düğmesi. Yenileme başarısızsa satır uyarı rengine döner ve "yenilenemedi, yeniden dene" der; eski veri ekranda kalır.
3. **Hata durumu bölüm düzeyindedir:** bir kart yüklenemezse yalnızca o kart hata gösterir ("Yeniden dene" ile); sayfanın geri kalanı çalışır.
4. **Eski kalibrasyon işareti:** `basis.stale` olan değerlerin yanında küçük bir "yeniden hesaplanıyor" işareti; ipucu nedenini açıklar.
5. **Bildirimler'de 5 saatlik eşik satırı**, 5 saatlik penceresi olmayan hesapta gizlenir (ayar silinmez).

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

- [ ] `basis`'i okuyan ortak bir görünüm yardımcısı; Pencereler listesi, döngüler, çekmece, ısı haritası.
- [ ] Çekmecede "Diğer" notları.
- [ ] Kalibrasyon kayması satırı.
- [ ] Tahmini yüzdelerin yuvarlanması (biçimlendirici ve testleri; TR ve EN).
- [ ] Tazelik satırı bileşeni ve yenile düğmesi; beş sayfa ve çekmece.
- [ ] Bölüm düzeyinde hata ve "Yeniden dene"; liste sonu hatası.
- [ ] Eşik satırının gizlenmesi.
- [ ] Model adı ve maliyet öneki kuralı; `design-language.md` sözlüğü.
- [ ] Galeri: düşük güven, eski kalibrasyon, şüpheli "Diğer" ve hata sahneleri.

## Teknik notlar ve tuzaklar

- Arayüz hesap yapmaz: soluklaştırma kararı `basis.dim`'den gelir, arayüzde eşik tanımlanmaz.
- Tazelik saati `generated_at` gibi arka uç damgasından okunur; istemci saati kullanılmaz. Damga taşımayan sorgulara alan eklemek gerekebilir (küçük çekirdek değişikliği).
- 10 sn'lik canlı yenileme kısması (ADR-067, ADR-068) korunur; elle yenileme kısmayı atlar.
- Yuvarlama dışa aktarmayı etkilemez; dosyalarda tam değer kalır.
- "API" öneki ADR-067 ile gelen bir dürüstlük işaretidir (fatura değil, API karşılığı). Kaldırılacaksa her sayfada bir kez açıklanmalıdır; karar kullanıcıya sorulur.

## Kabul kriterleri

- [ ] `dim` olan her atıf değeri beş sayfada da soluktur; `stale` olanlar işaretlidir.
- [ ] Tahmini ve ölçülen yüzdeler aynı basamak kuralıyla yazılır.
- [ ] Her sayfa son güncelleme anını gösterir; başarısız yenileme görünür ve yeniden denenebilir.
- [ ] Tek bir sorgunun düşmesi sayfanın tamamını boşaltmaz.
- [ ] 5 saatlik penceresi olmayan hesapta 5 saatlik eşik satırı görünmez.

## Doğrulama

```powershell
pnpm check:all
pnpm -C app build; node scripts/check-bundle-size.mjs
cargo test --workspace
node scripts/audit-layout.mjs main   # yeni satırlar taşma üretmemeli
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
