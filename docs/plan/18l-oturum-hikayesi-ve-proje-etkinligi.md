# Adım 18l — Oturum hikâyesi ve proje etkinliği

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18k | 1–2 oturum | ⬜ |

## Amaç

Oturum sayfasının grafiği "ne kadar"ın yanında "neden"i de göstersin: bağlam büyür, istek başına maliyet artar, compact olur, düşer. Proje sayfası seçilen aralığı izleyen bir etkinlik grafiği ve dal kırılımı kazansın.

## Kullanıcıyla kararlaştırılanlar (2026-11-24)

- Bu tema yapılır (bkz. 18k, dizinin kapsamı).
- **Oturum sayfası:** maliyet çubuklarının altına, aynı zaman ekseninde üç şey gelir: bağlam boyutu çizgisi, compact işaretleri, alt ajan şeridi.
- **Proje sayfası:** seçilen aralığı izleyen günlük maliyet çubukları (model ailesine göre yığılı) ve bir dal tablosu.
- Oturum başına tek dal saklandığı kabul edilir; tablo oturum düzeyindedir.
- Ayrı bir görsel tur yapılmaz; bu iki sayfanın grafikleri bu adımda iyileştirilir.
- (18h, 2026-11-24) Proje sayfasındaki 8 haftalık çubuklar aralık seçiciyi izlemez; bu karar değişmez.

## Önerilen kararlar (kullanıcı onayı bekliyor)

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

- [ ] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [ ] Ön keşif (salt-okunur, yalnızca sayı): çok `message` elemanlı `iterations` ve advisor olaylarının bağlam serisini ne kadar bozduğu.
- [ ] Çekirdek: bağlam serisi ve compact olayları; testler.
- [ ] Çekirdek: proje etkinlik serisi, dal tablosu, `branch` ve gün filtresi; testler ve benchmark.
- [ ] Sentetik üretici: compact ve bağlam.
- [ ] Oturum grafiği: üç şerit, ortak ipucu, klavye okuması.
- [ ] Proje ayrıntısı: etkinlik kartı, dal kartı, etiketler.
- [ ] Galeri, testler, düzen denetimi, ölçüm, `design-language.md`.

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

- [ ] Bağlam çizgisi, compact işaretleri ve alt ajan şeridi maliyet çubuklarıyla aynı zaman eksenindedir.
- [ ] İpucu aynı an için üç şeridin değerlerini verir; klavyeyle de okunur.
- [ ] Ham olayı kalmamış oturumda bağlam şeridi yerine not görünür; sayfa kaymaz.
- [ ] Etkinlik grafiğindeki çubukların toplamı başlıktaki maliyete eşittir.
- [ ] Dal tablosunun toplamı başlıktaki maliyete eşittir; bir dala tıklayınca listenin özet satırı o satırın değerini verir.
- [ ] Sorgular p95 ≤ 50 ms; paket bütçesi geçer.
- [ ] Düzen denetimi (TR ve EN, iki tema, üç boyut) taşma ve kayma bildirmez.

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

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
