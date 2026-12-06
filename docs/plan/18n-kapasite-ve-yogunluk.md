# Adım 18n — Kapasite geçmişi ve yoğunluk ayrıştırması

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18m | 2–3 oturum (18n-a çekirdek, gerekirse ikiye bölünür; 18n-b arayüz) | 🟡 18n-a ✅ 2026-12-06 |

## Amaç

"Limitim öncekine göre daha hızlı doldu ama farklı bir şey yapmadım" cümlesini doğrulamak ya da yanlışlamak. Uygulama iki soruya ayrı ayrı cevap verir:

1. **Kapasite değişti mi?** Limitin %1'i, önceki haftalarla aynı miktarda kullanıma mı karşılık geliyor? Soru hesabın her limiti için sorulur: haftalık, 5 saatlik ve kapsamlı.
2. **Değişmediyse fark nereden geldi?** Model karışımı, token türü karışımı, mesaj başına token ve hacim ayrı ayrı gösterilir.

## Kullanıcıyla kararlaştırılanlar (2026-12-06)

- Adım 19'dan önce bir analitik adımı yapılır. Çıkış noktası kullanıcının sorusu: "Kullanım kapasitem önceki ayla aynı mı, modeller birim iş başına önceki haftalarla aynı miktarda mı harcıyor?"
- Arayüz tasarlanmadan önce gerçek veride salt okunur bir keşif yapılır (yapıldı, bkz. "Ön keşif").
- **Kapsam (keşiften sonra onaylandı):**
  - Kapasite geçmişi: bağımsız tahmin ve bant; üç durumlu hüküm. "Değişti" demek için eşik %10–15 aralığındadır.
  - Yoğunluk ayrıştırması: haftalar arası fark halkalara bölünür; hacim ayrı satırdadır.
  - Karşı-olgusal tek cümle ("Fable mesajları Opus olsaydı ≈ −X puan").
- **İş birimi mesajdır** (`usage_5m.events`). "Aynı işi yaptım" iddiası doğrudan sınanamaz: konuşma içeriği okunmaz. Mesaj bir vekildir ve arayüzde öyle adlandırılır.
- **5 saatlik pencere ve kapsamlı limit kapsamdadır.**
  - Gerekçe: uygulamanın asıl kitlesi 5 saatlik penceresi olan Pro ve Max hesaplarıdır; "hızlı doldu" şikâyetinin çoğu oradan gelir.
  - Kapasite limit türü başına hesaplanır. 5 saatlik pencerede tek pencere az veri taşıdığı için bir haftanın pencereleri havuzlanır.
  - Yoğunluk ayrıştırması haftalık kalır; yalnızca kapasite halkası seçilen limite göre değişir.
  - Kullanıcının hesabında 5 saatlik pencere yok (ADR-041). Bu bölüm yalnızca sentetik veriyle doğrulanır ve bu, devir notunda ve ADR'de açıkça yazılır.
- **Az kullanan hesap için havuzlama.** Bir hafta yeterli puanı toplamıyorsa son 4 hafta havuzlanır ve önceki 4 haftayla karşılaştırılır. O da yetmezse hüküm "söylenemez"dir ve nedeni "kullanım az"dır.
- **Ertelenenler:**
  - Limitin token türlerini nasıl saydığının öğrenilmesi ve maliyet formülünün düzeltilmesi: en az 10 ölçülmüş hafta birikince, ayrı bir adımda (ADR-086). Eşikler de o zaman gözden geçirilir.
  - Kalibrasyonda aralıkların birleştirilmesi: aynı adıma bırakılır.
- **Dışarıda kalanlar (onaylandı):** kapasite değişimi bildirimi; tepsi, panel ve widget; Genel Bakış'ta yeni kart; oturum ya da proje düzeyinde ayrıştırma; başkalarıyla karşılaştırma ya da paylaşım; çoklu hesap arayüzü.
- Formül bulgusu şimdiden ADR'ye yazılır (ADR-086), kesin kişisel sayılar olmadan.

## Adımın başında kararlaştırılanlar (2026-12-06, ADR-087)

Aşağıdakiler asistanın önerileriydi. Kullanıcı adımın başında sorulan dört soruda önerilen seçenekleri seçti. 7. madde ilk önerinin yerine kullanıcının seçtiği hâlidir. 1. maddedeki `α` kaynağı ve 9. maddedeki taban fiyat ayrımı bu turda eklendi.

1. **Kapasitenin tanımı.** Bir dönemin kapasitesi, keskin kenarlar arasındaki ağırlıklı maliyetin aynı aralıklardaki puan farkına oranıdır: `Σ α_f·C_f / ΣΔp`.
   - Aralık oranlarının medyanı değil toplamların oranı kullanılır: iç kenarların zamanlama gürültüsü birbirini götürür.
   - `α` bütün dönemler için aynıdır (geçerli kalibrasyonun değeri); yoksa dönemler karşılaştırılamaz. Kalibrasyon sürümü değişince geçmiş yeniden hesaplanır.
   - Kapsamlı limit yalnızca kendi ailesinin maliyetini sayar ve `α` kullanmaz (ADR-061 ile aynı).
   - Maliyet `usage_5m`'den gelir: ham olaylar saklama süresinden sonra silinir, 5 dakikalık dilim hatası 20 puanlık bir farkta önemsizdir.
   - **`α` kaynağı.** Her limit kendi kalibrasyonunun `α`'sını kullanır. Yoksa haftalık limitinki kullanılır, o da yoksa bütün ağırlıklar 1 olur ve sonuç düşük güven işareti taşır. Bir limitin bütün dönemleri aynı `α` ile hesaplanır.
2. **Dönem.**
   - Haftalık ve kapsamlı limitte dönem pencerenin kendisidir.
   - 5 saatlik limitte dönem, haftalık pencerenin sınırlarına hizalı 7 gündür; içindeki bütün 5 saatlik pencerelerin aralıkları toplanır. Haftalık penceresi olmayan hesapta yerel takvim haftası kullanılır.
3. **Bant.** 12 saatlik bloklar üzerinde "birini çıkar" (jackknife) yöntemiyle hesaplanır. Rastgele sayı kullanılmaz; aynı veri hep aynı bandı verir.
4. **Yeterlilik ve havuzlama.**
   - Bir dönem ancak keskin kenarları en az 20 puanı ve en az 3 farklı günü kapsıyorsa kapasite alır.
   - Yetmiyorsa son 4 dönem tek bir dönem gibi havuzlanır; aynı kural havuza uygulanır.
   - Tahmini pencereler (`estimated = 1`) hiçbir zaman kapasite almaz ve havuza girmez: tepe değerleri `k`'den türetilmiştir, sonuç döngüsel olur.
5. **Hüküm.** Son dönem, önceki en çok 4 dönemin ortancasıyla karşılaştırılır; havuzlanmış durumda son 4 dönemin havuzu önceki 4 dönemin havuzuyla.
   - Fark %10'un altındaysa: **"değişmedi"**.
   - Fark %15'in üstündeyse ve bantlar örtüşmüyorsa: **"değişti"** (daraldı ya da genişledi).
   - Arada kalırsa, karşılaştırılacak dönem 2'den azsa ya da havuz da yetmiyorsa: **"söylenemez"**, nedeniyle ("kullanım az", "yeterli geçmiş yok", "fark belirsiz").
   - Eşik bandın değil formül hatasının büyüklüğünden gelir (ADR-086): keşifte bant ±%2–4, formülden gelen yapay kayma ise %10'a yakındı.
6. **Karşılaştırma kırılma noktalarını aşmaz.** Plan değişikliği bir kırılmadır; öncesi referansa girmez. Bir limitin hesaptan kalkması (5 saatlik pencere gibi) o limitin geçmişini bitirir; geçmiş "bu limit artık yok" notuyla okunur kalır. Fiyat tablosu değişince olaylar zaten yeniden fiyatlanır (ADR-057).
7. **Başka yüzeylerin payı.** Kapasite bu payla düzeltilmez. `surface_breakdown`'da `claude_code` dışı pay 5 puanı aşarsa kapasite "başka yüzeyler kapasiteyi düşük gösterebilir" notunu taşır. Gerekçe: `surface_breakdown` geçmiş haftaların payını güvenilir biçimde tutmayabilir; bir tahmini başka bir tahminle düzeltmek dürüst olmaz. 5 saatlik limit için yüzey kırılımı yoktur; hüküm metni bunu söyler.
8. **Gösterim görelidir.** Birincil sayı "önceki haftalara göre %±N"dir. Mutlak değer ("%1 ≈ $X, API karşılığı") ayrıntıda durur; her ikisi de `≈` taşır.
9. **Yoğunluk zinciri.** `puan / mesaj = (1 / kapasite) × model karışımı × token türü karışımı × mesaj başına token`.
   - Ayrıştırma logaritmik ortalama (LMDI) ile yapılır: parçalar toplamı farkın tamamını verir, artık terim kalmaz.
   - **Taban fiyat model karışımına aittir.** $/token, modelin girdi fiyatını da içerir. Token türü halkası bu yüzden maliyetin, her tokenin kendi modelinin girdi fiyatıyla sayıldığı tabana oranıdır. Model karışımı halkası `α` ağırlığını ve taban fiyatı birlikte taşır. Böylece Opus'tan Sonnet'e kayış token türü halkasına sızmaz.
   - Token türü karışımı kendi içinde açılır: çıktı, cache okuma, 5 dakikalık ve 1 saatlik cache yazımı.
   - Hacim (mesaj sayısı, etkin saat) ayrı satırdır; zincire katılmaz.
   - "Puan" haftalık limitte haftanın tepesidir, 5 saatlik limitte haftadaki pencerelerin toplam puanıdır.
   - Kapsamlı limitte zincir yalnızca o ailenin kullanımı üzerinden kurulur; model karışımı halkası yoktur.
   - Kapasite halkası yalnızca ölçümü olan dönemlerde vardır. Tahmini haftalarda kalan üç halka yine hesaplanır ve kapasite "ölçüm yok" yazar.
10. **Karşılaştırmalar.** Kapanmış hafta bir önceki haftayla ve önceki 4 haftanın ortalamasıyla karşılaştırılır. Açık hafta, en az 3 etkin gün ya da 15 puan biriktikten sonra "geçen haftanın aynı anı" ile karşılaştırılır; daha önce "henüz erken" yazar (günlük yoğunluk keşifte %20–40 oynadı).
11. **Karşı-olgusal cümle.** Yalnızca referans dışı bir ailenin ağırlıklı payı %10'u geçtiğinde çıkar. "Aynı sayıda mesaj, o haftanın ortalama Opus mesajıyla" varsayımını cümlenin kendisi söyler ve `≈` taşır.
12. **Yerleşim.**
    - Pencereler → hafta çekmecesi: "Önceki haftaya göre neden farklı?" bölümü (halka başına bir çubuk, altında okuma satırı).
    - Örüntüler: "Kapasite geçmişi" kartı (dönem başına nokta ve bant, üstünde hüküm cümlesi).
    - İki yerde de limit seçici vardır; yalnızca hesapta bulunan limitleri sunar. Varsayılan haftalık limittir.
    - Genel Bakış'a kart eklenmez: ilk yükleme bütçesi dar (97,1 / 100 KB).
13. **Saklama yok.** Sonuçlar sorgu anında hesaplanır; şema değişmez. Ölçüm p95 > 50 ms çıkarsa saklama ayrı bir karar olur.

## Ön keşif (2026-12-06)

Gerçek veritabanının salt okunur bir kopyasında yapıldı. Kopya ve betikler `%TEMP%\tr-explore` altında, git dışında. Kesin sayılar buraya yazılmadı.

- **Veri:** ölçülmüş haftalık pencere sayısı beşe yakın (biri açık). Daha eski pencerelerin hepsi tahmini. **5 saatlik pencere için hiç gerçek okuma yok.**
- **Kapasite ölçülebiliyor.** Toplamların oranıyla pencere başına bant ±%2–4. Ölçülen haftalarda kapasite fiyat tablosuyla kabaca %10, düzeltilmiş çarpanlarla kabaca %5 içinde sabit.
- **Saat ve gün etkisi görülmedi.** Artıklar yerel saat dilimine, hafta içi ya da sonuna ve pencerenin kaçıncı günü olduğuna göre ±%5 içinde. Bu yalnızca haftalık limit için geçerlidir.
- **Kapsamlı limit (Fable) de sabit.**
- **Oynayan şey yoğunluk.** Mesaj başına limit tüketimi haftadan haftaya kabaca ±%15–20 değişti. Sıralama:
  - en büyük etken token türü karışımı (1 saatlik cache yazımının payı, çıktı payı);
  - sonra mesaj başına token (bağlam bir ayda belirgin biçimde büyüdü);
  - sonra model karışımı (Fable payı; bir Fable mesajı limitte bir Opus mesajının birkaç katı).
- **Formül bulgusu (ADR-086).** Cache okumalarını fiyat tablosundaki çarpanın yarısı kadar saymak artıkları küçültüyor ve haftalar arası yapay kapasite kaymasını kabaca yarıya indiriyor. Beş hafta ve kaba bir ızgarayla bu kesin değil.
- **Kalibrasyon notu.** Aralıkları en az 3 puanlık parçalara birleştirmek göreli sapmayı kabaca yarıya indiriyor; saklanan `α` bundan daha oynak.
- **Zayıf çıkanlar (yapılmayacak):** soğuk cache yeniden yazımı (haftalık maliyetin yüzde bir-ikisi), oturum yoğunlaşması (en pahalı oturumlar listesi zaten gösteriyor), yoğun saat etkisi.
- **Keşifteki zincir daha kabaydı** (`model ağırlığı × $/token × token/mesaj`). Öneri 9'daki zincir aynı sonucu model ve token türü olarak daha temiz ayırır; ilk iş, ikisinin gerçek veride aynı yönü gösterdiğini doğrulamaktır.
- **Eşiklerin dayanağı dar.** Yeterlilik ve hüküm eşikleri tek hesabın, yoğun kullanılan beş haftasından çıktı. Az kullanan hesap ve 5 saatlik pencere yalnızca sentetik senaryolarla sınanır.

## Önce oku

- `docs/plan/18m-etkilesim-dili-ve-araligi-acikla.md` devir notu (paket payı, grafik kuralları)
- `docs/plan/18g-haftalik-odak.md` devir notları (`list_weeks`, `WeekDelta`, hafta çekmecesi, özet kartı)
- `docs/architecture.md` §9 (maliyet, kalibrasyon, atıf), §6 (`usage_5m`, `limit_snapshots`, `limit_windows`, `surface_breakdown`), §8 (pencere modeli)
- `docs/decisions.md`: ADR-041, ADR-057, ADR-060, ADR-061, ADR-064, ADR-076, ADR-077, ADR-085, ADR-086
- `docs/design-language.md`: "Grafik etkileşimi", Pencereler ve Örüntüler sayfaları, EN/TR sözlük
- `crates/tokenradar-core/src/calibration/{intervals,estimator,mod}.rs`
- `crates/tokenradar-core/src/queries/{cycles,weekly,windows,plans,patterns}.rs`

## Kapsam

**18n-a, çekirdek** (bir oturuma sığmazsa: önce kapasite, sonra ayrıştırma)

- `capacity_history(kind, scope)`: her dönem için kapasite, bant, yeterlilik durumu, havuzlanma, başka yüzey payı, kırılma işareti; son dönem için hüküm ve nedeni.
- `week_breakdown(window_id, against, kind, scope)`: iki hafta arasındaki farkın halkalara ayrıştırması, token türü alt satırları, hacim satırı, karşı-olgusal cümlenin sayıları.
- Kalibrasyonun kenar çıkarımı (`intervals`) yeniden kullanılır; yeni bir kenar tanımı yazılmaz.
- Sentetik üretici senaryoları:
  - sabit kapasite ve kayan karışım; kapasitede basamak; plan kırılması; yalnızca tahmini haftalar;
  - 5 saatlik penceresi olan hesap (sabit kapasite ve basamak); 5 saatlik pencerenin kalktığı hesap;
  - az kullanan hesap (tek hafta yetmez, 4 haftalık havuz yeter) ve çok az kullanan hesap (havuz da yetmez).
- Testler, benchmark, IPC komutları ve bağlamalar.

**18n-b, arayüz**

- Hafta çekmecesinde ayrıştırma bölümü; Örüntüler'de kapasite geçmişi kartı; ikisinde limit seçici.
- Fluent metinleri (EN ve TR), sözlüğe yeni terimler: kapasite, yoğunluk, model karışımı, token türü karışımı.
- Galeri sahneleri (haftalık, 5 saatlik, havuzlanmış, "söylenemez"), düzen denetimi, paket ölçümü.
- `design-language.md` ve adımın ADR'si.

## Kapsam dışı

- Maliyet formülünün ya da `α` tahmincisinin değişmesi (ADR-086; en az 10 ölçülmüş hafta bekler).
- Limitin token türlerini nasıl saydığını gösteren bir ekran.
- Tek bir 5 saatlik pencerenin ayrıştırması: ayrıştırma haftalıktır.
- Kapasite değişimi bildirimi; tepsi, panel ve widget.
- Genel Bakış'ta yeni kart.
- Oturum ya da proje düzeyinde ayrıştırma.
- Başka kullanıcılarla karşılaştırma ya da herhangi bir paylaşım (ADR-013).
- Çoklu hesap (Adım 19): sorgular hesap parametresi alır, arayüz birincil hesabı gösterir.

## Görevler

**18n-a**

- [x] Önerilen kararları kullanıcıya sor; adımın ADR'sini yaz.
- [x] Keşif betiklerinin sonucunu Öneri 9'daki zincirle yeniden üret (git dışında); yön aynı mı?
- [x] `capacity_history`: dönem tanımı (pencere ya da 5 saatlik pencerelerin haftalık havuzu), kapasite, jackknife bandı, yeterlilik ve 4 dönemlik havuz, yüzey düzeltmesi, kırılma, hüküm.
- [x] `week_breakdown`: LMDI ayrıştırması, token türü alt satırları, hacim, karşı-olgusal sayılar; limit türüne göre kapasite halkası.
- [x] Sentetik senaryolar ve testler (hüküm ve ayrıştırma beklenen halkayı bulmalı).
- [x] Benchmark; IPC komutları; `bindings.ts`.
- [x] Gerçek veri kopyasında haftalık ve kapsamlı limiti keşifle karşılaştır (sayılar git dışında kalır).

**18n-b**

- [x] Hafta çekmecesinde ayrıştırma bölümü; okuma satırı ve klavye (ADR-085 kuralları).
- [x] Örüntüler'de kapasite geçmişi kartı ve hüküm cümlesi; limit seçici.
- [x] Fluent metinleri; sözlük; TR düzeninde taşma denetimi.
- [x] Galeri sahneleri; düzen denetimi; paket ölçümü; `docs/perf/`.
- [x] `design-language.md`; devir notu (5 saatlik limitin gerçek veride doğrulanmadığı notuyla).

## Teknik notlar ve tuzaklar

- **Tahmini pencereler döngüseldir.** Tepe değerleri `k · Σα·C` ile üretilmiştir; kapasiteleri tanım gereği sabit çıkar. Ne kapasite geçmişine, ne havuza, ne referansa girerler.
- **`k` geçmişi kullanılamaz.** Saklanan `k` 21 günlük veriden 3 günlük yarı ömürle öğrenilir; komşu haftalar aynı gözlemleri paylaşır. Dönem başına bağımsız tahmin şarttır.
- **`α` ile `k` birbirine karışır.** Kullanımın çoğu tek ailedeyse yalnızca `k·α` belirlenir. Dönemler arası karşılaştırma tek bir `α` kümesiyle yapılmalıdır.
- **Formül hatası kapasite gibi görünür (ADR-086).** Cache isabeti ya da 1 saatlik yazım payı kayınca, kapasite sabitken ölçülen kapasite kayar. Hüküm eşiği bu yüzden banttan geniştir; eşiği daraltmak formül düzeltilmeden yapılmaz.
- **Kenarların ilki ve sonu belirsizdir.** Her uç en çok yarım puan ve kenar belirsizliği kadar oynar; 20 puanın altındaki farkta bu baskın olur (yeterlilik kuralı).
- **5 saatlik pencerede uç sayısı çoktur.** Her pencerenin ilk okuması kenar değildir, yani her pencere kendi iki ucunun belirsizliğini havuza taşır. Haftada onlarca pencere varsa uç gürültüsü haftalık limitteki gibi sönmez; bant bunu yansıtmalıdır ve sentetik senaryoda ölçülmelidir.
- **5 saatlik limit gerçek veride sınanmadı.** Yoğun saatlerde farklı davranıp davranmadığı bilinmiyor. Haftalık havuz böyle bir etkiyi, kullanım saatleri haftadan haftaya kaymadıkça gizler; kayarsa kapasite değişmiş gibi görünür. Hüküm metni "ölçüm haftanın bütün pencerelerinin ortalamasıdır" der.
- **Kalibrasyon `session` için yalnızca 5 saatlik penceresi olan hesapta çalışır** (ADR-061). `α` haftalık limitin kalibrasyonundan mı, 5 saatlik limitinkinden mi alınacak? İkisi farklıysa hangisinin kullanıldığı ADR'de yazılmalıdır.
- **Açık pencere.** Son keskin kenara kadar hesaplanır; sonrası sayılmaz. Hafta başında yeterlilik sağlanmaz.
- **Havuz kırılmayı aşmaz.** 4 dönemlik havuzun içine plan değişikliği düşerse havuz kırılmadan sonrasıyla sınırlanır; yetmiyorsa hüküm "yeterli geçmiş yok"tur.
- **Görünmeyen kullanım.** claude.ai ya da başka bir bilgisayar kapasiteyi düşük gösterir. `surface_breakdown` yalnızca haftalık limitin yüzeyini ayırır; başka bilgisayardaki Claude Code da `claude_code` sayılır ve ayrılamaz. Hüküm metni bunu söyler.
- **LMDI sıfırları.** Bir dönemde hiç kullanılmayan model ya da token türü logaritmayı tanımsız yapar; küçük bir taban değeri yerine o bileşenin katkısı limit formülüyle hesaplanır (`L(x, 0) = 0` sınırı).
- **Mesaj sayısı.** `usage_5m.events` subagent mesajlarını da sayar. Subagent payı haftadan haftaya belirgin oynuyor; "mesaj başına token" bunu içerir. Ayrı satır gerekip gerekmediği keşifle karar verilir.
- **`thinking` sütunu `usage_5m`'de yok.** Çıktı payı düşünmeyi içerir; ayrı gösterilmez.
- **Sorgu indeks kuralı (ADR-065).** 60 günden geniş `usage_5m` okumaları `+u.bucket_ts` yazar.
- **Dürüst sayılar (ADR-076).** Kapasite, katkılar ve karşı-olgusal cümle tahmindir: hepsi `≈` taşır, "söylenemez" durumunda sayı yazılmaz.
- **Kişisel veri.** Gerçek veri kopyasındaki sayılar belgeye, teste ya da ekran görüntüsüne girmez; karşılaştırma nitel yazılır.
- **Paket.** İlk yükleme 97,1 / 100 KB, toplam 238,1 / 240 KB. Yeni bileşenler tembel parçalarda durmalı; toplam bütçe için önce yer açmak gerekebilir (aday: Genel Bakış'ın alt kartlarını tembel yüklemek).
- **Hareket yok** (ADR-019).

## Kabul kriterleri

- [x] "Sabit kapasite, kayan karışım" senaryosunda hüküm "değişmedi"dir ve farkın en az %80'i doğru halkaya yazılır.
- [x] "Kapasitede %20 basamak" senaryosunda hüküm, basamaktan sonraki ilk kapanmış dönemde "değişti"dir. Aynısı 5 saatlik penceresi olan sentetik hesapta da geçerlidir.
- [x] Az kullanan sentetik hesapta hüküm 4 haftalık havuzdan gelir ve bunu söyler; çok az kullanan hesapta "söylenemez: kullanım az" yazar.
- [x] Plan kırılmasının hemen ardında ve yalnızca tahmini haftalarda hüküm "söylenemez"dir ve nedeni yazılır.
- [x] Limit seçici yalnızca hesapta bulunan limitleri sunar; kalkmış bir limitin geçmişi "artık yok" notuyla okunur.
- [x] Ayrıştırmanın parçaları farkın tamamını verir (yuvarlama payı ≤ 0,1 puan).
- [x] Tahmini pencere hiçbir yerde kapasite değeri göstermez.
- [x] Her kapasite, katkı ve karşı-olgusal değer `≈` taşır; mesajın vekil olduğu arayüzde yazılıdır.
- [x] Yeni sorgular p95 ≤ 50 ms; paket bütçesi geçer; düzen denetimi kayma bildirmez. (Yeni arayüz kayma getirmedi. Örüntüler'de 18j'den beri açık olan model karışımı kayması `main`'de de ölçüldü; bkz. 18n-b devir notu.)
- [x] Gerçek veri kopyasında haftalık ve kapsamlı limitin sonucu keşifle aynı yöndedir (nitel not; sayılar git dışında). 5 saatlik limitin gerçek veride doğrulanmadığı devir notunda ve ADR'de yazılıdır.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core --bench queries
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only windows
node scripts/audit-layout.mjs main --only patterns
```

## Devir notu

### 18n-a, çekirdek (2026-12-06)

**Yapılanlar**

- `queries::capacity_limits`, `capacity_history`, `week_breakdown` ve aynı adlı IPC komutları; `bindings.ts` yenilendi.
- Plan geçmişi: `store/plans.rs` (`kv` içinde `plan_history:<hesap>`), `Store::plan_history`, `Writer::record_plan`. Çalışma zamanı hesabı kaydederken ve `.credentials.json` değişince yazar.
- Sentetik senaryolar `queries/tests/capacity.rs` içinde, 10 test:
  - sabit kapasite ve kayan karışım (kalibrasyonlu, kalibrasyonsuz, yalnızca Opus);
  - %20 basamak (haftalık ve 5 saatlik);
  - havuz ve "kullanım az"; plan kırılması; yalnızca tahmini haftalar; kalkmış 5 saatlik limit;
  - model, token ve hacim halkaları, 4 haftalık ortalama, açık haftada "erken" ve "aynı an".
- Benchmark'a beş yeni durum eklendi; ölçümler `docs/perf/2026-12-06-capacity-core.md` içinde.
- Gerçek veri kopyasında karşılaştırma yapıldı (sayılar git dışında). Haftalık ve Fable limitinde hüküm "değişmedi". Hacim dışındaki en büyük parçalar token türü ve model karışımı. Yön keşifle aynı.

**Sapmalar ve kararlar** (ayrıntı ADR-087'nin "Ek: 18n-a" bölümünde)

- Plan geçmişi yoktu. Kullanıcı `kv`'de plan geçmişini seçti.
- Kalibrasyon yoksa ve tek aile maliyetin %90'ından azını taşıyorsa hüküm "söylenemez: kalibrasyon yok" olur. Kullanıcı onayladı.
- "Uygulamada seçilenler" maddeleri 18n-b sonunda kullanıcıya sunulacak: 5 saatlik dilimler, kaynak seçimi, kalkmış limit kuralı, ayrıştırmada puan tanımı, USD / puan, sorgu biçimi.
- Gerçek veride görülüp düzeltilenler:
  - kapasite halkası mikro-USD'deydi, USD / puan oldu;
  - boş dönemin puanı `-0` görünüyordu.

**Açık konular ve 18n-b için notlar**

- **5 saatlik limit gerçek veride doğrulanmadı.** Kullanıcının hesabında bu pencere yok (ADR-041). Arayüz metni bunu ve "ölçüm haftanın bütün pencerelerinin ortalamasıdır" notunu söylemeli.
- Gerçek veride haftalık geçmişin eski dönemlerinin hepsi `Estimated`. Kart bu dönemleri "ölçüm yok" diye göstermeli, nokta çizmemeli.
- Kapsamlı limitin açık haftası çoğu zaman `Thin` olur; hüküm son kapanmış dönemden gelir (`subject_from` / `subject_to`).
- `CapacityPeriod.other_surfaces` bu veride hiç dolmadı. Yüzey notunun arayüzü yalnızca sentetik sahneyle görülebilir.
- `WeekBreakdown.capacity_measured = false` olan haftada kapasite halkası yine bir sayı taşır (tahmini pencere). Arayüz bunu "ölçüm yok" yazmalı.
- Karşı-olgusal tutar büyük çıkabiliyor (bir Fable mesajı birkaç Opus mesajı). Cümle varsayımı açıkça söylemeli.
- `export/daily_csv_year` derleme sırasında yapılan bir koşuda bütçeyi aştı. Sessiz koşuda 33,8 ms ölçüldü; sorgu bu adımda değişmedi.
- Doğrulamadaki paket ölçümü ve düzen denetimi 18n-b'ye kaldı: bu oturumda arayüz değişmedi.
- `%TEMP%\tr-explore` 18n kapanınca (18n-b sonunda) silinecek.

### 18n-b, arayüz (2026-12-06)

**Yapılanlar**

- `app/src/pages/main/capacity/`: `CapacityCard.svelte` (Örüntüler), `WeekWhy.svelte` (hafta çekmecesi), `view.ts` ve testleri, `lazy.ts` (bileşen ve dil başına metin parçası birlikte yüklenir), `choice.svelte.ts` (ortak limit ve karşılaştırma seçimi).
- Örüntüler'in son kartı "Kapasite geçmişi": limit seçici, hüküm cümlesi, bantlı nokta grafiği, okuma satırı ve klavye (ADR-085), notlar. Öbür kartlar kapasite sorgularını beklemez.
- Hafta çekmecesinde, kullanım eğrisinden sonra "Önceki haftaya göre neden farklı?": limit ve karşılaştırma seçicileri, değişim cümlesi, ortası sıfır çubuklar, token alt satırları, ayrı duran hacim, okuma satırı, karşı-olgusal cümle, notlar. Bölüm verisiyle birlikte gelir, çekmece kaymaz.
- Fluent: `locales/{en,tr}/capacity.ftl` (yeni), `main.ftl` (`patterns-capacity`), `gallery.ftl`. Sözlüğe dokuz satır eklendi.
- Galeri: `#capacity` bölümünde dört kart sahnesi (haftalık, 5 saatlik basamak, havuz, kalibrasyonsuz) ve üç ayrıştırma sahnesi (hazır, tahmini haftaya karşı, erken). Pencere çekmecesi sahnesi ayrıştırmayı da gösterir. EN ve TR 1000 px'te gözle kontrol edildi, taşma yok.
- `check-bundle-size.mjs`: toplam her `*-en` / `*-tr` çiftinden yalnızca büyüğünü sayar (ADR-088, kullanıcı kararı).
- `design-language.md`: "Kapasite geçmişi" ve "Hafta ayrıştırması" alt bölümleri. `performance-budget.md`: toplam satırı.
- Ölçümler `docs/perf/2026-12-06-capacity-ui.md` içinde.

**Doğrulama**

- `pnpm check:all` temiz: çekirdek 699 test, ön yüz 376 test (12'si yeni `view.test.ts`).
- Paket: ilk yükleme 97,2 / 100 KB, toplam 238,6 / 240 KB, panel 47,8 / 60 KB.
- `cargo bench`: bkz. perf kaydı. Çekirdek bu oturumda değişmedi.
- Düzen denetimi sentetik veritabanıyla (boş `claude_config_dir`, boş `USERPROFILE`) yapıldı. Kurulu uygulama kullanıcının izniyle kapatıldı, sonra yeniden başlatıldı.
  - Pencereler: 12 birleşim × 5 durum, bulgu ve kayma yok.
  - Örüntüler: bulgu yok. 1180 px ve tam ekranda bir kayma var: model karışımı kartı yükleme sırasında aşağı itiliyor (skor 0,0076). Aynı kayma `main` dalının ön yüzünde de birebir ölçüldü. 18j devir notundaki açık kaymadır: üstteki "Haftalık eşik günleri" kartının boyu hafta sayısına bağlı. Bu adımda düzeltilmedi.

**Sapmalar ve kararlar**

- Paket toplamı 240 KB'yi aşacaktı. Kullanıcı "Tek dil say"ı seçti (ADR-088). Kapasite metinleri de dil başına parçaya bölündü, böylece kural onları da kapsıyor.
- "Uygulamada seçilenler" maddeleri ADR-087'nin "Ek: 18n-b" bölümünde. Kullanıcı 18n-a'nın maddeleriyle birlikte adımın sonunda (2026-12-06) onayladı.

**Açık konular**

- **5 saatlik limit gerçek veride doğrulanmadı.** Kullanıcının hesabında bu pencere yok (ADR-041). Kart bunu notta söylüyor. Arayüz yalnızca sentetik sahnede görüldü.
- Örüntüler'deki yükleme kayması 18j'den beri açık; ayrı bir küçük iş olarak ele alınmalı.
- Toplam pakette yalnızca 1,4 KB pay kaldı. Sonraki arayüz adımı büyük olasılıkla bütçe kararı ister.
- `CapacityPeriod.other_surfaces` gerçek veride hiç dolmadı; yüzey notu yalnızca galeride görüldü.
- Gerçek veride kart ve ayrıştırma bu oturumda gözle incelenmedi (denetim sentetik veriyle yapıldı). Kullanıcı kendi verisinde açıp bakmalı.
- `%TEMP%\tr-explore` silindi.
