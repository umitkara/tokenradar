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

Adımın başında (2026-11-22) ölçülen değerler (gzip JS): toplam 179,2 KB; giriş + tek sayfa: Genel Bakış 84,9, Pencereler 87,6, Oturumlar 67,6, Projeler 67,3, Örüntüler 57,2, Ayarlar 104,1 KB. Bunun üzerine kullanıcı şunları seçti (2026-11-22):

1. **Bütçe sayıları:** ilk yükleme = giriş + beş analiz sayfasından **her biri** ayrı ayrı ≤ 100 KB (son sayfa geri yüklendiği için pencere herhangi birinde açılabilir); tüm sayfalar birlikte ≤ 240 KB (gzip, JS). **Ayarlar geri yüklenmez:** ayarlarda kapatılan pencere, ayarların "Geri" hedefinde açılır.
2. **Son sayfa:** pencere yeniden oluşturulduğunda son açık sayfa (rota, parametre ve sorgu) geri gelir. Deep link ya da `tokenradar open <sayfa>` her zaman önceliklidir. Değer `kv`'de tutulur (geometri gibi).
3. **"Geri" bağlamı:** ayrıntı sayfasının geri bağlantısı tarayıcı geçmişindeki bir önceki uygulama sayfasına döner ve adını ona göre alır ("← orbit-api projesine dön"). Geçmiş yoksa (deep link) bugünkü hedef kalır.
4. **Liste konumu:** ayrıntıdan dönünce liste aynı kaydırma konumunda ve aynı etkin satırla açılır. Konum yalnızca bellekte tutulur; pencere yok edilince sıfırlanır.
5. **Ağaç durumu:** kapatılan klasörler `kv`'de saklanır; "Tümünü aç" ve "Tümünü kapat" eklenir.
6. **Özet bildirimi:** haftalık özetin tıklaması Genel Bakış yerine ilgili haftanın pencere çekmecesini açar. Günlük özetin penceresi yoktur, Genel Bakış'ta kalır. (18g özetleri sakladığında aynı hedef kullanılır.)
7. **"Tümü" bağlantılarında haftanın aralığı (2026-11-22):** haftalık pencere gün ortasında başlar (ör. Çar 11:00), özel aralık ise tam gün alır. Bağlantı kesin başlangıç anını taşır (`range=since&at=<ms>`); filtre satırında kaldırılabilir bir "… beri" etiketi görünür. Liste "Bu hafta" kartıyla aynı aralığı kapsar. Tam gün + ipucu notu ve "son 7 gün" seçilmedi.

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

- [x] Bugünkü ilk yükleme ve toplam boyutu ölç; bütçe sayılarını kullanıcıya sun; ADR'yi yaz.
- [x] `check-bundle-size.mjs`: ilk yükleme ve toplam denetimi; `performance-budget.md`.
- [x] Pencere bağlantıları (dört kaynak).
- [x] Çıkmaz öğeler: oturum şeridi, proje rozeti, "tümü" bağlantıları, model satırları.
- [x] Son sayfanın saklanması ve geri yüklenmesi; deep link önceliği testi.
- [x] Bağlama duyarlı "geri".
- [x] Liste konumunun korunması (`VirtualList`: kaydırma ve etkin satır).
- [x] Ağaç durumu ve "tümünü aç/kapat".
- [x] Özet bildirimi hedefi; `NoticeTarget` ve testi.
- [x] Galeri ve testler; `design-language.md` (bağlantı kuralları).

## Teknik notlar ve tuzaklar

- Bağlantılar `hrefFor(...)` ile kurulur; sayfanın kendi sorgusu korunur (Pencereler bunu zaten yapıyor).
- Grafik bandı bir kanvas bölgesidir; tıklama için uPlot imleç konumundan pencere bulunur. Klavye erişimi için aynı hedefe giden görünür bir bağlantı da gerekir ("Bu hafta" kartı bunu karşılar).
- Son sayfa geri yüklenirken `main_ready` gecikmemeli: rota senkron okunur, soğuk açılış bütçesi (≤ 600 ms) yeniden ölçülür.
- Konum koruma, sanal listenin sayfalı yüklemesiyle çakışır: dönüşte en az o satıra kadar olan sayfalar yüklenmiş olmalı.
- Model filtresi aile düzeyindedir (`fable`, `opus`…); Genel Bakış model satırı tam model kimliği taşır, aileye `ModelSlice.family` ile eşlenir.

## Kabul kriterleri

- [ ] Paket denetimi iki sınırı da uygular ve geçer; ADR kabul edilmiştir. (Denetim uygulanıyor ve geçiyor; ADR-075 "Önerildi", uygulama tercihleri kullanıcı onayı bekliyor.)
- [x] Pencere kimliği taşıyan her öğe ilgili çekmeceyi açar; klavyeyle de ulaşılır.
- [x] Tıklanabilir görünen hiçbir öğe çıkmaz değildir.
- [x] Pencere TTL'den sonra son sayfada açılır; deep link bunu ezer.
- [x] Projeden açılan oturumdan "geri" projeye döner.
- [x] Ayrıntıdan dönünce liste aynı konumdadır.
- [x] Soğuk açılış ve rota geçişi bütçede (`docs/perf/` kaydı).

## Doğrulama

```powershell
pnpm check:all
pnpm -C app build; node scripts/check-bundle-size.mjs
cargo test --workspace
# Galeri (sentetik) ve portable kopyayla gezinti; ölçüm docs/perf/ altına
```

## Devir notu

**Yapılanlar (2026-11-22, ADR-075)**

- **Bütçe (kullanıcı kararları 1):**
  - `check-bundle-size.mjs` Vite manifest'inden iki değer ölçer: ilk yükleme (giriş + her analiz sayfası ayrı ayrı, ≤ 100 KB) ve toplam (≤ 240 KB). Ayarlar ilk yüklemeye girmez.
  - Son değerler: ilk yükleme 89,4 KB (Pencereler), toplam 182,6 KB, panel 46,6 KB.
- **Pencere bağlantıları:**
  - Oturum ayrıntısının limit payı satırları.
  - Proje ayrıntısının hafta çubukları.
  - "Bu hafta" kartının hafta başlangıcı.
  - Grafiğin pencere bantları: fare kısayolu, yalnızca en kısa pencere.
  - Haftalık döngülerin kapsamlı limit hücreleri: satır, ilk hücredeki bağlantıyla kaplanır.
- **Çıkmaz öğeler:**
  - Oturum şeridi → oturum.
  - Proje rozeti → proje.
  - "Tüm oturumlar →" ve "Tüm projeler →": `range=since&at=<hafta başı>`, etkiye göre sıralı.
  - Model satırları:
    - Genel Bakış'ta → Oturumlar, haftanın başından, aile filtresi.
    - Projede → projenin kendi listesi, tüm zamanlar.
  - Yalnızca filtrenin sunduğu aileler bağlanır.
- **"… beri" çipi:** `RangePreset` `since`. Segmentte düğmesi yoktur; filtre satırında "Çar 18 Kas 11:00'den beri ×" görünür (TR'de `TR_SUFFIX(…, "abl")`).
- **Son sayfa:**
  - Sayfa her adres değişiminde parçayı `main_page` ile bildirir.
  - Çekirdek parçayı doğrular ve `kv`'ye yazar: pencere gizlenirken ve pencere açıkken uygulamadan çıkılırken.
  - Deep link ve `tokenradar open` önceliklidir. Ayarlar saklanmaz.
- **Bağlama duyarlı "geri":**
  - Kaynak `history.state.from` içindedir (`nav.svelte.ts`). "← orbit-api projesine dön" biçimindedir.
  - Çekmecenin "Kapat"ı ve Escape aynı kaynağa döner.
  - Kullanılmayan `windowsMemory` kaldırıldı.
- **Liste konumu:** `VirtualList` `memoryKey` ile kaydırmayı, etkin satırı ve satır sayısını bellekte tutar (en çok 50 kayıt). Dönüşte gereken sayfalar yüklenir.
- **Ağaç:**
  - Kapalı klasörler `kv`'de (`get/set_tree_collapsed`, en çok 1.000 yol). İlk ağaç kayıtlı durumu bekler.
  - "Tümünü aç" ve "Tümünü kapat" eklendi.
- **Özet bildirimi:** haftalık özet `NoticeTarget::Window(id)` ile pencere çekmecesini açar.
- **Testler:**
  - `nav.test.ts`.
  - Filtre gidiş-dönüşleri (since).
  - `bandAt`, bant ve şerit adresleri, model ailesi.
  - `NoticeTarget` ve deep link testleri.
  - Son sayfa doğrulaması (Rust).
  - Galeri: Projeler listesi çiple.
- **Canlı gezinti:**
  - Portable kopya (gerçek verinin geçici kopyası), depo dışındaki CDP betiği: 34/34 durum geçti.
  - Bu deneme iki hatayı yakaladı, ikisi de düzeltildi:
    - Aynı sayfadaki filtre değişiminde kaynak bir `$state` proxy'siydi ve `history.replaceState` onu klonlayamıyordu (`DataCloneError`). İşleyici yarıda kesiliyor, adres raporlanmıyordu. Şimdi `$state.snapshot` kullanılıyor.
    - `VirtualList` yıkılırken `memoryKey`'in ilk değerini okuyordu (Svelte, yıkımda prop'un son *okunan* değerini verir). Çip kaldırılan listede konum kayboluyordu. Şimdi anahtar `$effect.pre` ile izleniyor.
- **Ölçüm:** `docs/perf/2026-11-22-links-and-state.md`.
  - Release soğuk açılış: son sayfayla 70–85 ms, Genel Bakış'la 79–90 ms (webview → ilk boyama).
  - Rota geçişi, çerçeve: 11–60 ms (debug).
- **Doğrulama:**
  - `pnpm check:all` temiz: core 624, app 109, CLI 31, i18n 22; vitest 269; svelte-check 0/0.
  - Paket denetimi geçti.

**Sapmalar**

- **Segmented:** hiçbir seçenek seçili değilken (since aralığı) ilk düğme `tabindex=0` alır. Planda yoktu; aksi halde grup klavyeyle ulaşılamazdı.
- **Son sayfanın çıkışta yazılması:** planda yalnızca saklama vardı. Gizlenirken yazmak, pencere açıkken tepsiden çıkışta sayfayı kaybediyordu; çıkışta da yazılıyor. Bu yol canlı olarak denenmedi (tepsi menüsü otomasyonla tıklanmadı); kod yolu `RunEvent::Exit` içinde, çekirdek kapanmadan önce.
- Kurulu uygulama canlı deneme ve ölçüm için kullanıcı onayıyla kapatıldı ve sonra yeniden başlatıldı. Okumalar spool'dan alınır.
- ADR-075'teki uygulama tercihleri (kaynak `history.state`'te, bantların yalnızca en kısa pencerede bağlanması, konum belleği sınırı, `kv` sınırları, çıkışta yazma) kullanıcı onayı bekliyor; ADR "Önerildi".

**Açık konular**

- **Pencere geometrisi** de yalnızca gizlenirken yazılıyor. Pencere açıkken uygulamadan çıkılırsa boyut ve konum kaybolur. 18e öncesi davranış; kapsam dışı bırakıldı.
- **Çekmecenin "Kapat"ı** yeni bir geçmiş girdisi açar. Ardından tarayıcı "geri"si çekmeceyi yeniden açar. Önceki davranışla aynı; `history.back()` kullanmak, kaynağı olmayan (deep link) açılışlarda pencereden çıkardı.
- "Geri"nin adı geçmiş girdisinde saklanır; sonradan yeniden adlandırılan oturumda eski ad görünür.
- Grafik bantlarının klavye karşılığı yoktur; aynı pencereye kart ve Pencereler sayfasından ulaşılır (bilinçli).
- Düzeltmeler kurulu sürümde değil; yeni sürüm gerekli.

**Sonraki adıma notlar**

- Yeni bir liste `VirtualList`'e `memoryKey={hrefFor(route, param, toQuery(current))}` vermeli; filtre etkisinde `untrack(() => list?.reset())` kullanılmalı (bağlanma yeni filtre sayılmasın).
- Tarayıcı API'lerine (`history`, `postMessage`, `structuredClone`) giden reaktif değerler `$state.snapshot` ile düz nesneye çevrilmeli.
- Yeni bir ayrıntı sayfası `BackLink` ve `setItemName` kullanmalı; geri metinleri `back-to-*` anahtarlarındadır.
- Kendi adresini yerinde değiştiren bir sayfa (`replaceState`) sonra `reportPage()` çağırmalı.
- Paket payı: ilk yüklemede 10,6 KB, toplamda 57,4 KB.
