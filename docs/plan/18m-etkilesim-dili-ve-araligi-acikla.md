# Adım 18m — Etkileşim dili ve "aralığı açıkla"

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18l | 1–2 oturum | ⬜ |

## Amaç

Bütün grafikler aynı üç soruya aynı biçimde cevap versin: üzerine gelince değer, tıklayınca ayrıntı, klavyeyle de aynısı. Limit grafiğinde bir aralık seçilip "bu sıçramayı ne oluşturdu" sorusu cevaplansın.

## Kullanıcıyla kararlaştırılanlar (2026-11-24)

- Bu tema yapılır (bkz. 18k, dizinin kapsamı).
- **Etkileşim dili tekleştirilir:** üzerine gelme, tıklama ve klavye her grafikte aynı kurala uyar.
- **"Aralığı açıkla":** limit grafiğinde sürükleyerek bir aralık seçilir. O aralıkta limitin kaç puan arttığı (ölçüm) ve oturumların o aralıktaki maliyet sıralaması gösterilir.
- **18i'deki "sürükleme yok" maddesi bu amaçla geri alınır.** Yakınlaştırma ve kaydırma yine yoktur.
- **Gün içi aralıkta oturum başına puan gösterilmez:** atıf 24 saatlik dilimlerde yapılır (ADR-064).
- Ayrı bir görsel tur yapılmaz; dokunulan grafikler bu adımda iyileştirilir.

## Kullanıcıyla kararlaştırılanlar (2026-12-04)

Aşağıdaki öneriler 2026-12-04'te kullanıcı tarafından onaylandı. Değişen maddeler "(2026-12-04)" ile işaretli; gerekçe ADR-085'te.

1. **Üzerine gelme kuralı:**
   - Zaman eksenli grafiklerde yüzen ipucu (çizim alanının üstüne ya da altına sabit, 18j).
   - Kategorik grafiklerde (ısı haritası, saat çubukları, hafta ve gün çubukları, karışım) grafiğin altında okuma satırı.
   - Tarayıcının `title` ipucu hiçbir grafikte değeri tek başına taşımaz.
   - Bugün `title`'a dayananlar (2026-12-04'te yeniden sayıldı): haftalık döngülerdeki gün çubukları ve büyüklük listesindeki pay. Proje hafta çubukları 18l'de ipucu ve klavyesi olan `ActivityChart` ile değişti. Eşik işaretlerinin değeri satırın metin sütununda zaten yazıyor.
   - **(2026-12-04)** Tablo hücresindeki küçük grafikler (haftalık döngülerdeki gün çubukları) okuma satırı yerine yüzen ipucu alır, çünkü satırın altına okuma satırı sığmaz. İpucu hem üzerine gelmede hem odakta açılır.
   - İstisna: kıvılcım çizgisi. Değer taşımaz, yön gösterir; sayılar satırın kendisindedir.
2. **Tıklama kuralı:** bir oturum kümesini ya da bir pencereyi temsil eden her işaret onu açar. Yeni bağlananlar:
   - Gün içi dağılım çubuğu → o saatin oturumları (haftanın her günü).
   - Haftalık döngülerdeki gün çubuğu → o 24 saatlik dilimin oturumları.
   - Oturum maliyet çubuğu bağlanmaz: tek oturumun bir dilimidir, açılacak bir şey yoktur.
3. **Klavye kuralı:** etkileşimli her grafik tek sekme durağıdır (ısı haritası deseni).
   - Kategorik grafiklerde oklar işaretler arasında gezer, Enter tıklamayla aynıdır.
   - **(2026-12-04)** Zaman grafiklerinde ←/→ imleci sabit bir zaman adımıyla oynatır: "Bu hafta" ve 7 gün görünümünde 1 saat, 30 günde 6 saat. PageUp/PageDown 1 gün, Home/End uçlara gider. Adımlar 5 dakikalık dilim sınırına oturur. Shift ile seçim genişler, Enter seçimi açıklar, Esc seçimi kaldırır. Plandaki "bir örnek" adımı bırakıldı: okumalar düzensiz geldiği için adım boyu bir dakika ile saatler arasında değişirdi.
   - Bu, 18e'deki "grafik bantlarının klavye karşılığı yoktur" tercihini değiştirir.
4. **"Aralığı açıkla"nın yeri:** Genel Bakış grafiği (üç aralıkta) ve çekmecedeki kullanım eğrisi. Oturum maliyet grafiğinde yoktur.
5. **Açıklama paneli** grafiğin altında, kartın içindedir.
   - **(2026-12-04)** Boşken yalnızca tek satırlık ipucu yer tutar: "Bir aralığı açıklamak için grafikte sürükleyin". Seçim bırakılınca panel sabit yükseklikte bir iskeletle açılır, veri gelince dolar. Bu kayma kullanıcının kendi eyleminden doğar; eşzamansız yüklemenin alttakileri itmesi (18j, R4) yine yoktur. Plandaki "panelin tamamının yeri baştan ayrılır" bırakıldı: Genel Bakış'ta çoğu zaman 200 px'e yakın boş alan kalırdı.
   - Birinci satır: aralık, iki uç okuma ve fark, aralıktaki API karşılığı maliyet. Örnek: "Per 14:10 – 17:40 · Haftalık limit %54 → %62 (+8 puan) · $212".
   - En çok harcayan 5 oturum: ad, proje, maliyet, aralıktaki maliyet payı. **(2026-12-04)** Panel hiçbir aralıkta oturum başına puan yazmaz, yalnızca maliyet payı yazar.
   - "Bu aralıktaki tüm oturumlar →" bağlantısı; × seçimi kaldırır.
   - Kapsamlı limit çizgisi açıksa onun farkı da yazılır.
6. **Seçim adreste durur** (`sel=`): listeye gidip dönünce seçim ve panel yerindedir.
7. **Farkın dürüstlüğü:**
   - Fark iki uçtaki okumadan gelir ve panel iki ucu da yazar; okumalar tam sayı olduğu için kısa aralıkta fark ±1 puan oynar.
   - Uçlardan biri tahminse fark `≈` taşır.
   - Aralıkta ya da uçta okuma boşluğu varsa fark yazılmaz, nedeni söylenir.
   - Panel "yalnızca bu bilgisayardaki Claude Code oturumları listelenir" notunu taşır: artışın bir kısmı başka yüzeylerden gelebilir.
   - **(2026-12-04) Reset'i geçen aralık:** fark pencere başına toplanır. Reset öncesindeki artış ile reset sonrasındaki artış toplanır; reset anı %0 sayılır. Panel "reset dahil" der. Reset öncesinin son okuması yoksa fark yazılmaz ve nedeni söylenir.
8. **Tıklama ile sürükleme:** 4 px'ten kısa hareket tıklamadır (bant ya da tempo çizgisi penceresini açar), uzunu seçimdir.
9. **Tempo görünümü ("Bu hafta"):** seçim bu haftanın çizgisine uygulanır. Panelde tek satırlık karşılaştırma: "Geçen hafta aynı aralıkta +3 puan".
10. **Oturum listesi kesin aralık kazanır.** Filtre satırında kaldırılabilir bir etiket görünür ("Per 14:10–17:40 ×").
    - **(2026-12-04)** 18l'de eklenen `span=<from>-<to>` parametresi yeniden kullanılır; yeni bir URL biçimi açılmaz. Gün içindeki bir aralıkta etiket saati de yazar.
    - Maliyet ve token yalnızca aralığı sayar; etki sütunu gizlenir (saat dilimi filtresindeki gibi).
11. **Görsel iyileştirme yöntemi 18j'deki gibidir:** adımın başında dokunulan grafiklerin görüntüleri çekilir, bulgu listesi sunulur, hangilerinin düzeltileceğine kullanıcı karar verir; düzeni değiştiren her düzeltme önce/sonra görüntüsüyle gelir.
    - Aday gözlemler (2026-11-24 görüntülerinden, asistanın okuması; kullanıcı onaylamadı):
      - tempo grafiğinde önceki dört haftanın çizgileri birbirinden ayırt edilmiyor;
      - çekmecede "Diğer oturumlar" alanı hâlâ baskın, tepe etiketi boşta duruyor;
      - ısı haritasının altında boş bir bant var;
      - gün içi dağılımın çubukları ince ve ölçeği yalnızca notta.

## Görsel bulgular (2026-12-04)

Görüntüler galeriden çekildi: sentetik veri; TR, açık ve koyu, 1180 ve 900 px. Görüntüler `%TEMP%\tr-18m\before` altında, git dışında. Kullanıcı hepsinin düzeltilmesine karar verdi.

- **G1, tempo:** önceki dört haftanın çizgileri ayırt edilmiyor. **Karar:** yalnızca "geçen hafta" adlı bir çizgi kalır; daha önceki haftaların hepsi "en düşük–en yüksek" bandına katılır.
- **G2, ısı haritası:** okuma satırının boş yeri bir bant gibi görünüyor. **Karar:** okuma satırı boşken en yoğun hücreyi yazar.
- **G3, gün içi dağılım:** çubuklar ince, ölçek yalnızca notta. **Karar:** çubuk çifti dilimin yaklaşık %70'ini doldurur, tepe çizgisinde bir ölçek etiketi durur, altında okuma satırı vardır.
- **G4, çekmece:** tepe etiketi ("≈%88") sol üstte boşta duruyor. **Karar:** etiket yığının tepesine hizalanır.
- **G5, çekmece:** %90 eşik çizgisi kırmızı değil gri görünüyor, limite takılma tonu yok. **Karar:** nedeni incelenip düzeltilir.
- **G6, model karışımı:** sıfıra yakın katmanın kenar çizgisi üstte ince bir çizgi bırakıyor. **Karar:** bu katmanın kenarı çizilmez.

## Önce oku

- `docs/plan/18l-oturum-hikayesi-ve-proje-etkinligi.md` devir notu
- `docs/plan/18i-grafikler-ve-kesif.md` (kapsam dışı maddesi, saat dilimi filtresi) ve `docs/plan/18e-baglantilar-ve-durum.md` (bant tıklaması, "… beri" çipi)
- `docs/decisions.md`: ADR-019 (hareket), ADR-060 (tam sayı okumalar), ADR-064 (atıf dilimleri), ADR-075, ADR-077, ADR-079
- `docs/design-language.md`: zaman grafiği, tempo grafiği, "Grafiklerden keşif", Örüntüler sayfası, kıvılcım çizgisi
- `app/src/lib/chart/{Chart,PaceChart}.svelte`, `chart/{model,pace,tooltip}.ts`
- `app/src/pages/main/patterns/HeatGrid.svelte` (klavye deseni)
- `crates/tokenradar-core/src/queries/{series,sessions,zone,lttb}.rs`

## Kapsam

- **Çekirdek:**
  - `explain_range(from, to)`: her limit çizgisi için iki uç okuma ve fark, aralıktaki maliyet, en çok harcayan oturumlar, önceki haftanın aynı aralığı.
  - Oturum filtresinde kesin aralık (`span`); saat dilimi filtresinde "haftanın her günü".
- **Grafik katmanı:** `Chart` ve `PaceChart` için ortak seçim (sürükleme ve klavye), imleç tuşları, canlı okuma satırı.
- **Arayüz:**
  - Açıklama paneli (Genel Bakış ve çekmece).
  - Oturum listesinde aralık etiketi.
  - `title`'a dayanan grafiklerde okuma satırı ya da ipucu; yeni tıklama bağlantıları; klavye gezinmesi.
  - Onaylanan görsel düzeltmeler.
- **Belgeler:** ADR, `design-language.md` (tek bir "Grafik etkileşimi" bölümü), `docs/perf/`.

## Kapsam dışı

- Yakınlaştırma ve kaydırma.
- Gün içi aralıkta oturum ya da proje başına puan.
- İki aralığı yan yana karşılaştırma.
- Oturum maliyet grafiğinde ve Örüntüler grafiklerinde aralık seçme.
- Tepsi panelindeki grafik.
- Renk paletinin ya da tipografinin değişmesi (tek tek token düzeltmeleri hariç).

## Görevler

- [x] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [x] Dokunulan grafiklerin görüntülerini çek; bulgu listesini kullanıcıya sun.
- [x] Çekirdek: `explain_range`, kesin aralık filtresi, gün bağımsız saat dilimi; testler ve benchmark.
- [x] Grafik katmanı: sürükleyerek seçim, tıklama eşiği, klavye imleci ve seçimi.
- [x] Açıklama paneli; adreste seçim; listeye bağlantı ve aralık etiketi.
- [x] Okuma satırları ve ipuçları (`title` yerine); yeni tıklama bağlantıları; klavye gezinmesi.
- [x] Onaylanan görsel düzeltmeler; önce/sonra görüntüleri (git dışında).
- [x] Galeri, testler, düzen denetimi, ölçüm, `design-language.md`.

## Teknik notlar ve tuzaklar

- **uPlot seçimi.** `cursor.drag` bugün kapalı (`x: false, setScale: false`). `x: true, setScale: false` seçimi çizer ama ölçeği değiştirmez; `setSelect` kancası aralığı verir. İki bileşen aynı kodu paylaşmalı.
- **Tıklama çakışması.** Bant tıklaması (18e) ve tempo çizgisi tıklaması (18i) sürüklemeyle aynı işaretçi olaylarını kullanır; eşik ikisini ayırır. Var olan tıklama testleri bozulmamalı.
- **Tempo ekseni görelidir.** x, hafta başından geçen süredir; seçim mutlak zamana çevrilirken bu haftanın başlangıcı eklenir, önceki hafta için o haftanınki.
- **Seyreltilmiş seri.** 30 günlük görünüm LTTB ile seyreltilir; uç değerler çizilen noktadan değil çekirdekten gelmeli, yoksa seyreltme farkı değiştirir.
- **Basamaklı okumalar.** Uç değer o andaki son okumadır; okuma boşluğunda değer yoktur (ADR-060).
- **Dilim sınırları.** Maliyet `usage_5m`'den gelir: aralık 5 dakikalık dilimlere yuvarlanır. Panel yuvarlanmış aralığı yazar ve liste aynı sınırları kullanır; toplamlar ancak böyle eşleşir.
- **Sürükleme sırasında sorgu atılmaz;** bırakınca atılır. Art arda seçimlerde eski yanıt yenisini ezmemeli (kuşak sayacı).
- **Tema ve dil değişimi** grafiği yeniden kurar; seçim korunmalı.
- **Klavye imleci.** uPlot `setCursor` ile sürülür; odak halkası çizim alanındadır. Grafik bugün `role="img"`; ekran okuyucu için okuma satırı `aria-live` olur.
- **Saat dilimi filtresi.** `WeekSlot.weekday` bugün zorunlu; gün bağımsız saat için isteğe bağlı olur ve URL biçimi ADR-079'u genişletir.
- **Gün çubukları takvim günü değildir.** Haftalık döngülerde günler sıfırlamaya hizalı 24 saatlik dilimlerdir; bağlantı kesin aralık taşır.
- **Okuma satırı her durumda yer tutar.** Sonradan gelen satır alttakileri iter (18j, R4).
- **Hareket yok** (ADR-019): seçim kutusu ve panel animasyonsuz gelir.
- **Paket.** Seçim ve klavye kodu grafik parçasındadır; ilk yüklemede 1,4 KB pay var, 18k ve 18l'den sonra yeniden ölçülmeli.
- **Kaplama içindeki panel.** Çekmecede altta sabit eylem satırı var; açıklama paneli onun altında kalmamalı (18j'de denetim betiğinin yapışkan çubuk kuralı değişti, elle bakılmalı).

## Kabul kriterleri

- [x] Hiçbir grafikte değer yalnızca tarayıcı ipucunda değildir; istisnalar `design-language.md`'de yazılıdır.
- [x] Etkileşimli her grafik klavyeyle okunur; Enter tıklamayla aynı yere götürür.
- [x] Sürüklenen aralığın paneli iki uç okumayı, farkı ve maliyeti yazar; "tüm oturumlar" bağlantısının özet satırı aynı maliyeti verir. (Panel ve liste aynı `session_totals`'ı aynı `span` ile çağırır; gerçek uygulamada uçtan uca ölçülmedi.)
- [x] Okuma boşluğu olan aralıkta fark yazılmaz. Tahmini uç oluşmaz, `≈` gerekmez: tahmini pencerenin okuması yoktur, boşluk olarak yazılır (ADR-085, uygulamada seçilenler; kullanıcı onayladı).
- [x] Seçim klavyeyle de yapılır ve Esc ile kalkar.
- [x] Bant ve tempo çizgisi tıklamaları eskisi gibi çalışır.
- [x] `explain_range` p95 ≤ 50 ms; paket bütçesi geçer; düzen denetimi kayma bildirmez. (Örüntüler'deki tek kayma `main`'de de var, 18i'den beri.)

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core --bench queries
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only overview
node scripts/audit-layout.mjs main --only windows
node scripts/audit-layout.mjs main --only patterns
```

## Devir notu

**Yapılanlar**

- **Çekirdek:**
  - `explain_range`: her limit için iki uç, pencere başına toplanan fark, reset sayısı, boşluk nedeni, maliyet, en pahalı 5 oturum, önceki haftanın aynı aralığı.
  - Saat dilimi filtresinde hafta günü isteğe bağlı (`slot=14`).
  - Testler ve benchmark (`explain_range/3h`, `/30d`, `list_sessions/hour_year`).
- **Grafik katmanı:** `chart/select.ts` (`RangeSelect`, saf yardımcılar ve testleri). `Chart` ve `PaceChart` aynı kodu kullanır: sürükleme, 4 px tıklama eşiği, klavye imleci, Shift seçimi, Enter, Esc, canlı okuma.
- **Arayüz:**
  - `ExplainPanel` Genel Bakış'ta (tembel `ExplainSlot` ile) ve çekmecede. Seçim adreste (`sel=`).
  - Oturum listesinde saatli aralık etiketi; panelden listeye `span` bağlantısı.
  - Gün içi dağılım: okuma satırı, saat bağlantısı, klavye.
  - Haftalık döngülerin gün çubukları: ipucu, 24 saatlik dilim bağlantısı, klavye.
  - Büyüklük listelerinde pay sütunu; `title` artık yalnızca tam sayıları tekrar eder.
  - Görsel düzeltmeler G1–G6.
- **Belgeler:** ADR-085'in "Uygulamada seçilenler" bölümü, `design-language.md` "Grafik etkileşimi" bölümü (eşik, tempo ve çekmece satırları güncellendi), `docs/perf/2026-12-04-explain-range.md`.

**Sapmalar ve onay bekleyenler**

- ADR-085 "Uygulamada seçilenler" maddelerini adımın sonunda ben önerdim, kullanıcı onayladı (2026-12-04). En önemlisi: kararın "tahmini uçta `≈`" maddesi uygulanacak bir durum bulmadı (kabul kriterinde not var).
- G5: 90 eşiği önceden de kırmızıydı (%60'ta 190,34,42 piksel); yalnızca küçültülmüş görüntüde gri görünüyordu. Yine de iki eşik tam güce alındı.

**Açık konular**

- **Paket payı dar:** ilk yükleme 97,1 / 100 KB, toplam 238,1 / 240 KB. Sonraki adım ilk yüklemeye kod eklerse önce yer açmalı (aday: Genel Bakış'ın alt kartlarını tembel yüklemek).
- **Önceden var olanlar (bu adımda dokunulmadı):**
  - Galeri özeti "Tepe %96 · takılmadı" diyor, oysa çekmecenin verisi %100'e ulaşıyor.
  - `gallery-sessions` anahtarı `locales/en/gallery.ftl`'de iki kez tanımlı.
  - Tempo grafiğinin gün çizgileri hafta başlangıcına görelidir, takvim gününe değil (ADR-077 gereği, ama 30 gün görünümüyle karşılaştırınca şaşırtabilir).
  - Örüntüler'de model karışımı kartı yüklenirken kayıyor (skor 0,0135).
  - Haftalık eşik günleri tablosunda rozetli satırlar ötekilerden yüksek; satırlar eşit değil.
- **Denetim tuzağı:** taşınabilir kopyanın `config.toml`'undaki `claude_config_dir`, `gen_synthetic --config-dir`'e verilen yolla birebir aynı yazılmalı. Aksi halde ikinci, boş bir birincil hesap açılır ve bütün sayfalar boş görünür. `USERPROFILE`'ı boş bir dizine çevirmek gerçek `~/.claude`'un taranmasını önler.

**Sonraki adıma notlar**

- Yeni bir grafik `design-language.md` "Grafik etkileşimi" bölümündeki kurallara uyar: üzerine gelme biçimi, tıklama hedefi, tek sekme durağı, `title`'da tek başına değer yok.
- `RangeSelect` başka bir zaman grafiğine `bounds`, `origin`, `selected`, `onselect` ve `onclick` verilerek takılabilir. `drag` ve `hooks` uPlot seçeneklerine yalnızca seçim açıkken eklenmelidir.
- Fare odağı uPlot imlecini oynatmamalı (`pointing` bayrağı). Oynatırsa bırakma sürükleme sayılır.
