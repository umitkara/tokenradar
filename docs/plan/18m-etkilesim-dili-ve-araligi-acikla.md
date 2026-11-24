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

## Önerilen kararlar (kullanıcı onayı bekliyor)

1. **Üzerine gelme kuralı:**
   - Zaman eksenli grafiklerde yüzen ipucu (çizim alanının üstüne ya da altına sabit, 18j).
   - Kategorik grafiklerde (ısı haritası, saat çubukları, hafta ve gün çubukları, karışım) grafiğin altında okuma satırı.
   - Tarayıcının `title` ipucu hiçbir grafikte değeri tek başına taşımaz.
   - Bugün `title`'a dayananlar: proje hafta çubukları, haftalık döngülerdeki gün çubukları, büyüklük listesi, eşik işaretleri.
   - İstisna: kıvılcım çizgisi. Değer taşımaz, yön gösterir; sayılar satırın kendisindedir.
2. **Tıklama kuralı:** bir oturum kümesini ya da bir pencereyi temsil eden her işaret onu açar. Yeni bağlananlar:
   - Gün içi dağılım çubuğu → o saatin oturumları (haftanın her günü).
   - Haftalık döngülerdeki gün çubuğu → o 24 saatlik dilimin oturumları.
   - Oturum maliyet çubuğu bağlanmaz: tek oturumun bir dilimidir, açılacak bir şey yoktur.
3. **Klavye kuralı:** etkileşimli her grafik tek sekme durağıdır (ısı haritası deseni).
   - Kategorik grafiklerde oklar işaretler arasında gezer, Enter tıklamayla aynıdır.
   - Zaman grafiklerinde ←/→ imleci bir örnek oynatır, Shift+←/→ seçimi genişletir, Enter seçimi açıklar, Esc seçimi kaldırır.
   - Bu, 18e'deki "grafik bantlarının klavye karşılığı yoktur" tercihini değiştirir.
4. **"Aralığı açıkla"nın yeri:** Genel Bakış grafiği (üç aralıkta) ve çekmecedeki kullanım eğrisi. Oturum maliyet grafiğinde yoktur.
5. **Açıklama paneli** grafiğin altında, kartın içindedir; yeri önceden ayrılır ve boşken "Bir aralığı açıklamak için grafikte sürükleyin" yazar.
   - Birinci satır: aralık, iki uç okuma ve fark, aralıktaki API karşılığı maliyet. Örnek: "Per 14:10 – 17:40 · Haftalık limit %54 → %62 (+8 puan) · $212".
   - En çok harcayan 5 oturum: ad, proje, maliyet, aralıktaki maliyet payı.
   - "Bu aralıktaki tüm oturumlar →" bağlantısı; × seçimi kaldırır.
   - Kapsamlı limit çizgisi açıksa onun farkı da yazılır.
6. **Seçim adreste durur** (`sel=`): listeye gidip dönünce seçim ve panel yerindedir.
7. **Farkın dürüstlüğü:**
   - Fark iki uçtaki okumadan gelir ve panel iki ucu da yazar; okumalar tam sayı olduğu için kısa aralıkta fark ±1 puan oynar.
   - Uçlardan biri tahminse fark `≈` taşır.
   - Aralıkta ya da uçta okuma boşluğu varsa fark yazılmaz, nedeni söylenir.
   - Panel "yalnızca bu bilgisayardaki Claude Code oturumları listelenir" notunu taşır: artışın bir kısmı başka yüzeylerden gelebilir.
8. **Tıklama ile sürükleme:** 4 px'ten kısa hareket tıklamadır (bant ya da tempo çizgisi penceresini açar), uzunu seçimdir.
9. **Tempo görünümü ("Bu hafta"):** seçim bu haftanın çizgisine uygulanır. Panelde tek satırlık karşılaştırma: "Geçen hafta aynı aralıkta +3 puan".
10. **Oturum listesi kesin aralık kazanır:** `range=span&at=<ms>&to=<ms>`, filtre satırında kaldırılabilir etiket ("Per 14:10–17:40 ×").
    - Maliyet ve token yalnızca aralığı sayar; etki sütunu gizlenir (saat dilimi filtresindeki gibi).
11. **Görsel iyileştirme yöntemi 18j'deki gibidir:** adımın başında dokunulan grafiklerin görüntüleri çekilir, bulgu listesi sunulur, hangilerinin düzeltileceğine kullanıcı karar verir; düzeni değiştiren her düzeltme önce/sonra görüntüsüyle gelir.
    - Aday gözlemler (2026-11-24 görüntülerinden, asistanın okuması; kullanıcı onaylamadı):
      - tempo grafiğinde önceki dört haftanın çizgileri birbirinden ayırt edilmiyor;
      - çekmecede "Diğer oturumlar" alanı hâlâ baskın, tepe etiketi boşta duruyor;
      - ısı haritasının altında boş bir bant var;
      - gün içi dağılımın çubukları ince ve ölçeği yalnızca notta.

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

- [ ] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [ ] Dokunulan grafiklerin görüntülerini çek; bulgu listesini kullanıcıya sun.
- [ ] Çekirdek: `explain_range`, kesin aralık filtresi, gün bağımsız saat dilimi; testler ve benchmark.
- [ ] Grafik katmanı: sürükleyerek seçim, tıklama eşiği, klavye imleci ve seçimi.
- [ ] Açıklama paneli; adreste seçim; listeye bağlantı ve aralık etiketi.
- [ ] Okuma satırları ve ipuçları (`title` yerine); yeni tıklama bağlantıları; klavye gezinmesi.
- [ ] Onaylanan görsel düzeltmeler; önce/sonra görüntüleri (git dışında).
- [ ] Galeri, testler, düzen denetimi, ölçüm, `design-language.md`.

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

- [ ] Hiçbir grafikte değer yalnızca tarayıcı ipucunda değildir; istisnalar `design-language.md`'de yazılıdır.
- [ ] Etkileşimli her grafik klavyeyle okunur; Enter tıklamayla aynı yere götürür.
- [ ] Sürüklenen aralığın paneli iki uç okumayı, farkı ve maliyeti yazar; "tüm oturumlar" bağlantısının özet satırı aynı maliyeti verir.
- [ ] Okuma boşluğu olan aralıkta fark yazılmaz; tahmini uçta `≈` vardır.
- [ ] Seçim klavyeyle de yapılır ve Esc ile kalkar.
- [ ] Bant ve tempo çizgisi tıklamaları eskisi gibi çalışır.
- [ ] `explain_range` p95 ≤ 50 ms; paket bütçesi geçer; düzen denetimi kayma bildirmez.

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

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
