# Adım 18g — Haftalık odak: tempo, karşılaştırma, özetler

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18f | 2 oturum (18g-a çekirdek, 18g-b arayüz) | ⬜ |

## Amaç

Yalnızca haftalık limiti olan hesaplar için sayfaları anlamlı kılmak. Bu hesabın asıl sorusu "bu hafta, önceki haftalara göre neredeyim?" ve bugün hiçbir yüzey yanıtlamıyor. Uygulama 5 saatlik pencere varsayımıyla tasarlandı; doğrulanmış Ultra hesaplarında o pencere yok (ADR-041).

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- **Tempo karşılaştırması Genel Bakış grafiğinde yaşar.** Grafik bir aralık seçici kazanır: Bu hafta / 7 gün / 30 gün. "Bu hafta" görünümü sıfırlanmaya hizalıdır ve önceki haftaları soluk çizer.
- **Haftalık özetler saklanır (şema v6).** Gönderilen her özet yeni bir tabloya yazılır ve gönderildiği hâliyle gösterilir. Arşivden anlık hesaplama seçilmedi.
- **Limit riski kartı, 5 saatlik penceresi olmayan hesaplarda "haftalık eşik günleri"ni gösterir:** kapanmış haftalarda %75, %90 ve %100'ün haftanın kaçıncı gününde geçildiği (ölçüm, tahmin değil). 5 saatlik penceresi olan hesaplarda bugünkü kart kalır.

## Önerilen kararlar (kullanıcı onayı bekliyor)

Bu adımın özellikleri geçmiş haftalara dayanır. Limit okumaları yalnızca uygulama çalışırken kaydedilir ve sonradan üretilemez; yeni bir kurulumda ya da kısa geçmişte az hafta olur. Aşağıdaki kararların çoğu "az veriyle ne gösterilir" sorusunu yanıtlar.

1. **Tempo, önceki hafta sayısına göre:**
   - 0 hafta: yalnızca bu haftanın eğrisi ve "karşılaştırma ilk hafta kapanınca başlar" notu.
   - 1–4 hafta: her biri ayrı soluk çizgi; ipucunda haftanın tarihi.
   - 5 ve üzeri: son 4 hafta ayrı çizgi, daha eskiler tek bir en düşük–en yüksek bandı.
2. **Tahmini haftalar tempoya girmez.** Okuması olmayan (transcript'ten tahmin edilmiş) haftalar çizilmez; kaç haftanın dışarıda kaldığı notta yazılır. Alternatif: birikimli maliyetten kesikli `≈` eğri. Sorulacak.
3. **Tempo cümlesi:** grafiğin üstünde tek satır, "Geçen haftanın bu anında %41'deydiniz; şimdi %28." Karşılaştırma yalnızca ölçülmüş haftalarla yapılır.
4. **Eşik günleri kartında en az hafta kapısı yoktur.** Kullanıcının seçtiği seçenek "en az 4 kapanmış hafta olana dek veri birikiyor" diyordu; öneri şudur: kart ilk kapanmış haftadan itibaren her haftayı bir satır olarak gösterir (7 günlük eksende eşik işaretleri), özet cümlesi ("%90'ı çoğunlukla 5. günde geçiyorsunuz") ancak 4 haftadan sonra eklenir. Gerekçe: kapı, kartı haftalarca boş bırakır; satırlar gözlemdir, kural değildir.
5. **Eşik hiç geçilmemişse** satır "bu hafta %75'e ulaşılmadı (tepe %53)" der; boş satır çizilmez.
6. **Özet geçmişi:** saklama bu adımla başlar. Daha eski kapanmış haftalar için özet arşivden hesaplanır ve "sonradan hesaplandı" diye işaretlenir. Alternatif: eski haftalarda özet yok.
7. **Özetin yeri:** pencere çekmecesinin başında o haftanın özeti; Pencereler sayfasının başında son haftanın özet kartı (kapatılabilir). Bildirim tıklaması o çekmeceyi açar (18e).
8. **Saklama süresi:** özetler silinmez (yılda ≈ 52 satır). Günlük özet saklanmaz.
9. **Hafta hizalı aralıklar:** Pencereler ve Örüntüler'de "4 hafta" ve "12 hafta" kapanmış limit haftalarına hizalanır; "Bu hafta" eklenir. Kayan gün aralığı kalkar.
10. **Haftalık döngüler tablosunda fark sütunu:** bir önceki haftaya göre tepe (puan) ve maliyet (%); özet bildirimindeki hesabın aynısı.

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

- [ ] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [ ] 18g-a: göç `0006_digests.sql`, yazma ve sorgular, testler.
- [ ] 18g-a: `week_pace`, `threshold_days`, `list_weeks` farkları, hafta hizalı aralık; testler ve benchmark.
- [ ] 18g-a: sentetik senaryolar.
- [ ] 18g-b: grafik aralık seçici ve tempo görünümü (uPlot: çoklu seri, bant).
- [ ] 18g-b: Pencereler (fark, özet kartı, çekmece özeti).
- [ ] 18g-b: Örüntüler (eşik günleri, tek haftalı karışım).
- [ ] 18g-b: `SpanFilter` hafta hizalı seçenekler; URL biçimi geriye uyumlu.
- [ ] Ölçüm: sorgular p95 ≤ 50 ms, Genel Bakış veriyle ≤ 100 ms (`docs/perf/`).
- [ ] Belgeler: `architecture.md` §6, `design-language.md` (tempo grafiği, eşik günleri), README ekran görüntüsü (sentetik).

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

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
