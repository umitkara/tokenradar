# Adım 18i — Grafikler ve keşif

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18g | 1–2 oturum | ⬜ |

## Amaç

Grafikleri yalnızca bakılan şeyler olmaktan çıkarıp ayrıntıya inilen yüzeyler yapmak: ısı haritasından oturumlara, bir pencereden komşusuna, bir sekmeden o sekmenin dosyasına.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Bu tema yapılır (bkz. 18e, dizinin kapsamı).
- Genel Bakış grafiğinin aralık seçicisi 18g'de gelir (tempo ile birlikte); bu adım onun üstüne kurar.

## Önerilen kararlar (kullanıcı onayı bekliyor)

1. **Kapsamlı limit serisi:** Genel Bakış grafiğinde kapsamlı haftalık limit (ör. Fable) açıklamadan açılıp kapatılabilen üçüncü bir çizgi; varsayılan kapalı.
2. **Isı haritası hücreleri:** ok tuşlarıyla gezilir; Enter ya da tıklama, o hafta günü ve saat dilimindeki oturumları açar. Oturum listesi bunun için bir "hafta günü + saat" filtresi kazanır ve filtre etiket olarak görünür (kaldırılabilir).
3. **Çekmecede gezinme:** aynı limitin önceki ve sonraki penceresine düğmeler ve `←` `→` kısayolları.
4. **"Bu tepeyi ne oluşturdu" cümlesi:** çekmecede tek satır, "En büyük pay: Refactor the indexer (≈%31), üç oturum toplamın ≈%67'si." Değerler arka uçtan; yalnızca atıf varsa.
5. **Dışa aktarma etkin sekmeyi izler:** "Haftalık döngüler" sekmesinde döngü satırları (gün dilimleri, projeler, kapsamlı tepeler) çıkar; "Liste"de bugünkü pencere satırları. İletişim kutusu neyin çıkacağını ve satır sayısını söyler.
6. **Dışa aktarma alanları:** pencere dosyasına `confidence`, `stale`, `hit_at`; günlük dosyaya `≈` haftalık puan. JSON bir zarf kazanır (aralık, üretim anı, sürüm).
7. **Tek pencere dışa aktarması:** çekmeceden, o pencerenin payları (oturum, proje, pay, maliyet).
8. **Listede limit filtresi:** Pencereler "Liste" sekmesinde limite göre süzme (`WindowFilter.limit` arka uçta hazır).

## Önce oku

- `docs/plan/18g-haftalik-odak.md` devir notu (grafik aralık seçici)
- `docs/plan/17-pencereler-oruntuler-v0.2.md` devir notu (17a), `docs/plan/18d-duzen-denetimi.md` (çekmecede yükleme kayması)
- `docs/decisions.md`: ADR-066, ADR-067, ADR-070
- `docs/design-language.md`: zaman grafiği, ısı haritası, katkı grafiği
- `app/src/lib/chart/`, `app/src/pages/main/patterns/HeatGrid.svelte`, `windows/WindowDrawer.svelte`

## Kapsam

- **Genel Bakış grafiği:** kapsamlı limit serisi; noktaya tıklayınca o anın penceresi (18e'deki bant bağlantısının devamı).
- **Isı haritası:** klavye erişimi, hücreden oturumlara inme; okuma satırı odakla da güncellenir.
- **Gün içi dağılım ve model karışımı:** haftaya tıklayınca o haftanın penceresi; model karışımında pay yerine mutlak maliyet görünümü (anahtar).
- **Pencere çekmecesi:** önceki/sonraki, tepe cümlesi, tek pencere dışa aktarması; 18d'den kalan yükleme kayması.
- **Dışa aktarma:** sekmeyi izleme, yeni alanlar, JSON zarfı.
- **Pencereler listesi:** limit filtresi.
- **Çekirdek:** oturum filtresinde hafta günü ve saat; komşu pencere kimlikleri; tepe cümlesinin alanları; döngü dışa aktarması.

## Kapsam dışı

- Grafikte yakınlaştırma ve kaydırma (uPlot `drag`): aralık seçici yeterli sayılır.
- PDF ya da görüntü dışa aktarma.
- İki haftayı seçip yan yana karşılaştırma (tempo görünümü bunu karşılar).
- Görsel düzeltmeler: eksen etiketleri, hizalama, şerit (18j).

## Görevler

- [x] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [x] Çekirdek: oturum filtresinde hafta günü ve saat (yerel saat dilimi), testler.
- [x] Çekirdek: `get_window`'da komşular ve tepe cümlesi alanları.
- [x] Çekirdek: döngü dışa aktarması, yeni alanlar, JSON zarfı; `export.ftl`.
- [x] Genel Bakış: kapsamlı seri ve açıklama anahtarı.
- [x] Isı haritası: odaklanabilir hücreler, gezinme, bağlantı.
- [x] Oturum listesi: hafta günü ve saat filtresi etiketi.
- [x] Çekmece: gezinme, cümle, dışa aktarma, yükleme kayması.
- [x] Model karışımı: mutlak görünüm; haftaya tıklama.
- [x] Pencereler listesi: limit filtresi.
- [x] Galeri, testler, `design-language.md`, ölçüm.

## Teknik notlar ve tuzaklar

- Isı haritası 168 hücredir; hepsini sekme sırasına koymak klavyeyi kilitler. Tek sekme durağı ve ok tuşlarıyla gezinme (grid deseni, `VirtualList`'teki gibi).
- Isı haritası yerel takvim saatiyle, haftalık döngüler sıfırlanmaya hizalı 24 saatlik dilimlerle çalışır; bir hücreden açılan oturum listesi hücrenin tanımını kullanmalı (aynı `LocalZone`).
- Oturumlar gece yarısını ve saat sınırını aşar; "o saatte etkin olan" ile "o saatte başlayan" farklı sonuç verir. Isı haritası `usage_5m` dilimlerinden toplandığı için filtre de "o dilimde kullanımı olan oturumlar" olmalı.
- Kategorik renk dört tanedir (`CONTRIB_SESSIONS = 4`); üçüncü grafik çizgisi yeni bir renk değil, var olan seri token'larından biri olmalı ve `tokens.test.ts` kontrast denetiminden geçmeli.
- Tepe cümlesi atıf yoksa ya da pencere tahminiyse gösterilmez; `≈` taşır.
- JSON zarfı biçim kırılmasıdır; `CHANGELOG`'da belirtilir.

## Kabul kriterleri

- [x] Isı haritası yalnızca klavyeyle okunur ve bir hücreden oturumlara inilir; açılan listedeki toplam, hücrenin değeriyle eşleşir.
- [x] Çekmecede önceki ve sonraki pencereye geçilir; içerik gelince düzen kaymaz.
- [x] Her sekmenin dışa aktardığı dosya, ekranda görünen satırları içerir.
- [x] Yeni grafik çizgisi iki temada kontrast denetiminden geçer.
- [x] Sorgular p95 ≤ 50 ms; paket bütçesi geçer.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only windows,patterns,overview
```

## Devir notu

**Yapılanlar** (2026-11-24)

- **Çekirdek:**
  - Oturum filtresinde `slot` (yerel hafta günü + saat, `LocalZone`). Filtre açıkken maliyet ve token yalnızca o dilimi sayar; liste toplamı ısı haritası hücresini tutar (yaz saati geçişi dahil, testle).
  - `get_window`: `previous`/`next`, `cause` (`PeakCause`: en büyük oturumun payı ve puanı, en büyük üç oturumun payı), `hit_at`.
  - Dışa aktarma: `ExportRequest::Weeks` ve `::Window`, pencere dosyasına `confidence`/`stale`/`hit_at`, günlük dosyaya `≈` haftalık puan, bütün JSON'larda zarf (`JSON_FORMAT = 2`), `row_count` ve `export_rows` komutu.
  - `week_pace` açık kapsamlı limitleri (`PaceScoped`) taşır; yeni `scoped_series` ve `window_limits` komutları.
  - `MixWeek`: en çok örtüşen haftalık pencerenin kimliği ve kendi tarihleri.
- **Arayüz:**
  - Isı haritası ARIA ızgarası (tek sekme durağı, oklar, Home/End, Ctrl+Home/End); hücre oturumlara iner.
  - Oturum listesi: saat dilimi etiketi (`FilterChip`, `SinceChip` de onu kullanır); etki sütunu ve sıralaması filtre açıkken gizli.
  - Çekmece: önceki/sonraki (←/→), tepe cümlesi, tek pencere dışa aktarması, altta sabit eylem satırı; yeni pencere yerinde yüklenir. "Kapat" ilk açan sayfaya döner (`nav.svelte.ts`).
  - Genel Bakış: kapsamlı çizgi her aralıkta, lejanttaki `LegendToggle` ile (`scoped=1`). Tempo grafiğine tıklama en yakın çizginin penceresini açar.
  - Model karışımı: pay/maliyet ölçeği (`mix=cost`); haftaya tıklama pencereyi açar, okuma satırı pencerenin tarihlerini söyler.
  - Pencereler: "Liste"de limit seçici; dışa aktarma açık sekmeyi izler; iletişim kutusu kapsamı ve satır sayısını söyler.
  - Çekmece ve Genel Bakış'ın 7/30 gün grafiği tembel yüklenir (ilk yükleme bütçesi).
- **Testler:** Rust `queries/tests/drilldown.rs` (saat dilimi, komşular, tepe cümlesi, zarf, satır sayısı, kapsamlı seriler, limit seçenekleri, karışım penceresi). vitest 313: filtreler, ısı haritası bağlantısı, `windowsExport`, nav kökeni, `chartOf` kapsamlı çizgi, tempo katmanları, Genel Bakış sorgusu.
- **Galeri:** kapsamlı çizgi (tempo ve 7/30 gün), saat dilimli oturum listesi, çekmecede tepe cümlesi ve gezinme.
- **Belgeler:** ADR-079 (kabul edildi), `design-language.md` ("Grafiklerden keşif", dışa aktarma, `--series-3` kullanımı), `CHANGELOG.md` (JSON zarfı kırılma olarak), `docs/perf/2026-11-24-charts-drilldown.md`.

**Doğrulama**

- `pnpm check:all` temiz. `cargo test --workspace`: core 658, app 109, CLI 29, i18n 16. vitest 313.
- `cargo bench -p tokenradar-core --bench queries`: bütün sorgular 50 ms p95 içinde. Yeni: saat dilimli liste 14,9 ms, `window_limits` 0,02 ms, `scoped_series` 1,3 ms. En yavaşı `list_sessions/page2` 36,4 ms.
- Paket: ilk yükleme 98,3 / 100 KB, toplam 209,2 / 240 KB, panel 46,7 / 60 KB.
- Düzen denetimi: Pencereler, Örüntüler, Genel Bakış; 3 boyut × TR/EN × iki tema, 0 bulgu. Örüntüler'deki tek kayma `main`'de de var.

**Sapmalar**

- Doğrulamadaki `--only windows,patterns,overview` hiçbir durum seçmiyor: betik `--only`'yi tek metin olarak arıyor. Sayfalar ayrı ayrı koşuldu.
- Taşınabilir kopyada limit okuması olmadığı için yeni durumlar uygulamada değil, galeride (Vite + Playwright, TR/EN) kontrol edildi.
- Tepe cümlesine puan eklendi (kullanıcı kararı, ADR-079): "≈31 puan aldı, kullanımdaki payı ≈%35".

**Açık konular**

- Örüntüler'de ölçü değişiminde kartlar yeniden yerleşiyor (kayma skoru 0,16–0,24). Önceden vardı; 18j'ye aday.
- Kapsamlı lejant düğmesi açıkken `--text-1`, diğer lejant öğeleri `--text-2`: açık/kapalıyı gösteriyor, ama yan yana daha kalın görünüyor. 18j'de bakılabilir.
- Galeri kataloğunda `gallery-sessions` iki kez tanımlı (Adım 16a'dan beri); konsolda Fluent uyarısı.
- Debug uygulaması açılışta `bindings.ts`'i yeniden yazıyor; başka dala geçip debug uygulamasını çalıştırınca dosya değişmiş kalıyor.
- İlk yükleme payı 1,7 KB. Genel Bakış'a yeni şeyler tembel yüklenmeli.

**Sonraki adıma notlar (18j)**

- Kapsamlı çizgi `--series-3` ile çizilir; oturum maliyet grafiğinde Fable da aynı token'ı kullanıyor. İki grafik aynı sayfada yan yana gelirse anlam çakışmaz (ikisi de Fable), ama başka bir kapsamlı limit (yüzey) eklenirse renk yeniden düşünülmeli.
- Model karışımında takvim haftası ile sıfırlamadan sıfırlamaya pencere farklıdır; tıklama en çok örtüşen pencereyi açar ve tarihlerini söyler.
