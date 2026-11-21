# Adım 18e — Paket bütçesi ve sayfalar arası bağlantılar

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18d | 1–2 oturum | ⬜ |

## Amaç

Ana pencerenin beş sayfasını birbirine bağlamak ve kullanıcının bıraktığı yeri hatırlamak. Veri bugün her sayfada hazır; eksik olan bağlantılar. Bu adım ayrıca 18e–18j dizisinin önündeki engeli kaldırır: ana pencere JS bütçesinde 0,8 KB kaldı.

Bu adım, v0.2 ekranlarını iyileştirme dizisinin (18e–18j) ilkidir. Dizi yeni sayfa eklemez.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- **Dizinin kapsamı:** beş tema da yapılır: bağlantılar (18e), dürüst sayılar (18f), haftalık odak (18g), listeler ve ayrıntılar (18h), grafikler ve keşif (18i). Görsel turda bulunan kusurlar ayrı bir adımdır (18j).
- **Paket bütçesi yeniden tanımlanır:** ilk açılışta yüklenen kısım için sıkı bir sınır, tüm sayfaların toplamı için daha gevşek bir tavan. Tavanı düz yükseltmek ve önce yer açmak seçilmedi.
- Kullanıcı, dizi bittikten sonra ekranları kendi gözüyle yeniden inceleyecek; kendi gözlemleri o zaman eklenecek.

## Önerilen kararlar (kullanıcı onayı bekliyor)

1. **Bütçe sayıları:** ilk yükleme (giriş + Genel Bakış + bunların paylaştığı parçalar) ≤ 100 KB; tüm sayfalar birlikte ≤ 240 KB (gzip, JS). Sayılar adımın başında ölçülen bugünkü değerlere göre kesinleşir.
2. **Son sayfa:** pencere yeniden oluşturulduğunda son açık sayfa (rota, parametre ve sorgu) geri gelir. Deep link ya da `tokenradar open <sayfa>` her zaman önceliklidir. Değer `kv`'de tutulur (geometri gibi).
3. **"Geri" bağlamı:** ayrıntı sayfasının geri bağlantısı tarayıcı geçmişindeki bir önceki uygulama sayfasına döner ve adını ona göre alır ("← orbit-api projesine dön"). Geçmiş yoksa (deep link) bugünkü hedef kalır.
4. **Liste konumu:** ayrıntıdan dönünce liste aynı kaydırma konumunda ve aynı etkin satırla açılır. Konum yalnızca bellekte tutulur; pencere yok edilince sıfırlanır.
5. **Ağaç durumu:** kapatılan klasörler `kv`'de saklanır; "Tümünü aç" ve "Tümünü kapat" eklenir.
6. **Özet bildirimi:** tıklama Genel Bakış yerine ilgili haftanın pencere çekmecesini açar. (18g özetleri sakladığında aynı hedef kullanılır.)

## Önce oku

- `docs/plan/18d-duzen-denetimi.md` devir notu
- `docs/plan/18c-ayarlar-ana-pencerede.md` devir notu (bütçe)
- `docs/performance-budget.md` (frontend bundle satırı), `scripts/check-bundle-size.mjs`
- `docs/decisions.md`: ADR-066 (kabuk, deep link), ADR-068 ve ADR-069 (filtrelerin URL biçimi), ADR-073
- `app/src/pages/main/router.ts`, `Main.svelte`

## Kapsam

- **Bütçe:**
  - `check-bundle-size.mjs` iki değer ölçer ve ikisini de denetler: ilk yükleme ve toplam.
  - `performance-budget.md` ve yeni bir ADR güncellenir.
- **Pencereler sayfasına gelen bağlantılar** (bugün hiç yok):
  - Oturum ayrıntısı → etki tablosundaki her pencere satırı (`ImpactRow.window_id`).
  - Proje ayrıntısı → haftalık etki çubukları (`ProjectWeek.window_id`).
  - Genel Bakış → "Bu hafta" kartı (`week.window_id`) ve grafikteki pencere bantları (`windows[].window_id`).
  - Haftalık döngüler → kapsamlı limit sütunu (`scoped[].window_id`).
- **Çıkmaz öğeler:**
  - Genel Bakış grafiğinin oturum şeridi tıklanınca oturum ayrıntısını açar.
  - Oturum ayrıntısındaki proje rozeti projeyi açar.
  - Genel Bakış → "En çok tüketenler" listelerinin altında "Tüm oturumlar" ve "Tüm projeler" (haftanın aralığıyla).
  - Model satırları → Oturumlar, o model ailesi filtresiyle.
- **Durum hatırlama:** son sayfa, "geri" bağlamı, liste konumu, ağaç durumu (önerilen kararlar 2–5).
- **Özet bildirimi hedefi** (önerilen karar 6).
- **Ölü durum:** `windowsMemory.query` yazılıyor ama okunmuyor; ya kullanılır ya kaldırılır.

## Kapsam dışı

- Yeni veri, yeni sorgu, yeni grafik (18g–18i).
- Görsel düzeltmeler (18j).
- Çoklu seçim, karşılaştırma, kayıtlı görünümler, sütun seçici.

## Görevler

- [ ] Bugünkü ilk yükleme ve toplam boyutu ölç; bütçe sayılarını kullanıcıya sun; ADR'yi yaz.
- [ ] `check-bundle-size.mjs`: ilk yükleme ve toplam denetimi; `performance-budget.md`.
- [ ] Pencere bağlantıları (dört kaynak).
- [ ] Çıkmaz öğeler: oturum şeridi, proje rozeti, "tümü" bağlantıları, model satırları.
- [ ] Son sayfanın saklanması ve geri yüklenmesi; deep link önceliği testi.
- [ ] Bağlama duyarlı "geri".
- [ ] Liste konumunun korunması (`VirtualList`: kaydırma ve etkin satır).
- [ ] Ağaç durumu ve "tümünü aç/kapat".
- [ ] Özet bildirimi hedefi; `NoticeTarget` ve testi.
- [ ] Galeri ve testler; `design-language.md` (bağlantı kuralları).

## Teknik notlar ve tuzaklar

- Bağlantılar `hrefFor(...)` ile kurulur; sayfanın kendi sorgusu korunur (Pencereler bunu zaten yapıyor).
- Grafik bandı bir kanvas bölgesidir; tıklama için uPlot imleç konumundan pencere bulunur. Klavye erişimi için aynı hedefe giden görünür bir bağlantı da gerekir ("Bu hafta" kartı bunu karşılar).
- Son sayfa geri yüklenirken `main_ready` gecikmemeli: rota senkron okunur, soğuk açılış bütçesi (≤ 600 ms) yeniden ölçülür.
- Konum koruma, sanal listenin sayfalı yüklemesiyle çakışır: dönüşte en az o satıra kadar olan sayfalar yüklenmiş olmalı.
- Model filtresi aile düzeyindedir (`fable`, `opus`…); Genel Bakış model satırı tam model kimliği taşır, aileye `ModelSlice.family` ile eşlenir.

## Kabul kriterleri

- [ ] Paket denetimi iki sınırı da uygular ve geçer; ADR kabul edilmiştir.
- [ ] Pencere kimliği taşıyan her öğe ilgili çekmeceyi açar; klavyeyle de ulaşılır.
- [ ] Tıklanabilir görünen hiçbir öğe çıkmaz değildir.
- [ ] Pencere TTL'den sonra son sayfada açılır; deep link bunu ezer.
- [ ] Projeden açılan oturumdan "geri" projeye döner.
- [ ] Ayrıntıdan dönünce liste aynı konumdadır.
- [ ] Soğuk açılış ve rota geçişi bütçede (`docs/perf/` kaydı).

## Doğrulama

```powershell
pnpm check:all
pnpm -C app build; node scripts/check-bundle-size.mjs
cargo test --workspace
# Galeri (sentetik) ve portable kopyayla gezinti; ölçüm docs/perf/ altına
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
