# Adım 18l — Oturum hikâyesi ve proje etkinliği

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18k | 1–2 oturum | 🟨 18l-a ✅, 18l-b ⬜ |

## Amaç

Oturum sayfasının grafiği "ne kadar"ın yanında "neden"i de göstersin: bağlam büyür, istek başına maliyet artar, compact olur, düşer. Proje sayfası seçilen aralığı izleyen bir etkinlik grafiği ve dal kırılımı kazansın.

## Kullanıcıyla kararlaştırılanlar (2026-11-24)

- Bu tema yapılır (bkz. 18k, dizinin kapsamı).
- **Oturum sayfası:** maliyet çubuklarının altına, aynı zaman ekseninde üç şey gelir: bağlam boyutu çizgisi, compact işaretleri, alt ajan şeridi.
- **Proje sayfası:** seçilen aralığı izleyen günlük maliyet çubukları (model ailesine göre yığılı) ve bir dal tablosu.
- Oturum başına tek dal saklandığı kabul edilir; tablo oturum düzeyindedir.
- Ayrı bir görsel tur yapılmaz; bu iki sayfanın grafikleri bu adımda iyileştirilir.
- (18h, 2026-11-24) Proje sayfasındaki 8 haftalık çubuklar aralık seçiciyi izlemez; bu karar değişmez.

## Kullanıcıyla kararlaştırılanlar (2026-11-30, ADR-083)

Aşağıdaki 11 öneri olduğu gibi onaylandı. Ek kararlar:

- **Aynı anda düşen istekler:** bağlamı büyük olan alınır (advisor koruması, şema değişmez).
- **Dal tablosu:** "Diğer N dal" satırı tıklanamaz.
- **`HEAD` "Dal yok" sayılır**, tabloda da süzgeçte de. Gerçek veride ana oturumların yaklaşık üçte biri `HEAD` taşıyor; Claude Code git deposu dışındaki klasörde bunu yazıyor.
- **Adım ikiye bölünür:**
  - 18l-a: çekirdek, yani sorgular, süzgeçler, üretici ve benchmark.
  - 18l-b: iki sayfanın arayüzü.

1. **Bağlam boyutunun tanımı:** bir isteğin `input + cache_read + cache_w5m + cache_w1h` toplamı, yani o istekte modele gönderilen bağlam.
   - Yalnızca ana oturumun istekleri sayılır; alt ajanların kendi bağlamı vardır.
   - Ölçümdür, `≈` taşımaz.
   - Her dilimde o dilimin son isteğinin değeri çizilir (bağlam bir durumdur, toplam değil).
2. **Eksen token cinsindendir** ("120 bin"). Yüzde yazılmaz: bağlam penceresinin boyutu transcript'te yoktur.
3. **Compact işaretleri:**
   - Bağlam şeridinde, kendi anında dikey bir işaret; tepesi compact öncesi token değerindedir (`pre_tokens`), böylece dilime sığmayan tepe de görünür.
   - Otomatik ve elle compact biçimle ayrışır (dolu ve içi boş işaret); ipucu sözle söyler.
   - Başlık okumalarına "Compact" sayısı eklenir.
4. **Alt ajan şeridi:**
   - Alt ajanlar çakışmayacak biçimde satırlara yerleştirilir; en çok 6 satır, fazlası "ve N alt ajan daha".
   - Çubuklar renk taşımaz (oturum şeridi gibi `--text-2`); kimliği ad verir.
   - Tıklama, "Alt ajanlar" kartındaki satıra kaydırır ve onu vurgular (alt ajanın kendi sayfası yoktur).
5. **Tek ipucu:** imleç hangi şeritte olursa olsun aynı an için maliyet, bağlam ve o anda çalışan alt ajanlar okunur.
6. **Ham olayı kalmamış oturum** (varsayılan 90 günden eski): bağlam şeridinin yerinde tek satırlık not durur. Maliyet çubukları ve alt ajan şeridi kalır.
7. **Proje etkinlik grafiği:**
   - Aralıktaki yerel günler, model ailesine göre yığılı; 92 günden uzun aralıkta haftalık çubuklar.
   - Kart, aralık seçicinin hemen altında, "Haftalık etki"nin üstündedir.
   - Köşesinde ölçü seçici: Maliyet · Token.
8. **Güne tıklama** sayfadaki oturum listesini o güne süzer (kaldırılabilir etiket). Sayfanın aralığı değişmez.
9. **Dal tablosu:**
   - Aralıkta dal başına oturum, maliyet, token, son etkinlik; en pahalı 8 dal ve "Diğer N dal".
   - Dalı bilinmeyen oturumlar "Dal yok" satırındadır.
   - Satıra tıklama listeyi o dala süzer: `branch=` tam eşleşme, kaldırılabilir etiket.
10. **Dal notu:** kartın altında "Dal, oturumun son görülen dalıdır; oturum içinde dal değişirse maliyetin tamamı son dala yazılır."
11. **Renk:** yeni renk yok. Çubuklar aile renklerinde (`--series-2…5`); bağlam çizgisi nötr mürekkeptir (`--text-2`), çünkü kimlik değil büyüklük gösterir.

## Kullanıcıyla kararlaştırılanlar (2026-11-30, 18l-b)

- **Bağlam çizgisi basamaklıdır** ve isteksiz kovalardan son değeri taşır; ipucu taşınan değeri belirtir.
- **URL biçimi:** `branch=<ad>`, "Dal yok" için `branch=-`, `span=<baş>-<son>` (ms).
- **Klavye:** ← → bir kova ya da çubuk, Home/End uçlar.
- **Paket aşımı:** ana pencere yalnızca etkin dilin metinlerini taşır, öbürü dil değişince yüklenir (ADR-084).

## Önce oku

- `docs/plan/18k-eylemler-ve-eksik-sayilar.md` devir notu
- `docs/plan/16-oturumlar-ve-projeler.md` devir notu (16a: zaman çizelgesi; 16b: proje ayrıntısı)
- `docs/data-sources.md`: S3 tuzak 9 (`iterations` ve advisor), tuzak 11 (`--resume` kopyaları), compact sınırı
- `docs/decisions.md`: ADR-020, ADR-026, ADR-054 (compact), ADR-068, ADR-069, ADR-078
- `docs/design-language.md`: oturum maliyet grafiği, oturum şeridi, proje ayrıntısı
- `app/src/pages/main/sessions/CostBars.svelte`, `app/src/lib/chart/Chart.svelte` (şerit ve ipucu)
- `crates/tokenradar-core/src/queries/{sessions,projects,zone}.rs`
- `crates/tokenradar-core/src/store/migrations/0002_compact_events.sql`

## Kapsam

- **Çekirdek:**
  - `get_session`: bağlam serisi (zaman çizelgesinin kovalarında), compact olayları, ham olay kapsamı bilgisi.
  - Proje etkinlik serisi (gün ya da hafta, aile başına) ayrı komutla.
  - Proje dal tablosu.
  - Oturum filtresinde `branch` (tam eşleşme, "dal yok" dahil) ve tek gün.
  - Sentetik üretici: compact olayları ve büyüyen bağlam.
- **Arayüz:**
  - Oturum grafiği: maliyet çubukları, bağlam şeridi, compact işaretleri, alt ajan şeridi; ortak ipucu.
  - Proje ayrıntısı: etkinlik kartı, dal kartı, gün ve dal etiketleri.
  - Yükleme yer tutucuları her şeridin satırını taşır.
- **Belgeler:** ADR, `design-language.md`, `docs/perf/`.

## Kapsam dışı

- Çift eksenli grafik: şeritler ayrı ölçekli ayrı panellerdir.
- Bağlam yüzdesi; auto-compact eşiğinin çizilmesi (ADR-054: oran gösterilmez).
- Olay başına dal (şema değişikliği ve yeniden okuma gerektirir).
- Oturum grafiğinde aralık seçme (18m'de de yok).
- Projeleri karşılaştırma; Örüntüler sayfasında proje filtresi.
- Alt ajan için ayrı sayfa.

## Görevler

- [x] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [x] Ön keşif (salt-okunur, yalnızca sayı): çok `message` elemanlı `iterations` ve advisor olaylarının bağlam serisini ne kadar bozduğu.
- [x] Çekirdek: bağlam serisi ve compact olayları; testler.
- [x] Çekirdek: proje etkinlik serisi, dal tablosu, `branch` ve gün filtresi; testler ve benchmark.
- [x] Sentetik üretici: compact ve bağlam.
- [x] Oturum grafiği: üç şerit, ortak ipucu, klavye okuması.
- [x] Proje ayrıntısı: etkinlik kartı, dal kartı, etiketler.
- [x] Galeri, testler, düzen denetimi, ölçüm, `design-language.md`.

## Teknik notlar ve tuzaklar

- **`iterations` şişirmesi.** Birden çok `message` elemanı taşıyan kayıtta üst düzey `usage` toplamdır; o isteğin bağlamı olduğundan büyük görünür (data-sources S3, tuzak 9). Nadir, ama tek bir kayıt sahte bir tepe çizer. Ön keşif sıklığı ölçer.
- **Advisor olayları ayrı satırdır** ve küçük bir "bağlam" taşır (ADR-026). Veritabanında advisor olayını ayıran sütun yok; dilimin son isteği advisor ise çizgi çöker. Ön keşif buna göre karar verir. Şema değişikliği gerekirse ayrı ADR ve kullanıcı onayı ister.
- **Yalnızca ana oturum.** Bağlam sorgusu ağacı değil, ana oturumun kendi `session_id`'sini süzer.
- **`--resume` ile açılan oturum** yüksek bir bağlamla başlar; bu doğrudur, hata değildir.
- **Compact olayları `session_uuid` ile bağlıdır**, hesap sütunu yoktur. `pre_tokens` boş olabilir: işaret tabanda çizilir, ipucu değeri yazmaz.
- **Genişleyen kovalar.** Zaman çizelgesi 1.500 kovadan sonra genişler; bağlam aynı kovalarda örneklenir, compact işaretleri kendi anlarında kalır.
- **Canlı oturum** en çok 10 sn'de bir yenilenir; grafik yeniden çizilirken imleç ve ipucu durumu korunmalı.
- **Çok alt ajanlı oturumlar** (yüzün üstünde olabilir): yerleştirme sıralı tek geçiştir; DOM öğesi sayısı 6 satırla sınırlıdır.
- **Paket.** Oturum ayrıntısı Oturumlar sayfasının parçasıysa ilk yüklemeye girer (pay 1,4 KB). Yeni grafik kodu, çekmece gibi tembel yüklenir. Önce ölç.
- **Yerel gün.** Etkinlik serisi `LocalZone` ile toplanır (ısı haritasındaki gibi; yaz saati geçişi testle).
- **"Tümü" aralığı** yılları kapsayabilir; haftalık kovalarla çubuk sayısı sınırlı kalır.
- **Boyama bütçesi.** `get_project` başlığı bekletmemeli; etkinlik serisi ve dal tablosu ayrı gelir (18h: veriyle boyama en kötü 44 ms, bütçe 100).
- **Dal adları büyük-küçük harfe duyarlıdır.** "Dal yok" için URL değeri, ADR-068 ve ADR-069'daki filtre biçimine uymalı.
- **Etki sütunu.** Gün filtresi açıkken etki gösterilmez (saat dilimi filtresindeki gibi: pay güne bölünmez); dal filtresinde gösterilir.
- **Dışa aktarma.** Dal ve gün filtresi açıkken dosya aynı kümeyi vermeli; iletişim kutusunun kapsam satırı filtreyi söyler.
- **Yer tutucu.** Yeni bir yükleme yer tutucusu, yerini alan içeriğin her satırını taşımalı (18j notu).

## Kabul kriterleri

- [x] Bağlam çizgisi, compact işaretleri ve alt ajan şeridi maliyet çubuklarıyla aynı zaman eksenindedir.
- [x] İpucu aynı an için üç şeridin değerlerini verir; klavyeyle de okunur.
- [x] Ham olayı kalmamış oturumda bağlam şeridi yerine not görünür; sayfa kaymaz.
- [x] Etkinlik grafiğindeki çubukların toplamı başlıktaki maliyete eşittir.
- [x] Dal tablosunun toplamı başlıktaki maliyete eşittir; bir dala tıklayınca listenin özet satırı o satırın değerini verir.
- [x] Sorgular p95 ≤ 50 ms; paket bütçesi geçer.
- [x] Düzen denetimi (TR ve EN, iki tema, üç boyut) taşma ve kayma bildirmez.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core --bench queries
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only session
node scripts/audit-layout.mjs main --only project
```

## Devir notu

### 18l-a — çekirdek (2026-11-30)

**Yapılanlar**

- **Kararlar:** ADR-083. Önerilerin hepsi kullanıcı kararı. Bunlara ek olarak `HEAD` "Dal yok" sayılır, "Diğer N dal" tıklanamaz ve adım ikiye bölündü.
- **Ön keşif** (salt-okunur, yalnızca sayım; gerçek sayılar git'e yazılmadı):
  - Bugünkü transcript'lerde çok `message` elemanlı `iterations` ya da `advisor_message` yok.
  - Veritabanında aynı oturumda aynı anda düşen olay çiftleri çok nadir.
  - Karar: şema değişmez. Aynı anda düşen isteklerde büyük bağlam alınır.
- **`get_session`** (`queries/sessions.rs`):
  - `context`: ana oturumun kendi istekleri, zaman çizelgesinin kovalarında (genişlemiş kovalar dahil), kovanın son isteği.
  - `context_coverage`: `full`, `partial` ya da `none`. Ham olay sayısı ile `usage_5m.events` karşılaştırılır.
  - `compacts`: an, tetik ve `pre_tokens`.
  - `SubagentRow.lane`, `subagents_unplaced`, `SUBAGENT_LANES` (6).
- **Yeni sorgular** (`queries/activity.rs`):
  - `project_activity`: yerel gün; etkin aralık 92 günü aşınca pazartesi haftası. Aileye göre yığılı, çubuklar aralığa kırpılmış ve bitişik. Açık aralık projenin ilk kullanımından başlar.
  - `project_branches`: en pahalı 8 dal, `other` ve `no_branch`.
  - Uygulama komutları: `get_project_activity` ve `get_project_branches`.
- **`SessionFilter`:**
  - `branch: Option<BranchFilter>`: `no_branch` ya da `named`. `HEAD`, boş dal ve `NULL` "dal yok"tur (`no_branch_sql`).
  - `span: Option<TimeRange>`: `range` ile kesişir (`effective_range()`). `shows_impact()` saat ya da gün süzgecinde yanlış döner.
  - Dışa aktarma aynı kümeyi verir. `span` açıkken pay sütunu yazılmaz ve zarfın `range` alanı kesişimdir.
- **Sentetik üretici:**
  - Ana oturumun bağlamı oturuma özgü bir adımla büyür. 160 bin token'ı aşınca compact olur; her beşinci oturum elle.
  - Dallar: `main`, `feat/*`, `fix/*`, `HEAD` ve dal yok.
  - Rastgele sayı akışı değişmedi. `Summary.compacts` eklendi.
- **Galeri:** `pages/gallery/sessions.ts` yeni alanları boş değerlerle taşıyor. Gerçek örnek veri 18l-b'de.

**Doğrulama**

- `cargo test --workspace`: çekirdek 678 test (7'si yeni, `queries/tests/story.rs`), uygulama 110.
- `clippy -D warnings`, `fmt`, `pnpm -C app check` temiz.
- Bağlamalar yenilendi (`UPDATE_BINDINGS=1 cargo test -p tokenradar-app bindings_are_fresh`).
- `cargo bench --bench queries`: bütün sorgular p95 ≤ 50 ms. Ayrıntılar `docs/perf/2026-11-30-session-story-core.md` içinde.
  - İlk sürümde `get_session` 36,8 ms'ye çıkmıştı, çünkü `usage_5m` hesapsız süzülünce tablo taranıyordu. Düzeltmeden sonra 0,44 ms.
- Testlerin kapsadığı durumlar:
  - yaz saati geçişinde 23 saatlik yerel gün;
  - çubuk toplamı = başlıktaki maliyet;
  - dal tablosu toplamı (maliyet ve oturum) = başlık;
  - "Dal yok" ve adlı dal süzgecinin toplamı = tablo satırı;
  - budamadan sonra kısmi ve boş kapsam;
  - genişlemiş kovalar;
  - alt ajan satırlarının yeniden kullanımı ve taşma;
  - büyük-küçük harf duyarlı dal adı.

**Sapmalar**

- **`HEAD`** (kullanıcı kararı): plan yalnızca boş dalı "Dal yok" sayıyordu. Gerçek veride ana oturumların yaklaşık üçte biri `HEAD` taşıyor; bunlar git deposu dışındaki klasörler.
- **Gün süzgeci `span` olarak tasarlandı:** yerel tarih değil, çubuğun çekirdekten gelen sınırları. Böylece haftalık çubuğa tıklama da aynı süzgeçle çalışır ve arayüz takvim hesabı yapmaz.
- **Alt ajan yerleşimi çekirdekte yapılır:** plan bunun yerini belirtmiyordu. "UI'da hesaplama yok" kuralı nedeniyle burada.
- **Etkinlik grafiğinin başlangıcı:** belirli bir aralıkta çubuklar aralığın başından başlar, ama hesabın ilk kullanımından önceye gitmez. Bu, 1970'ten başlayan bir aralığın saat dilimini on yıllarca yoklamasını önler.

**Açık konular (18l-b için)**

- **Arayüzün tamamı:** oturum grafiğinin üç şeridi ve ortak ipucu, proje etkinlik ve dal kartları, gün ve dal etiketleri, URL biçimi, yer tutucular.
- **Ölçümler:** galeri, düzen denetimi, paket ölçümü ve `design-language.md`.
- **Etki sütunu:** `span` açıkken etki sütunu ve "etki" sıralaması gizlenmeli. Bugün `filter.ts` bunu yalnızca `slot` için yapıyor. `SessionFilter.shows_impact()` çekirdekteki karşılığıdır.
- **Liste sorgusu etki değerini yine hesaplıyor:** saat ve gün süzgecinde `weekly_percent` dolu geliyor; saat süzgecinde de böyleydi. Arayüz bu değeri göstermemeli.

**18l-b'ye notlar**

- **URL önerisi:** `branch=` için ad, "Dal yok" için `branch=-` (git dal adı `-` olamaz). `span=<from>-<to>` ms cinsinden ya da çubuğun başlangıç anı. Biçim ADR-068'deki kurallarla yazılmalı.
- **Bağlam kovaları:** `context[i].at` zaman çizelgesi kovalarının başlangıcıdır. İstek olmayan kovada nokta yoktur; çizgi orada kesilmeli mi yoksa son değeri taşımalı mı, karar verilmeli (bağlam bir durumdur).
- **Compact anı** kova ortasına düşebilir: işaret kovaya değil kendi anına çizilmeli.
- **Sentetik veritabanı:** compact ve bağlam görmek için yeniden üretilmeli (`gen_synthetic --end-now`). Eski veritabanlarında bağlam serisi var, compact yok.

### 18l-b — arayüz (2026-11-30)

**Yapılanlar**

- **Kararlar:** dört kullanıcı kararı (yukarıda), ADR-084.
- **Oturum grafiği** (`sessions/StoryChart.svelte`, `CostBars.svelte`'nin yerine, tembel):
  - Tek canvas: maliyet çubukları, basamaklı bağlam çizgisi, compact işaretleri (dolu otomatik, içi boş elle; tepe `pre_tokens`), en çok 6 alt ajan satırı.
  - Ortak ipucu bir zaman damgasına bağlı, canlı yenilemede kapanmaz. Klavye ← → Home End Escape; Enter ilk çalışan alt ajana gider. `aria-live` okuma.
  - Kapsam `none` iken şeridin yerinde aynı yükseklikte not; `partial` iken kartta not.
  - Alt ajan çubuğu "Alt ajanlar" kartındaki satıra kaydırır ve odaklar.
  - Yerleşim sabitleri ve okuma yardımcıları `sessions/view.ts`'te (`STORY`, `storyLayout`, `contextAt`, `axisCount` …).
  - Başlık okumalarına "Compact" eklendi.
- **Proje ayrıntısı:**
  - Etkinlik kartı (`projects/ActivityChart.svelte`, tembel): aileye göre yığılı, maliyet · token seçicisi, tıklama listeyi `span` ile süzer. En yeni çubuk her zaman etiketli.
  - Dallar kartı: 8 dal bağlantı, "Diğer N dal", "Dal yok", not.
  - İki kartın verisi `get_project`'i beklemeden paralel gelir (`loadSide`), yer tutucular aynı yükseklikte.
- **Oturum listesi:** `filter.ts`'e `branch` ve `span`, URL'de yazılıp okunur; `showsImpact` saat ve gün süzgecinde etkiyi gizler. Gün ve dal etiketleri. Dışa aktarmanın kapsam satırı günü söyler.
- **Dil parçaları (ADR-084):** `pages/main/catalog-{en,tr}.ts`, `initI18nLazy`, `boot()` artık `Promise` döner; `check-bundle-size.mjs` büyük dil parçasını sayar.
- **`ChartTooltip`:** boş değerli satır artık fazladan ızgara satırı açmıyor (önceden var olan hata; not satırları iki satır yükseklik alıyordu).
- **Galeri:** oturumda bağlam serisi, otomatik ve elle compact, ikinci alt ajan satırı ve bir yerleşmeyen alt ajan; projede 30 günlük etkinlik ve dal örneği.

**Doğrulama**

- `pnpm check:all` temiz: Rust 678 + 110 test, frontend 353 test (yeni: `lib/i18n/lazy.test.ts`, `filter.test.ts` dal/gün, `sessions/view.test.ts` şeritler ve eksen, `projects/view.test.ts` etkinlik).
- Paket: ilk yükleme 94,2 KB, toplam 230,2 KB, panel 47,8 KB. Ayrıntılar `docs/perf/2026-11-30-session-story-ui.md` içinde.
- Bench yeniden koşulmadı: çekirdek bu bölümde değişmedi, 18l-a ölçümleri geçerli.
- Düzen denetimi: oturum ayrıntısı 0 bulgu; proje ayrıntısında yalnızca 900×600'de gömülü listedeki tasarım gereği başlık kısaltmaları. Kayma yok.
- Elle (taşınabilir kopya, CDP): gün ve dal tıklamalarında özet satırı çubuk ve tablo satırıyla aynı; tablo ve etkinlik toplamları başlıkla 0,01 $ yuvarlama farkı içinde.

**Sapmalar**

- **Paket bütçesi** ilk denemede aşıldı (101,5 KB). Kullanıcı kararıyla dil parçalarına geçildi (ADR-084).
- **Şeritler arası boşluk** 14 px yerine 18 px: düzen denetiminde bağlam ekseninin üst etiketi maliyet ekseninin "0" etiketine değiyordu.

**Açık konular**

- `locales/en/gallery.ftl` içinde `gallery-sessions` iki kez tanımlı (13. ve 19. satır); galeride konsol hatası verir. Bu adımdan önce de vardı.
- Liste sorgusu saat ve gün süzgecinde `weekly_percent`'i hâlâ hesaplıyor. Arayüz göstermiyor; çekirdekte atlanabilir.
- Galerideki gömülü proje listesi URL'yi izlemez (`query=""`); gün ve dal etiketleri galeride görünmez, gerçek uygulamada denetlendi.
