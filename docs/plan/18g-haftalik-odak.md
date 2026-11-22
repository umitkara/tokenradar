# Adım 18g — Haftalık odak: tempo, karşılaştırma, özetler

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18f | 2 oturum (18g-a çekirdek, 18g-b arayüz) | 🟨 18g-a ✅ |

## Amaç

Yalnızca haftalık limiti olan hesaplar için sayfaları anlamlı kılmak. Bu hesabın asıl sorusu "bu hafta, önceki haftalara göre neredeyim?" ve bugün hiçbir yüzey yanıtlamıyor. Uygulama 5 saatlik pencere varsayımıyla tasarlandı; doğrulanmış Ultra hesaplarında o pencere yok (ADR-041).

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

Adım planlanırken:

- **Tempo karşılaştırması Genel Bakış grafiğinde yaşar.** Grafik bir aralık seçici kazanır: Bu hafta / 7 gün / 30 gün. "Bu hafta" görünümü sıfırlanmaya hizalıdır ve önceki haftaları soluk çizer.
- **Haftalık özetler saklanır (şema v6).** Arşivden anlık hesaplama seçilmedi.
- **Limit riski kartı, 5 saatlik penceresi olmayan hesaplarda "haftalık eşik günleri"ni gösterir:** kapanmış haftalarda %75, %90 ve %100'ün haftanın kaçıncı gününde geçildiği (ölçüm, tahmin değil). 5 saatlik penceresi olan hesaplarda bugünkü kart kalır.

18g-a oturumunun başında (önerilen kararlar soruldu):

- **Özet saklama bildirimden bağımsızdır.** Kapanan her haftanın özeti, bildirim kapalı olsa da saklanır. Seçilmeyen: yalnızca gönderilen özeti saklamak.
- **Eski haftalar arşivden hesaplanır ve "sonradan hesaplandı" diye işaretlenir.** Seçilmeyen: eski haftalarda özet olmaması.
- **Tahmini haftalar tempoya girmez.** Okuması olmayan haftalar çizilmez; kaç haftanın dışarıda kaldığı notta yazılır. Seçilmeyen: birikimli maliyetten kesikli `≈` eğri.
- **Boşlukta son okuma kullanılır, en çok 6 saat.** Ötesinde çizgi kesilir. Seçilmeyen: sınırsız tutmak ya da her boşlukta kesmek.
- **Eşik günleri kartında hafta kapısı yoktur.** Kart ilk kapanmış haftadan itibaren her haftayı bir satır olarak gösterir (7 günlük eksende eşik işaretleri). Özet cümlesi ("%90'ı çoğunlukla 5. günde geçiyorsunuz") ancak 4 haftadan sonra eklenir. Eşik hiç geçilmemişse satır "bu hafta %75'e ulaşılmadı (tepe %53)" der; boş satır çizilmez.
- **Önerilerin geri kalanı yazıldığı gibi kabul edildi:**
  1. Tempo, önceki hafta sayısına göre:
     - 0 hafta: yalnızca bu haftanın eğrisi ve "karşılaştırma ilk hafta kapanınca başlar" notu.
     - 1–4 hafta: her biri ayrı soluk çizgi; ipucunda haftanın tarihi.
     - 5 ve üzeri: son 4 hafta ayrı çizgi, daha eskiler tek bir en düşük–en yüksek bandı.
  2. Tempo cümlesi: grafiğin üstünde tek satır, "Geçen haftanın bu anında %41'deydiniz; şimdi %28." Karşılaştırma yalnızca ölçülmüş haftalarla yapılır.
  3. Özetin yeri: pencere çekmecesinin başında o haftanın özeti; Pencereler sayfasının başında son haftanın özet kartı (kapatılabilir). Bildirim tıklaması o çekmeceyi açar (18e).
  4. Saklama süresi: özetler silinmez (yılda ≈ 52 satır). Günlük özet saklanmaz.
  5. Hafta hizalı aralıklar: Pencereler ve Örüntüler'de "4 hafta" ve "12 hafta" kapanmış limit haftalarına hizalanır; "Bu hafta" eklenir. Kayan gün aralığı kalkar.
  6. Haftalık döngüler tablosunda fark sütunu: bir önceki haftaya göre tepe (puan) ve maliyet (%); özet bildirimindeki hesabın aynısı.

## Uygulamada seçilip onaylananlar

18g-a uygulanırken seçildi, kullanıcı oturum sonunda onayladı (2026-11-22). Ayrıntılar ADR-077'de "(onay bekliyor)" işaretli maddelerde:

- Boşluğun sonundaki okuma aynı değerdeyse değer 6 saatten uzun boşlukta da tutulur (okumalar tekdüze artar).
- Tempo ekseni tüm haftaların basamak anlarının birleşimidir (dakikaya yuvarlanmış, "şimdi" dahil); seriler inceltilmez. En çok 12 önceki haftaya bakılır.
- "N hafta" bu haftayı da içerir (bu hafta ve önceki N−1).
- Açık haftanın fark sütunu boştur.
- Özet sıfırlanmadan 1 saat sonra saklanır, atıf için en çok 2 saat beklenir. Haftanın kapanışından 2 gün sonra ilk kez bakılan hafta saklanmaz, sonradan hesaplanır.
- Tipik gün alt medyandır; en az 4 ölçülmüş hafta ve eşiğe en az 2 haftada ulaşılmış olması gerekir. Önceki okuma 6 saatten eskiyse eşik anı "boşlukta" işaretlenir.
- `hit_at` inceltilmemiş okumalardan bulunur.
- Tauri komutları 18g-a'da eklendi.

## Önce oku

- `docs/plan/17-pencereler-oruntuler-v0.2.md` (17a ve 17b devir notları), `docs/plan/15-ana-pencere-genel-bakis.md` (15b)
- `docs/decisions.md`: ADR-041, ADR-063, ADR-067, ADR-070, ADR-071
- `docs/architecture.md` §5 (bildirimler), §6 (şema ve sorgular)
- `crates/tokenradar-core/src/queries/{overview,cycles,digest,series}.rs`, `notifier/digest.rs`
- Bellek notları: 5 saatlik limitin kalkması, git'e gerçek veri girmemesi

## Kapsam

**18g-a, çekirdek**

- Şema v6: `digests` tablosu (dönem, hesap, pencere, üretim anı, alanlar). Okuma konumları sıfırlanmaz; yeniden indeksleme gerekmez.
- `notifier/digest.rs` gönderdiği özeti yazar; `list_digests` ve `get_digest(window_id)` sorguları.
- `week_pace` sorgusu: açık haftalık pencerenin ve önceki N pencerenin okumaları, pencere başlangıcına göre hizalı ve inceltilmiş; "haftanın aynı anı" değerleri.
- `threshold_days` sorgusu: kapanmış haftalık pencerelerde %75, %90 ve %100'ün ilk geçildiği an.
- `list_weeks`: önceki haftaya göre fark alanları.
- Hafta hizalı aralık: `week_bounds` üzerinden aralık çözümleme.
- Sentetik üretici: az haftalı ve çok haftalı senaryolar; benchmark'a yeni sorgular.

**18g-b, arayüz**

- Genel Bakış grafiği: aralık seçici ve "Bu hafta" tempo görünümü; tempo cümlesi.
- Pencereler: fark sütunu, son haftanın özet kartı, çekmecede özet.
- Örüntüler: eşik günleri kartı (5 saatlik pencere yoksa); tek haftalı model karışımı (alan yerine tek sütun).
- Hafta hizalı aralık seçenekleri (`SpanFilter`).
- Galeri: 0, 2 ve 8 önceki haftalı tempo; eşiksiz hafta; saklanmış ve sonradan hesaplanmış özet.

## Kapsam dışı

- Tahmin ve projeksiyon değişikliği (ADR-062, ADR-063 izlemede).
- Günlük özetin saklanması ve gösterilmesi.
- Çoklu hesap (Adım 19): özet birincil hesaba bağlı kalır.
- Kapsamlı limitin (Fable) tempo eğrisi: 18i'deki kapsamlı seriyle birlikte değerlendirilir.

## Görevler

- [x] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz (ADR-077, kabul edildi).
- [x] 18g-a: göç `0006_digests.sql`, yazma ve sorgular, testler.
- [x] 18g-a: `week_pace`, `threshold_days`, `list_weeks` farkları, hafta hizalı aralık; testler ve benchmark.
- [x] 18g-a: sentetik senaryolar.
- [ ] 18g-b: grafik aralık seçici ve tempo görünümü (uPlot: çoklu seri, bant).
- [ ] 18g-b: Pencereler (fark, özet kartı, çekmece özeti).
- [ ] 18g-b: Örüntüler (eşik günleri, tek haftalı karışım).
- [ ] 18g-b: `SpanFilter` hafta hizalı seçenekler; URL biçimi geriye uyumlu.
- [ ] Ölçüm: sorgular p95 ≤ 50 ms (18g-a ✅, `docs/perf/2026-11-22-weekly-focus.md`), Genel Bakış veriyle ≤ 100 ms (18g-b, tempo grafiğiyle).
- [ ] Belgeler: `architecture.md` §5–§6 (18g-a ✅), `design-language.md` (tempo grafiği, eşik günleri), README ekran görüntüsü (sentetik).

## Teknik notlar ve tuzaklar

- **Şema v6 geri dönüşsüzdür:** bu derleme gerçek veritabanını yükseltir, kurulu 0.2.0 sonra açamaz (ADR-054). Geliştirme portable kopyayla yapılır; kurulu uygulamaya dokunmak kullanıcı onayı ister.
- `list_weeks/year` zaten ≈ 47 ms; fark alanları pencere başına ek sorgu olmamalı (tek geçişte hesaplanır).
- Tempo hizası pencere başlangıcına göredir, yerel takvim gününe göre değil. Sıfırlanma saati hafta içinde değişmişse (hesap değişikliği) eski haftalar kendi başlangıçlarına göre hizalanır.
- Okumalar tam sayıdır (ADR-060, ADR-062); eğriler basamaklıdır. Önceki haftalar inceltilirken basamak anları korunmalı.
- Soluk çizgiler renkle değil, kalınlık ve opaklıkla ayrışır; renk limite bağlıdır (ADR-066). Dörtten fazla ayrı çizgi okunmaz; bant bu yüzden.
- Saklanan özet metin değil alanlardır; metin gösterim anında dile göre üretilir (dil değişince eski özet de çevrilir).
- Git'e gerçek hafta sayısı, tepe değeri ya da ekran görüntüsü girmez; örnekler sentetiktir.

## Kabul kriterleri

- [ ] "Bu hafta" görünümü, 0, 1–4 ve 5+ önceki haftada önerilen karardaki gibi çizer; tahmini haftalar ölçüm gibi görünmez.
- [ ] Tempo cümlesindeki iki değer, aynı haftaların çekmecelerindeki okumalarla eşleşir (3 elle doğrulanmış örnek, gerçek verinin kopyasında).
- [ ] Gönderilen haftalık özet saklanır ve çekmecede, bildirimdeki içerikle aynı görünür.
- [ ] Eşik günleri kartı 5 saatlik penceresi olmayan hesapta boş durumda kalmaz (en az bir kapanmış hafta varsa).
- [ ] Yeni sorgular p95 ≤ 50 ms; paket bütçesi (18e) geçer.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core   # week_pace, threshold_days, list_weeks
pnpm -C app build; node scripts/check-bundle-size.mjs
# Gerçek verinin portable kopyasıyla gezinti (kurulu uygulama kullanıcı onayıyla kapatılır)
```

## Devir notu

### 18g-a (2026-11-22, çekirdek)

**Yapılanlar**

- **Şema v6.** `0006_digests.sql` göçü ve `store/digests.rs`. `Writer::insert_digest` yalnızca ilk satırı yazar. `Store::digest`, `digests_ending_between` ve `unscoped_snapshots_between` eklendi.
- **`queries/weekly.rs`:**
  - `week_pace` (`WeekPace`, `PaceWeek`, `PaceBand`).
  - `threshold_days` (`ThresholdDays`, `ThresholdWeek`, `Crossing`, `TypicalDay`).
  - `week_span` (IPC adı `week_range`).
  - Paylaşılan `first_full`: `list_weeks`'in `hit_at`'i de bunu kullanıyor.
- **`queries/cycles.rs`:** `CycleRow.delta: Option<WeekDelta>` ve `WeekDelta::between`. Özet bildirimi de aynı hesabı kullanıyor.
- **`queries/digest.rs`:**
  - `WeeklySummary`: saklanan alanlar, `recomputed`, `previous`, `delta()`.
  - Sorgular: `store_weekly_summary`, `stored_weekly_summary`, `list_digests`, `get_digest`, `latest_digest`.
  - `weekly_digest` artık ortak `digest_of`'u kullanıyor.
- **Bildirimci:**
  - `weekly_notice`, `weekly_preview` ve `weekly_text` `WeeklySummary` alıyor.
  - Bildirimin hedefi pencere (`NoticeTarget::Window`).
  - Saklama kararı saf `notifier::weekly_plan`'da duruyor; `runtime::weekly_digest` onu çağırıyor.
  - `check_digests` iki özet de kapalıyken de uyanıyor: saklama bildirimden bağımsız.
- **IPC:**
  - Yeni komutlar: `week_pace(weeks)`, `threshold_days(range)`, `week_range(weeks)`, `list_digests(range)`, `get_digest(window_id)`, `latest_digest()`.
  - `preview_weekly_digest` artık `latest_digest`'i kullanıyor.
  - `bindings.ts` yeniden üretildi.
- **Sentetik üretici:**
  - `--measured-weeks N`, `--no-five-hour` ve `--stored-summaries N` (varsayılan 3) eklendi.
  - Galeri verisi `delta` taşıyor; arayüz henüz göstermiyor.
- **Testler (+15):**
  - `queries/tests/weekly.rs`: tempo için 0, 2 ve 6 önceki hafta, bant, tahmini hafta ve sıfırlanma sonrası; eşik günleri ve tipik gün; fark sütunu; saklanmış ve sonradan hesaplanmış özet; sürüm uyuşmazlığı; `week_span`.
  - `weekly.rs` iç birim testleri: tutma, köprü, `after_gap`.
  - `digest_tests.rs`: `weekly_plan` için 3 test.
- **Ölçüm:** `docs/perf/2026-11-22-weekly-focus.md`. Yeni sorgular p95 ≤ 32,6 ms; paket 93,6 / 185,6 KB.

**Sapmalar**

- Plan "`notifier/digest.rs` gönderdiği özeti yazar" diyordu. Kullanıcı kararıyla saklama bildirimden bağımsız; yazma `runtime`'da, karar `weekly_plan`'da.
- Tauri komutları ve bağlamalar 18g-b yerine burada eklendi; 18g-b yalnızca arayüzü yazar.
- `list_weeks/year` hızlandı (46,6 → 36,1 ms); fark sütunu tek bir ek pencere okuyor.

**Açık konular**

- ADR-077 kabul edildi (2026-11-22); "(onay bekliyor)" maddeleri kullanıcı onayladı.
- Kabul kriteri "tempo cümlesindeki değerler çekmecedeki okumalarla eşleşir (3 elle doğrulanmış örnek)" 18g-b'de arayüzle yapılacak. 18g-a'da gerçek veri kopyasında yalnızca şekil denetlendi (çizgi ve tahmini hafta sayıları, farkların `approx` bayrağı); değerler buraya yazılmadı.
- Kurulu uygulama bu oturumda kapatıldı (kullanıcı onayıyla). Kullanıcı yeniden başlatmalı. Kurulu 0.2.0'a v6 derlemesi verilmemeli; yükseltme sürümle gelir.

**18g-b'ye notlar**

- **Tempo:**
  - `WeekPace.offsets` ortak x eksenidir (başlangıçtan ms). `values[i]` ve `band.low/high[i]` bu eksene göredir; `None` boşluktur ve çizgi orada kesilmelidir.
  - Seriler basamaklıdır (uPlot `stepped`). `now_offset` dikey çizgidir; `current.at_now` ile `lines[0].at_now` tempo cümlesinin iki değeridir.
  - `unmeasured > 0` ise "N tahmini hafta çizilmedi" notu gösterilir.
- **Eşik günleri:**
  - `five_hour == true` ise bugünkü limit riski kartı kalır.
  - `Crossing.day` 0–6'dır; arayüz "N. gün" için +1 yazar. `after_gap` olan işaret kesin an gibi gösterilmemeli (örneğin "boşlukta").
  - `typical` boşsa özet cümlesi yoktur.
- **Fark sütunu:** `delta.approx` olduğunda `≈`. `peak_points` puan, `cost_percent` yüzdedir. Açık haftada `delta` yoktur.
- **Özetler:**
  - `WeeklySummary.recomputed` olan özet "sonradan hesaplandı" diye işaretlenir.
  - Bildirim metniyle aynı alanlar kullanılır; metin `notifier::weekly_text` ile aynı kurallara uymalı.
  - Çekmecede `get_digest(window_id)`, Pencereler başında `latest_digest()`.
- **Aralıklar:** `week_range(n)` "N hafta"nın aralığını verir (bu hafta dahil). `SpanFilter`'ın URL biçimi geriye uyumlu kalmalı.
- **Paket:** ilk yüklemede 6,4 KB pay kaldı (93,6 / 100 KB). Pencereler sayfasına eklenenler tembel yüklenmeli.
