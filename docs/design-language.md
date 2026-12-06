# Görsel Dil — "Native kabuk + enstrüman"

> Token değerleri Adım 09'da gerçek Mica zemin üzerinde denenerek sabitlendi (ADR-031). Kaynak `app/src/lib/styles/tokens.css`'tir;
> bu doküman onunla aynı tutulur. Kontrast eşikleri `tokens.test.ts` tarafından test edilir. Bileşenlerin tümü geliştirme
> derlemesindeki galeride (`gallery.html`) görülebilir; ekran görüntüleri `docs/plan/img/09-gallery-*.png`.

## 1. Fikir

- **Kabuk sessizdir.** Pencere zemini işletim sistemine aittir: Windows 11'de Mica (panelde Acrylic), macOS'ta vibrancy. Kontroller, yazı tipi ve köşe yarıçapları platformla uyumludur. Kullanıcı uygulamayı "Windows'un bir parçası" gibi hisseder.
- **Veri konuşur.** Limitler "enstrüman" diliyle gösterilir: iç içe halkalar, ince tick'ler, mono ve tabular rakamlar, fosfor tonlu vurgu rengi. Radar metaforu dekorasyon için kullanılmaz; bilgi taşıdığı yerde kullanılır. Tarama efekti yalnızca veri güncellendiği anda bir kez görünür.
- **Tek görsel gramer, her yüzeyde aynı:** **dış halka/üst çubuk = haftalık**, **iç halka/alt çubuk = 5 saatlik pencere**. Tray ikonu, panel, widget ve ana pencere bu eşlemeyi asla bozmaz.

## 2. Renk

OKLCH ile tanımlanır. Her token CSS `light-dark(açık, koyu)` çiftidir; etkin taraf `color-scheme` ile seçilir.

| Token | Koyu tema | Açık tema | Kullanım |
|---|---|---|---|
| `--surface-0` | Mica (şeffaf) / Win10 yedek `oklch(0.20 0.01 250)` | Mica / yedek `oklch(0.97 0.005 250)` | Pencere zemini (`--surface-0-solid`, Rust `SOLID_*` ile aynı) |
| `--surface-1` | `oklch(0.26 0.01 250 / 0.72)` | `oklch(1 0 0 / 0.70)` | Kartlar |
| `--surface-2` | `oklch(0.31 0.01 250 / 0.80)` | `oklch(1 0 0 / 0.90)` | İkincil düğme, hover |
| `--stroke` | `oklch(1 0 0 / 0.09)` | `oklch(0 0 0 / 0.08)` | Kart ve kontrol kenarı |
| `--row-hover` | `oklch(1 0 0 / 0.06)` | `oklch(0 0 0 / 0.045)` | Liste satırının fare altı ve etkin zemini. `--surface-2` açık temada beyaz kart üstünde görünmüyordu (açık işler taraması) |
| `--text-1` | `oklch(0.96 0.005 250)` | `oklch(0.22 0.01 250)` | Birincil metin |
| `--text-2` | `oklch(0.78 0.01 250)` | `oklch(0.42 0.01 250)` | İkincil metin |
| `--text-3` | `oklch(0.68 0.01 250)` | `oklch(0.50 0.01 250)` | Soluk (bayat, düşük güven); yalnızca kart üzerinde |
| `--track` | `oklch(0.42 0.01 250 / 0.6)` | `oklch(0.86 0.01 250)` | Halka ve çubuk zemini |
| `--signal-ok` | `oklch(0.82 0.13 190)` (fosfor camgöbeği) | `oklch(0.50 0.11 200)` | Normal durum, veri mürekkebi; `--accent` |
| `--signal-warn` | `oklch(0.84 0.15 80)` (amber) | `oklch(0.53 0.13 65)` | Uyarı |
| `--signal-crit` | `oklch(0.72 0.18 25)` (mercan kırmızı) | `oklch(0.52 0.19 25)` | Kritik |
| `--signal-est` | `--text-2` + kesikli çizgi | aynı | Tahmini değerler |
| `--signal-other` | `oklch(0.74 0.07 300)` (soluk mor) | `oklch(0.50 0.09 300)` | "Diğer" kovası (claude.ai/Desktop) |
| `--series-2` | `oklch(0.66 0.13 260)` (mavi) | `oklch(0.53 0.18 275)` | Ana pencere grafiklerinde haftalık limitin çizgisi (Adım 15a, ADR-066); oturum maliyet grafiğinde Opus |
| `--series-3` | `oklch(0.66 0.13 170)` (camgöbeği) | `oklch(0.60 0.12 170)` | Oturum maliyet grafiğinde Fable (Adım 16a, ADR-068); limit grafiklerinde kapsamlı haftalık limit (Adım 18i, ADR-079) |
| `--series-4` | `oklch(0.61 0.20 340)` (macenta) | `oklch(0.45 0.17 340)` | Oturum maliyet grafiğinde Sonnet |
| `--series-5` | `oklch(0.67 0.15 60)` (turuncu) | `oklch(0.58 0.16 45)` | Oturum maliyet grafiğinde Haiku; diğer aileler `--text-3` |
| `--on-accent` | `oklch(0.20 0.01 250)` | `oklch(1 0 0)` | Vurgu dolgusu üzerindeki metin (birincil düğme, toggle) |

**Kontrast ölçümü:** Kartlar, Mica/Acrylic'in açık ve koyu duvar kağıtlarıyla alabileceği zemin aralığı üzerine bindirilerek ölçüldü (açık: `L` 0.84–1.0, koyu: `L` 0.17–0.38; odak kaybındaki düz renk dahil). `--text-1`/`--text-2` hem kartta hem çıplak zeminde ≥ 4.5:1, `--text-3` kartta ≥ 4.5:1, sinyaller ≥ 3:1. Sinyal renkleri **asla gövde metni olarak kullanılmaz**; yalnızca yay, çubuk ve glif çizer. Başlangıç önerisindeki açık tema `ok`/`warn` değerleri ve koyu `--text-3` bu eşiklerin altında kaldığı için koyulaştırıldı/açıldı.

**Durum eşikleri** (varsayılan, ayarlanabilir): `< 75` ok, `75–90` warn, `≥ 90` crit.

**Renk körlüğü:** Durum asla yalnızca renkle ifade edilmez.
- Kritik durumda halkanın ucunda bir çentik ve metinde ikon bulunur.
- Uyarı durumunda üçgen glif kullanılır.
- Tahmini değerler kesikli çizgi ve "≈" işaretiyle gösterilir.

**Kontrast:** Metinde WCAG AA (4.5:1) sağlanır. Veri çizgileri zeminle en az 3:1 kontrast oluşturur.

## 3. Tipografi

- **UI metni:** `"Segoe UI Variable Text", "Segoe UI", system-ui` (Windows); macOS'ta `-apple-system`. Ek font yüklenmez.
- **Okuma değerleri (enstrüman rakamları):** **Geist Mono** (OFL, v1.8.2), `wght` ekseni korunarak alt kümesi alınmış variable woff2: **12,8 KB** (bütçe ≤ 25 KB). Kapsam: yazdırılabilir ASCII, Türkçe harfler (`çğıöşüÇĞİÖŞÜ`), `NBSP ≈ ▲ ▼ · − …`. Korunan OpenType özellikleri: `kern`, `tnum`, `zero`, `case`. Üretim: `scripts/subset-font.py`; lisans `app/src/lib/fonts/OFL.txt`. Mono yüz yalnızca okuma değerlerinde (`.readout`) kullanılır, etiket ve cümlelerde kullanılmaz.
- Mono yüzde boşluk bir rakam kadar geniştir ve "2 sa 30 dk" gibi değerleri dağıtır. Bu yüzden `.readout` kelime aralığını 0,25 em daraltır (Adım 18j). Bir bileşen `.readout` sınıfını arayüz yüzüyle yazılmış bir cümlede kullanıyorsa `word-spacing: normal` vermek zorundadır; yoksa cümlenin boşlukları kaybolur (Örüntüler'deki okuma satırları böyledir).
- Tüm sayılarda `font-variant-numeric: tabular-nums` kullanılır, böylece geri sayım sırasında metin titremez.

**Ölçek:**

| Stil | Değer | Kullanım |
|---|---|---|
| `display` | 32/36 mono | Halka merkezi |
| `title` | 15/20 semibold | |
| `body` | 13/18 | |
| `caption` | 11/14 | |
| `micro` | 10/12 | Tick etiketleri |

## 4. Bileşenler

### Ring gauge (ikili halka)

- **Dış halka (haftalık):** kalınlık 6 px. **İç halka (5 saatlik pencere):** kalınlık 10 px. Halkalar arasında 4 px boşluk bulunur. 25/50/75 noktalarında 1 px tick'ler yer alır.
- **Projeksiyon yayı:** Mevcut hızla reset anında ulaşılacak yüzdeyi, dolu yayın devamında **soluk bir "hayalet" yay** olarak gösterir. Hayalet yay 100'ü aşıyorsa uç noktada crit rengi ve ▲ glifi kullanılır.
- **Merkez:** Büyük punto (`display`) ile 5 saatlik %, altında küçük punto ile yalnızca kalan süre (`1 sa 48 dk`); "… sonra yenilenir" cümlesi halka boşluğuna sığmaz, limit satırında tam cümle kullanılır.
- **Geometri (bileşen, 168 px tasarım boyu):** dış halka yarıçapı 77, iç halka 65; tick'ler 60–80 arası, yayların altında çizilir (yalnızca track üzerinde görünür). Tahmini yay `--signal-est` rengindedir ve maske ile kesikli çizilir. Kritik çentik: yayın sonundan önce %1,5'lik boşluk ve %1,5'lik uç. Hayalet yay %30 opaklıktadır; 100'ü aşarsa crit rengine döner ve 12 yönünde ▲ çizilir. Bayat veride yaylar %50 opaklık, merkez rakam `--text-3`.
- **Tek halka (5 saatlik pencere yok, ADR-041):** Hesapta 5 saatlik pencere yoksa haftalık limit iki halkanın bandını tek başına doldurur: yarıçap 70, kalınlık 20 (dış halkanın dış kenarından iç halkanın iç kenarına). Merkezde haftalık % ve kalan süre gösterilir. Boş bir iç halka çizilmez; boş iç halka "henüz okuma yok" demektir, "pencere yok" değil. Halkanın altında bilgi notu yer alır: "Bu hesapta 5 saatlik pencere yok. Yalnızca haftalık limitler geçerli."
- **Animasyon:** Değer değiştiğinde 400 ms ease-out ile geçiş yapılır ve bir kez radar taraması (conic gradient, 600 ms) oynar. **Sürekli animasyon yoktur.** Bu kural boşta CPU bütçesi gereği zorunludur.

### Limit satırı

`[ikon] Etiket ........ %72  ·  1 sa 48 dk` ve altında ince bir çubuk. Scoped limitler (örneğin "Fable · haftalık") girintili bir alt satırda gösterilir.
- **Zaman işareti (ADR-044, ADR-048):** Çubuğun üzerinde, pencerenin geçen zamanını gösteren 2 px'lik dikey çizgi (`--text-1`, kart renginde ince bir hâle ile). Saatle yer değiştirir, geçiş efekti yoktur. Penceresi bilinmeyen limitte çizilmez.
- **Panelde (`stacked`):** Halkanın yanındaki dar sütunda geri sayım çubuğun altına iner: `Etiket ..... %72`, çubuk, `1 sa 48 dk sonra yenilenir`. Haftalık ve scoped limitler mutlak zamanı gösterir (`Cum 17:35'te yenilenir`). (ADR-032)

### Oturum satırı

İki satır (ADR-032; tek satır 360 px'te çevirilerle sığmıyordu):
```
● ad  proje                 ≈ %9 bu pencere
  Meşgul · 12,4k tok/dk
```
- Ad sırası: oturum adı → başlık → proje → "Adsız oturum". Proje ad olarak kullanıldıysa tekrar yazılmaz.
- **Ayrıntı görünümünde (ADR-048):** İkinci satıra API karşılığı maliyet eklenir (`API $2,57`, tooltip'te "fatura değil"). Karşılaştıracak bir şey varken altında 3 px'lik bir bar çizilir: ≈pay kesikli (`--signal-est`), maliyet payı düz.
- Durum noktası: busy → nabız atan nokta (yalnızca 2 kez atar, sürekli değil); idle → içi boş daire. Canlı olmayan satırlar soluktur.

### Kaynak rozeti

Küçük bir rozet: `canlı` (S1), `API` (S2) veya `tahmini`. Rozetin tooltip'i son güncelleme zamanını gösterir. Özet görünümünde tek rozet alt bilgidedir ve birincil limitin (5 saatlik, yoksa haftalık) kaynağını gösterir; tahmini değerler satırlarda ayrıca `≈` ile işaretlenir. Ayrıntı görünümünde her limitin kendi rozeti vardır.

### Görünüm geçişi (panel)

Başlığın altında iki eşit düğmeli bir segment kontrolü: `Özet | Ayrıntı` (ADR-048). Seçili düğme `--track` zeminli ve kalındır. Klavye: ←/→, `Ctrl+Tab`. Limit verisi yokken gösterilmez. Pencereye sığmayan içerik (Ayrıntı, çok oturum) panelin içinde kayar; başlık ve geçiş de kayar. Kaydırma çubuğu ortak çubuktur (aşağıda "Kaydırma çubuğu").

### Zaman şeridi ve kullanım grafiği (panel, Ayrıntı)

- **Şerit:** 12 px yüksekliğinde, 3 px köşeli. Dolgu limitin sinyal rengindedir. Yerel gece yarıları noktalı (`--text-2`), reset'ten itibaren her 24 saat düz 1 px çizgi. Üstte gün adları (gün yeterince genişse), altta 24 saatlik işaretlerde zaman çizgisinin değeri (`--text-3`) ve kalın "▲ şimdi". Bir değer "şimdi" işaretine kelimenin uzandığı tarafta %20'den, öbür tarafta %10'dan fazla yaklaşmaz.
- **Grafik:** Şeritle aynı genişlikte, 96 px yüksekliğinde satır içi SVG. Kullanım eğrisi 2 px, altı %18 dolgulu; zaman çizgisi `--text-3` kesikli; 75/90 eşikleri sinyal renklerinde, soluk ve noktalı; gün çizgileri `--stroke`; "şimdi" çizgisi `--text-2`. Kenar çizgileri ölçekten bağımsızdır (`vector-effect: non-scaling-stroke`).
- **Açıklama:** Grafiğin altında: reset zamanı (limit satırlarındaki `Sal 21:52'de yenilenir` kalıbıyla), noktalı/düz çizgilerin anlamı, zaman çizgisi ve kullanım için küçük örnek işaretler.

### Ana pencere kabuğu (Adım 15a)

- Native başlık çubuğu + Mica (kullanıcı kararı). Başlık `Sayfa – TokenRadar` biçimindedir ve `document.title`'ı izler.
- Solda 200 px navigasyon: 16 px simge + etiket, 36 px satır. Seçili satır `--surface-2` zeminli, yarı kalın, simgesi `--accent` renginde; solda 3 px'lik seçim hapı. Ayarlar en altta ayrı bir bağlantıdır.
- **Ayarlar sayfasında gezinme dönüşür** (Adım 18c, ADR-073): en üstte "Geri" (sol ok simgesi), altında `--type-caption` "Ayarlar" etiketi ve altı bölüm. Bölüm satırlarında simge yoktur; adları sayfa adlarıyla aynı hizadadır. Sayfa başlığı bölümün adıdır. Statusline bölümünde başlık görsel olarak gizlenir.
- İçerik: `--type-heading` (600 20/28) sayfa başlığı, altında kartlar; boşluk `--space-4`.
- Kısayollar: `Ctrl+1..5` sayfalar, `Ctrl+,` ayarlar.

### Sayfalar arası bağlantılar (Adım 18e, ADR-075)

- **Çıkmaz yok:** bir sayfada adı geçen her oturum, proje ve limit penceresi kendi sayfasına (pencere için çekmecesine) götürür. Örnekler: oturum ayrıntısındaki proje rozeti ve limit payı satırları, proje ayrıntısındaki hafta çubukları, "Bu hafta" kartının köşesindeki hafta başlangıcı, grafik bantları ve oturum şeridi, haftalık döngülerdeki kapsamlı limit değerleri.
- **Görünüm:** satır içi bağlantı metin rengini korur (`--text-1` ya da bulunduğu yerin rengi), altı çizili değildir. Üzerine gelince altı çizilir; ikincil bağlantılar (`--text-2`) aynı anda `--text-1`'e döner. Rozet ve çubuk gibi bağlantılı nesneler de üzerine gelince zemin (`--surface-1`) ya da alt çizgiyle tepki verir. Klavye odağı `--focus-ring` 2 px'tir.
- **Satırın tamamı bağlantıysa** ve içinde ikinci bir bağlantı olacaksa satır `<a>` olmaz: ilk hücredeki bağlantı `::after` ile satırı kaplar ("gerilmiş bağlantı"), iç bağlantı `z-index` ile üstte durur (haftalık döngüler).
- **"← Geri"** ayrıntı sayfasının üstündedir ve kullanıcının geldiği sayfaya, onun adıyla döner: "← orbit-api projesine dön", "← Genel Bakış'a dön", "← Pencereye dön". Geldiği sayfa bilinmiyorsa (dış bağlantı, yeni pencere) sayfanın kendi listesine, son filtreleriyle döner. Uzun ad tek satırda üç noktayla kısalır, tam metin ipucundadır.
- **Pencere çekmecesinin "Kapat"ı** ve Escape çekmecenin açıldığı sayfaya döner; bilinmiyorsa pencere listesine.
- **"Tümü" bağlantıları** (Genel Bakış'taki en çok tüketenler listelerinin altında, `--type-caption`, `--text-2`, sonda `→`) listenin kapsamını taşır: haftanın tam başlangıç anından bu yana, aynı sıralamayla.
- **"… beri" çipi:** bir bağlantının kurduğu "belli bir andan bu yana" aralığının segment kontrolünde düğmesi yoktur. Filtre satırında segmentin yanında, vurgu çerçeveli bir çip olarak görünür ("Çar 18 Kas 11:00'den beri ×"). × aralığı varsayılana döndürür. Segmentte seçili düğme yokken klavye odağı ilk düğmeye gider.
- **Grafik bantları:** bağlantılı bandın üzerinde imleç el olur ve ipucunun son satırı "Pencereyi açmak için tıklayın" der. Bu yalnızca fare kısayoludur; aynı pencerelere klavyeyle Pencereler sayfasından ulaşılır.

### Zaman grafiği (ana pencere, uPlot)

- Çizgiler 2 px; düz serinin altı %14 dolgulu, tahmin kesikli (`5 4`) ve dolgusuz.
- **Renk limite bağlıdır, sıraya değil** (ADR-066): 5 saatlik `--signal-ok`, haftalık `--series-2`, "Diğer" `--signal-other`. Tek çizgi kaldığında da haftalık mavi kalır.
- Bantlar: limit pencereleri dönüşümlü olarak `--text-1` %4 ile, limitine ulaşmış pencere `--signal-crit` %14 ile, tahmini pencere `--text-2` %8 ile boyanır.
- 75/90 eşikleri kesikli: 75 `--chart-warn`, 90 `--signal-crit`, ikisi de tam güçte (Adım 18m; önceden %75 ve %60). `--chart-warn` yalnızca bu çizgi içindir (Adım 18j): açık temada `--signal-warn` beyazın üstünde seyrelince zeytin rengine dönüyordu; ince çizgi metin kontrastı gerektirmediği için daha açık ve doygun bir turuncu kullanır. Koyu temada `--signal-warn` ile aynıdır. Izgara `--stroke`, eksen yazısı `--text-2`, 11 px.
- İmleç dikey kesikli çizgi (`--text-3`) ve ortak ipucu: başlıkta zaman (`Per 19 Kas 14:05`), her çizgi için 12 px'lik örnek işaret + ad + değer (tahminde `≈`). Sağ kenara yaklaşınca ipucu sola döner. İpucu imleci yalnızca yatayda izler (Adım 18j): dikeyde çizim alanının üstüne, o andaki değerlerin çoğu oradaysa altına sabitlenir; böylece okunan çizgiyi örtmez (`chart/tooltip.ts`).
- İki ve daha fazla çizgide grafiğin altında açıklama (legend) bulunur; tek çizgide kartın başlığı adı verir.
- Grafik yalnızca ekrandayken kurulur. Tema ya da dil değişince yeniden kurulur; genişlik değişince yalnızca boyutlanır. Animasyon yoktur.

### Tempo grafiği (Genel Bakış, Adım 18g-b, ADR-077)

- Genel Bakış grafiğinin kartı "Limit kullanımı" adını taşır, köşesinde aralık seçici vardır: **Bu hafta** (varsayılan) · 7 gün · 30 gün. Seçim adreste durur (`chart=`). 30 günde oturum şeridi yoktur.
- "Bu hafta" görünümünde x ekseni hafta başlangıcından geçen süredir; gün çizgileri bu haftanın gün adlarını taşır. Önceki haftalar kendi başlangıçlarına hizalanır, takvim gününe değil.
- Eğriler basamaklıdır (okumalar tam sayı). Hepsi haftalık rengindedir (`--series-2`, ADR-066). Haftalar renkle değil çizgi biçimiyle ayrışır (Adım 18m; önceden dört soluk çizgi):
  - bu hafta: 2 px, altı %14 dolgulu;
  - önceki hafta: 1,5 px, aynı renkte kesikli (`5 4`). Lejantta kesikli örnekle, sıfırlaması bu haftanın başlangıcına denk geliyorsa "Geçen hafta", değilse tarihiyle adlanır;
  - daha eski haftalar: tek bir en düşük–en yüksek bandı, %12 dolgu.
- 75/90 eşikleri zaman grafiğindeki gibi kesiklidir. "Şimdi" `--text-2` noktalı dikey çizgidir.
- Grafiğin üstünde tek cümle: geçen haftanın bu anındaki değer ve şimdiki değer. Önceki hafta yoksa "karşılaştırma ilk hafta kapanınca başlar", o anda okuma yoksa (boşluk) yalnızca şimdiki değer yazılır.
- Tahmini haftalar çizilmez; grafiğin altındaki not kaç haftanın dışarıda kaldığını söyler. İpucu her haftayı tarihiyle adlandırır, lejant da öyle.

### Oturum maliyet grafiği (Adım 16a)

- 5 dakikalık kovalarda maliyet, model **ailesine** göre yığılmış çubuk. Kova sayısı 1.500'ü geçerse çekirdek kovaları genişletir; altta "Bir çubuk 5 dk" yazar.
- **Renk aileye bağlıdır, sıraya değil:** Opus `--series-2`, Fable `--series-3`, Sonnet `--series-4`, Haiku `--series-5`, geri kalanlar `--text-3` ("Diğer modeller"). Yığın sırası alttan bu sıradır. Dört renk dataviz doğrulayıcısından tüm çiftlerle, iki temada, en zor kart zemininde (açık `#eeeff1`, koyu `#282d33`) geçti: CVD ΔE ≥ 8, normal görüş ≥ 18, kontrast ≥ 3:1.
- Komşu çubuklar ve yığın parçaları arasında, çubuk 4 px'ten genişse 1 px zemin boşluğu bırakılır.
- Arka planda oturumun dokunduğu 5 saatlik pencereler (yoksa haftalık) zaman grafiğindeki bantlarla aynı renklerle boyanır. Limitine ulaşmış pencere bant olarak boyanmaz (Adım 18j): bir haftalık pencere bütün grafiği kırmızıya boyuyordu. Yerine pencerenin üst kenarında 3 px'lik `--signal-crit` %75 çizgi çizilir; açıklamadaki örnek de aynı çizgidir.
- İpucu: kovanın zamanı ve aile başına maliyet. Grafiğin altındaki açıklama aileleri toplam maliyetleriyle adlandırır; aile içindeki modeller açıklamanın ipucundadır.
- uPlot değil canvas: yığılmış çubuk için ayrı bir eklenti gerekirdi.

### Oturum hikâyesi grafiği (Adım 18l, ADR-083)

- Maliyet grafiğinin yerini alır, başlığı "Zaman içinde"dir. Tek canvas üç şeridi aynı zaman ekseninde çizer: üstte maliyet çubukları (120 px), 18 px boşluk, bağlam şeridi (64 px), altında alt ajan satırları (her biri 6 px, araları 3 px, en çok 6 satır), en altta saat ekseni.
- **Bağlam çizgisi** `--text-2`, 1,5 px, basamaklıdır: değer kovanın başında değişir ve isteksiz kovalardan bir sonraki isteğe kadar taşınır (kullanıcı kararı; bağlam bir durumdur). Taşınan değer ipucunda "taşındı" diye yazılır. Eksen token cinsindendir (`chart-axis-count`: "200 bin", "1,2 Mn"), iki adımda bir etiket.
- **Compact işaretleri** kendi anlarında dikey 1 px çizgi ve 3 px yarıçaplı yuvarlaktır; yuvarlak `pre_tokens` yüksekliğindedir. Otomatik compact dolu, elle compact içi boş (`--surface-1` dolgu, `--text-2` çerçeve). Değeri olmayan işaret tabandadır.
- **Alt ajan çubukları** renk taşımaz: `--text-2` %70 (oklab). Tıklama ya da Enter "Alt ajanlar" kartındaki satıra kaydırır ve odaklar; satır vurgu kenarlığı ve zemini alır. Altı satıra sığmayanlar açıklamada "ve N alt ajan daha" olarak sayılır. Hiç satır yokken yalnızca zamanı bilinmeyen alt ajanlar varsa açıklama bunu söyler.
- **Ham olay kapsamı:** kapsam `none` ise bağlam şeridinin yerinde aynı yükseklikte kesikli çerçeveli not durur, sayfa kaymaz. `partial` ise kartın altındaki not eski kısmın çizilmediğini söyler.
- **İpucu** imlecin altındaki an için üç şeridi birlikte okur: kova zamanı, aile maliyetleri, bağlam, o kovadaki compact'lar ve çalışan alt ajanlar (en çok 3, kalanı sayılır). İpucu bir zaman damgasına bağlıdır; canlı oturumun 10 sn'lik yenilemesi onu kapatmaz.
- **Klavye:** grafik odaklanabilir (`role="application"`, görünmez tuş açıklaması `aria-describedby` ile). ← → bir kova, Home/End uçlar, Escape kapatır. İpucu metni `aria-live` ile okunur.
- Açıklama: aileler toplamlarıyla, limit çizgisi, "Bağlam", görülen compact türleri, "Alt ajanlar".
- Grafik kodu tembel yüklenir (`import("./StoryChart.svelte")`); beklerken aynı yükseklikte iskelet durur.

### Oturum listesi (Adım 16a)

- Sabit 44 px satır, yalnızca görünen satırlar ve her yanda 6 satır tampon çizilir. Kart içinde kendi kaydırma alanı; başlık satırı sabittir.
- Sütunlar: durum noktası · ad (ortadan kısaltılır, tam ad ipucunda) + proje + "Transcript silindi" rozeti · son etkinlik (göreli; başlangıç ve son etkinlik ipucunda, Adım 18h) · etkin süre (Adım 18k; ilk ve son etkinlik arası ipucunda) · ilk iki model rozeti (+N) · maliyet · token (dört türün kırılımı ve istek sayısı ipucunda) · etki · alt ajan sayısı (başlığı "Ajan"; Adım 18j'den önce yalnızca `↳` idi) · satır menüsü düğmesi.
- Claude Code'un API çağrısı olmadan yazdığı `<synthetic>` kaydı model sayılmaz (Adım 18j): rozetlerde, model tablosunda ve model karışımında gösterilmez.
- **Filtre satırı iki sıraya bölünür** (Adım 18j), sayfa genişliği bir sıraya yetmediğinde: üst sırada arama (kalan genişliği alır), aralık ve varsa "… beri" çipi, sağda "Dışa aktar…"; alt sırada seçiciler, anahtarlar ve sıralama. Öğeler tek tek alt satıra düşmez. Eşik: oturumlarda 1.140 px (projeye kilitli listede 700 px), projelerde 950 px (ağaçta 1.140 px). Dar düzende açılır kutular 140 px'e, proje seçici 150 px'e iner.
- **Açılır kutu (`Select`)** proje seçiciyle aynı görünür (Adım 18j): tarayıcının oku yerine `▾`. Ok sarmalayıcının `::after` öğesidir, ayrı bir DOM öğesi değildir.
- Etki: haftalık pay her zaman `≈`; haftalık yoksa 5 saatlik payların toplamı. Düşük güven soluk.
- Klavye: ızgara tek odak noktasıdır, etkin satırı `aria-activedescendant` gösterir. ↑↓, Page Up/Down, Home/End, Enter. Etkin satır `--row-hover` zemin ve solda 2 px vurgu; fare altındaki satır da aynı zemini alır.
- Rozetler: 1 px `--stroke` çerçeve, `--text-2` metin; proje rozeti vurgu çerçeveli, silinmiş transcript kesik çerçeveli ve `--text-3`.

### Liste özeti, başlıktan sıralama ve liste sonu (Adım 18h, ADR-078)

- **Özet satırı:** filtre satırının altında, `--type-caption` ve `--text-2`, parçalar arasında `--text-3` renkli `·`. Oturumlarda "N oturum · maliyet · N token"; Projelerde başta "N proje" da vardır. Sayılar tablo rakamlıdır.
  - Ayrı bir sorgudan, liste boyandıktan sonra gelir. Yüklenirken satır yüksekliğini korur, gelince liste kaymaz. Filtre değişince eski değerler gösterilmez; canlı yenilemede eskisi yenisi gelene kadar kalır.
  - İpucu toplamın bütün filtrelenmiş kümeyi saydığını ve aynı filtreyle dışa aktarılan dosyanın aynı toplamı verdiğini söyler.
- **Sıralanabilir başlık (`SortHeader`):** başlık hücresinde metin düğmesi. Sıralı sütun `--text-1`, diğerleri başlık rengindedir. Yön oku (`↓`/`↑`) yalnızca sıralı sütunda ve etiketin dışında, sütun boşluğunda durur: sayı sütunlarında etiketin solunda, diğerlerinde sağında. Böylece ok etiketi kaydırmaz ve dar sütunun başlığını kısaltmaz.
  - İlk tıklama azalan yönde sıralar (en çok, en uzun, en yeni önce), ikinci tıklama yönü çevirir. Yön URL'de `dir=asc` olarak durur.
  - Erişilebilirlik: hücre `aria-sort` taşır; düğme Tab ile odaklanır ve kendi tuşlarını tutar (`VirtualList` başlıktan gelen tuşları satırlara uygulamaz).
  - Oturumlar: son etkinlik, etkin süre (Adım 18k; önce ilk ve son etkinlik arasıydı), maliyet, token, etki. Projeler: oturum, son etkinlik, maliyet, haftalık ortalama.
  - Dar düzende sıralama açılır listesi kalır; seçim azalan yönde başlar.
- **Liste sonu:** son sayfa yüklendiğinde kaydırma alanının en altında ortalanmış "Listenin sonu", `--text-3`.
- **Ters tarih:** özel aralıkta başlangıç bitişten sonra seçilirse günler yer değiştirir ve tarih alanlarının yanında `--signal-warn` renkli tek satırlık bir not bunu söyler; bir sonraki değişiklikte kalkar.

### Satır menüsü (Adım 18k, ADR-081)

- Oturum listesi, proje listesi ve proje ağacındaki satırlarda aynı menüyü üç yol açar: satıra sağ tık, Shift+F10 (ya da menü tuşu) ve `⋯` düğmesi. Ağaçta projesi olmayan klasör satırının menüsü yoktur.
- **`⋯` düğmesi** (24 px) listenin en sağındaki ayrı sütundadır. Düğme önceki sütunla arasındaki boşluğa uzanır; sütun ad ve yol sütunlarından 24 px alır, aralığıyla 36 değil. Düğmeyi önceki hücreden 4 px ayırmak 900 px'te kısaltılan metni iki katına çıkardığı için bitişik kalır (açık işler taraması). Yalnızca etkin satırda ve fare altındaki satırda çizilir; kaydırma her satır için düğme ödemez. Düğme Tab sırasında değildir; klavye Shift+F10 kullanır.
- **Menü:** üst katmanda (`popover`) açılır, kaydırma kabı kırpmaz. Sağ tıkta tıklanan noktanın, düğmede ve klavyede `⋯` hücresinin altından başlar. Pencerenin altına sığmazsa yukarı, sağına sığmazsa sola açılır.
  - Zemin `--surface-0-solid`, 1 px `--stroke` çerçeve, `--radius-card`, gölge yok (açılır kutularla aynı). Öğeler `--type-body`, en az 28 px; odaklı öğe `--surface-2`. Gruplar arasında 1 px `--stroke` çizgi.
  - Kapalı öğe listede kalır, metni `--text-3`'tür; nedeni ipucunda ve açıklama olarak durur. Oklar kapalı öğeyi atlar.
  - Klavye: açılınca odak ilk öğededir. ↑↓ döner, Home/End uçlara gider, Enter ve Boşluk seçer, Esc ve Tab kapatır. Kapanınca odak listeye, yani aynı satıra döner. Dışarı tıklama, pencerenin odağı kaybetmesi ve kaydırma menüyü kapatır.
  - Sağ tık yalnızca satırlarda bastırılır; başlıkta ve metin alanlarında tarayıcının menüsü kalır.
- Oturum menüsü: Aç · Devam et · Terminalde aç · Klasörü aç | Kimliği kopyala · Devam komutunu kopyala | Projeyi aç (projenin kendi sayfasındaki listede yoktur). Proje menüsü: Aç · Terminalde aç · Klasörü aç | Yolu kopyala | Oturumlarını listele.
- Sonuç (kopyalandı, terminal açılıyor ya da neden başlamadığı) pencerenin altında ortada, kart görünümlü bir `role="status"` satırında 5 saniye görünür. `claude` bulunamazsa satırda "Komutu kopyala" metin düğmesi de vardır ve satır 12 saniye kalır.
- Menü kodu ve metinleri ilk kullanımda yüklenir (`import()`, `locales/*/actions.ftl`); listelerin ilk yüklemesi taşımaz.

### Proje seçici (Adım 18h, ADR-078)

- ARIA 1.2 combobox: metin alanı, yanında `▾`. 180 px genişlikte, açılır listelerle aynı yükseklik ve zemin. Kapalıyken seçili projenin adını, seçim yoksa "Tüm projeler"i gösterir.
- Açılır kutu alanın altında, en az 320 px genişlikte ve en çok 320 px yükseklikte; zemin `--surface-0-solid`, 1 px `--stroke` çerçeve, gölge yok. Her seçenekte ad (`--type-body`) ve altında yol (`--type-caption`, `--text-2`) vardır; ikisi de sondan kısaltılır.
- Etkin seçenek liste satırı gibi işaretlenir: `--surface-2` zemin ve solda 2 px vurgu. Seçili seçenek kalındır.
- Klavye: ↓/↑ açar ve dolaşır, Enter seçer, Esc kapatır ve metni geri getirir, Tab seçimi değiştirmeden çıkar. Odak hep metin alanındadır (`aria-activedescendant`).
- Arama ad ve yolda, her sözcük ayrı ayrı ve büyük-küçük harf arayüz diline göre (`İ`/`i`) yapılır; iki eğik çizgi de eşleşir. Seçenekler en son etkin proje önce sıralanır, geçici dizinler görünmez.

### Proje listesi ve klasör ağacı (Adım 16b)

- Oturum listesiyle aynı sanal liste: 44 px satır, kart içinde kaydırma, sabit başlık, aynı klavye modeli.
- Sütunlar: ad · yol (mono, ortadan kısaltılır; dar düzende adın altında, sütunun ölçülen genişliğine sığan karakter sayısıyla, Adım 18j) · oturum · son etkinlik (göreli) · maliyet · haftalık ortalama (`≈%4,5/hafta`, soluk) · 8 haftalık maliyet kıvılcımı.
- İlk sütun durum noktasıdır: çalışan oturumu olan proje (Adım 18h). Ağaçta yalnızca proje satırlarında görünür.
- Filtre satırı: arama (Ctrl+F) · zaman aralığı (varsayılan 30 gün) · "Klasöre göre grupla" · "Geçici dizinleri gizle" (varsayılan açık) · sıralama (yalnızca dar düzende; geniş düzende başlıktan) · "Dışa aktar…". Altında özet satırı. Gizli proje varsa sayısı, özet satırının son parçası olarak "Göster" bağlantısıyla birlikte yazılır ("geçici dizinlerde 3 gizli · Göster"). Ayrı satır olsaydı özetle birlikte, satırlardan sonra gelir ve listeyi iterdi. Liste boşsa tam cümleli not ayrı satırda durur. Gizli sayısı özet sorgusundan gelir; bu yüzden her sayfada ve ağaçta aynıdır.
- Ağaç görünümü:
  - Satırlar derinlik başına 16 px girintilenir. Klasörde açma/kapama oku vardır; yol sütununda "N proje" yazar ve bu metin mono değildir.
  - Klasör adı `--text-2`, proje adı `--text-1`.
  - Klavyede → klasörü açar ya da ilk çocuğa iner; ← klasörü kapatır ya da üst klasöre çıkar. Enter projeyi açar.
  - Projesi olmayan tek çocuklu klasörler tek satırda birleşir (`Clients\Orbit`).
  - Kökünde dallanan sürücü ayırıcısıyla yazılır: `D:\` (Adım 18j).
  - Dar düzende klasörün proje sayısı adın yanında değil altındadır; ad satırın tamamını kullanır (Adım 18j).

### Proje ayrıntısı (Adım 16b)

- Üstte "← Geri" bağlantısı (Adım 18e): geldiği sayfaya, yoksa listenin son filtreleriyle döner.
- Başlık: ad (çalışıyorsa önünde nokta), tam yol (mono) ve yanında "İlk görülme …" (`--type-caption`, `--text-2`; Adım 18k). Altında eylem satırı: "Terminalde aç", "Klasörü aç" ve "Yolu kopyala" metin düğmeleri (çözülmemiş yolda gösterilmez); sonuç satırın sonunda durur. Sonra aralık seçici ve altı okuma: maliyet, oturum, oturum başına maliyet, etkin gün (Adım 18k), son etkinlik, haftalık ortalama (`≈`, soluk).
- Aralık seçici (Adım 18h, ADR-078) sayfanın tek seçicisidir: başlık, model karışımı, token kırılımı, en pahalı oturumlar ve liste onu izler; 8 haftalık çubuklar izlemez. Listeden açılan sayfa listenin aralığıyla gelir, varsayılan 30 gündür.
- "Haftalık etki" kartı son 8 haftalık pencereyi çubuklarla gösterir. Rengi `--series-2`'dir, çünkü haftalık limit (ADR-066). Tahmini pencereler kesikli çerçeveli ve içi boştur; değerleri soluktur. 8'den az hafta varsa çubuklar kartın genişliğini paylaşır (Adım 18j; önceden sağa yaslanıyor, kartın solu boş kalıyordu). Ölçek en az 1 puandır (maliyette 1 $): tek haftası `≈%0` olan projede çubuk tam boy çizilmez. Hiçbir haftada pay yoksa çubuklar maliyeti gösterir ve not bunu söyler.
- Yan yana iki kart: model karışımı (Genel Bakış'taki büyüklük listesi; değer "maliyet · token") ve token kırılımı. Altında tam genişlikte en pahalı 5 oturum: başlıklar uzun olduğu için üçüncü sütuna sıkıştırılmaz. Oturumlar tek ızgarada durur, böylece sayı sütunları hizalı kalır. Payı olmayan oturumda sütun boş kalmaz, `–` yazar (Adım 18j).
- Yan yana kartlar kendi içeriklerinin boyundadır (`align-items: start`, Adım 18j); kısa olan komşusunun boyuna uzayıp yarısı boş kalmaz. Oturum ayrıntısı ve Örüntüler'deki kart çiftleri de böyledir.
- Altta projeye kilitli oturum listesi: proje seçici, satırlardaki proje adı ve aralık seçicisi gizlidir (aralık sayfanın üstündekidir), filtreler bu sayfanın URL parçasında durur.
- **Etkinlik kartı (Adım 18l, ADR-083):** "Haftalık etki"nin üstündedir ve aralık seçiciyi izler. Yerel günlerde, aralık 92 günden uzunsa haftalarda model ailesine göre yığılı çubuklar (160 px), renkler oturum grafiğindeki ailelerle aynı. Köşede "API karşılığı · Token" seçicisi (`Segmented`). Tarih etiketleri sağdan sayılır; en yeni çubuk her zaman etiketlidir, kenara yakınsa etiket kenarda biter. İpucu: tarih ya da hafta aralığı, aile değerleri, toplam ve "tıklayınca süzer" ipucu. Tıklama, Enter ya da Boşluk listeyi o çubuğun aralığına süzer; seçili çubuk `--accent` %16 zemin ve alt çizgi alır, ikinci tıklama kaldırır. ← → Home End çubuklar arasında gezer. Kart başlığı bekletmez: veri ayrı gelir, beklerken aynı yükseklikte iskelet durur.
- **Dallar kartı:** dal · oturum · API karşılığı · token · son etkinlik tablosu. En pahalı 8 dal bağlantıdır; tıklama listeyi o dala süzer, seçili satır vurgulanır, ikinci tıklama kaldırır. Ardından tıklanamayan "Diğer N dal" satırı (`--text-2`), sonra "Dal yok" (ipucu: git deposu dışında ya da ayrık HEAD). Altındaki not, oturum içinde dal değişirse maliyetin son dala yazıldığını söyler. Projede hiç dal yoksa kart gösterilmez.

### Oturum ayrıntısı (Adım 18h, ADR-078)

- Başlığın altında `--type-caption` iki satır: "Başlangıç … · son etkinlik …" ve oturum kimliği (mono).
- **Eylem satırı (Adım 18k, ADR-081):** "Devam et" sayfanın tek dolu (`primary`) düğmesidir; ardından "Terminalde aç", "Klasörü aç", "Kimliği kopyala" ve "Devam komutunu kopyala" metin düğmeleri gelir. Çalışan oturumda ve transcript'i silinmiş oturumda "Devam et" kapalıdır ve ipucu nedenini söyler. Sonuç satırın sonunda durur (`role="status"`). Kopyalanan komut yalnızca kimliği taşır (`claude --resume <kimlik>`).
- Okumalar: maliyet, token, etkin süre (ilk ve son etkinlik arası ipucunda), istek, istek başına maliyet, alt ajan (Adım 18k), compact (Adım 18l).
- Yan yana iki kart: token kırılımı (büyüklük listesi, altında "Çıktının içinde düşünme" satırı ve tam toplam) ve model tablosu (model · maliyet · token · istek, en pahalı önce). Ham olayları saklama süresinden eski olan oturumda düşünme `–` yazar ve ipucu nedenini söyler.
- Tablolarda ad sütunu boş genişliği alır; sayı sütunları metinleri kadardır ve satırın sonunda yan yana durur (Adım 18j).
- Alt ajanlar maliyete göre sıralıdır; her satırın sonunda başlangıç saati ve süre (`01:22 · 31 dk`) vardır, tam zamanlar ipucundadır.
- Efor rozetlerinin ipucunda ilk ve son görülme vardır. "Ayrıntılar" kartında efor ve klasör satırları ilk ve son görülmeyi `--text-2` ile yazar.

### Pencereler sayfası (Adım 17a, ADR-070)

- Filtre satırı: görünüm (Haftalık döngüler · 5 saatlik pencereler · Liste), aralık (Bu hafta · 4 hafta · 12 hafta · Tümü · Özel; ilk üçü limit haftalarına hizalı, Adım 18g-b) ve sağda "Dışa aktar…". 5 saatlik sekme yalnızca hesapta 5 saatlik pencere varsa görünür.
- **Haftalık döngüler** tablosu, her haftalık pencere için bir satır:
  - Yedi gün mini çubuklarla çizilir, tüm tablo için tek ölçek. Bütün haftalar aynı günde başlıyorsa başlıkta günlerin baş harfleri yazar; tablonun altındaki not ölçeği verir ("En yüksek çubuk ≈%16.", Adım 18j). Renk `--series-2`'dir (haftalık, ADR-066). Gelecek günlerin taban çizgisi noktalıdır.
  - Limite takılan günün çerçevesi `--signal-crit`'tir. "Limite takıldı" sütunu aynı bilgiyi simge ve metinle verir (gün ve saat); renk tek başına taşımaz.
  - Tahmini haftanın çubukları kesikli çerçeveli ve içi boştur, tepe `≈` ile ve soluk yazılır, "Tahmini" etiketi kesikli kenarlıklıdır.
  - Tablonun altındaki not günlerin `≈` tahmin olduğunu, "Diğer"i içermediğini ve toplamlarının tepenin altında kalabileceğini söyler.
  - **Fark** sütunu (Adım 18g-b): önceki haftaya göre tepe puanı ve altında soluk maliyet yüzdesi, işaretli (`+12 puan`, `−18%`; eksi işareti U+2212). Tahmine dayanan fark `≈` taşır. Açık haftada `–`. Sütun en az 72 px'tir, yer varsa tek satıra genişler; yoksa maliyet satırı "maliyet" ile değerin arasından kırılır (Türkçe metin daha uzun). Dar düzene geçiş eşiği 1.000 px'tir (Adım 18j; 900 px'te Türkçe metin sütunları sıkıştırıyordu). Dar düzende kapsamlı limitin başlığı kısa adıdır ("Fable"), tam ad ipucunda. Projesi olmayan pay satırı ("Proje yok") soluk ve eğiktir.
- **Haftalık özet kartı** (Adım 18g-b): tablonun üstünde son kapanan haftanın özeti. Bildirimdeki satırların aynısı, başlıkta tarih aralığı ve kaynağı: "Saklandı: tarih" düz kenarlıklı etiket, "Sonradan hesaplandı" kesikli kenarlıklı etiket. "Haftayı aç" çekmeceyi açar, × kartı o hafta için kapatır. Hafta bir haftadan eskiyse kart gösterilmez.
- **5 saatlik şerit:** her yerel gün bir satır, en yenisi üstte, 24 saat soldan sağa. Pencere bloğunun dolgusu tepeyle koyulaşır (`--signal-ok` karışımı, ADR-066). Limite takılan blok `--signal-crit` çerçevelidir, tahmini blok kesikli. Lejant cümlesi bunu söyler; satırlar sanal kaydırılır.
- **Pencere çekmecesi** sağdan açılan modal bir paneldir (Escape ya da "Kapat" açıldığı sayfaya, yoksa listeye döner):
  - Kapanmış haftalık pencerede önce o haftanın özet kartı (kapatma düğmesi ve bağlantı olmadan).
  - Kullanım eğrisi (zaman grafiği, 75 ve 90 eşikleri). Tahmini pencerede yerine not vardır. Limite takılan pencerede soluk `--signal-crit` bandı ilk %100 okumasından sıfırlamaya kadar uzanır (Adım 18m); önceden bütün pencereyi boyuyordu. Tepe etiketi üst ızgara çizgisine ortalanır. Altında açıklama paneli vardır (bkz. Grafik etkileşimi).
  - Oturum katkıları: en büyük dört oturum `--series-2…5` sırasıyla, "Diğer oturumlar" `--text-3`; yığılı alan, 1 px zemin rengi ayırıcı. Lejant her zaman vardır, üzerine gelince dikey çizgi ve değerler çıkar. Yığın, üstündeki kullanım eğrisiyle aynı çizim alanını ve zaman eksenini kullanır (Adım 18j): sol kenarı eğrinin `bbox`'ından okunur, tepe değeri eksen boşluğunda yazar, altında aynı gün etiketleri vardır ve sütunlar kendi zamanlarına yerleşir. "Diğer oturumlar" %30 opaklıkla çizilir.
  - Başlığın altındaki özet satırında etiketler `--type-caption`, yalnızca değerler mono'dur (Adım 18j). Bildirim saatleri de mono değildir.
  - Pay tablosu oturumlara bağlantı verir; "Diğer (claude.ai, Desktop)" ayrı satırdır.
  - Bildirimler listesi; boşsa kaydın 30 gün tutulduğunu söyler.

### Örüntüler sayfası (Adım 17a, ADR-070)

- **Isı haritası (gün × saat):** satırlar yerelin hafta düzeninde (TR Pazartesi, EN Pazar), sütunlar yerel saat. Tek renk tonu, açıktan koyuya: vurgu rengi zemin rengine beş adımda karışır; kullanım yoksa hücre zemin rengindedir. Altta "Az … Çok" lejantı. Üzerine gelinen hücre çerçevelenir, okuma satırı gün, saat, toplam ve etkin gün ortalamasını yazar. Ölçü seçici kartın köşesindedir.
- **Gün içi dağılım:** saat başına iki çubuk, hafta içi `--series-2` ve hafta sonu `--series-3`, lejantlı, tek ölçek. Eksen yoktur. En yüksek değer kesikli üst çizginin hemen üstünde, solda yazar (Adım 18m; 18j'de alttaki nottaydı). Çubuk çifti saat yuvasının ≈ %70'ini kaplar. Altında okuma satırı vardır, varsayılanı en yoğun saattir. Limit riski grafiği ölçeği hâlâ alttaki notta verir ("En yüksek çubuk 7 pencere.").
- Isı haritasının altındaki `≈` notunun satırı her ölçüde yer tutar (Adım 18j); ölçü değişince alttaki kartlar kaymaz.
- **İlk yükleme:** ısı haritasının altındaki kartlar (saat/eşik çifti, model karışımı, kapasite) iskeletle değil, verileriyle birlikte tek seferde gelir (açık işler taraması, 2026-12-06). Eşik günleri kartının boyu hafta sayısına bağlıdır ve sorgudan önce bilinemez; iskeleti alttaki kartı itiyordu. Aralık değişince eski kartlar yeni veri gelene kadar yerinde kalır.
- **Limit riski:** her başlangıç saati için tüm pencereler `--stroke`, %90'a ulaşanlar açık kırmızı, takılanlar `--signal-crit`. Üst cümle i18n şablonundan gelir. 5 saatlik penceresi olmayan hesapta boş durum, az veride "yeterli veri yok".
- **Haftalık eşik günleri** (Adım 18g-b, 5 saatlik penceresi olmayan hesapta limit riskinin yerine): üstte tipik gün cümleleri (en az 4 ölçülmüş hafta), altında her kapanmış hafta bir satır. Satırda 7 günlük iz ve 75 / 90 / 100 etiketli işaretler: `--signal-warn`, `--signal-crit` karışımı, `--signal-crit`. Okuma boşluğundan sonra fark edilen geçiş içi boş, kesikli işarettir ve metinde "en geç N. gün" yazar. Satırın sonunda aynı bilgi sözle; eşik geçilmediyse "%75'e ulaşılmadı (tepe %53)". İz, geçilen her eşik için bir şerittir; hiçbir eşik geçilmediyse tek boş şerittir, böylece boş şerit çizilmez (Adım 18j, açık işler taraması). Renk tek başına bilgi taşımaz.
- **Model karışımı:** haftalık yığılı paylar, renk aileye bağlıdır (oturum maliyet grafiğindeki gibi), 2 px zemin rengi ayırıcı, lejantlı. Aralıkta tek hafta varsa alan yerine kart genişliğinde tek yatay yığılı çubuk, paylar lejantta (Adım 18j; önceden 56 px'lik dikey sütundu). Çok haftada her haftanın altında tarihi yazar; 8'den fazlaysa en yeniden geriye eşit aralıkla.

### Grafiklerden keşif (Adım 18i, ADR-079)

- **Kapsamlı limit çizgisi:** Genel Bakış grafiğinin her aralığında kapsamlı haftalık limit (ör. Fable) isteğe bağlı bir çizgidir. Renk `--series-3`, 2 px, dolgusuz, bant eklemez. Açıklamada bir anahtar düğmesi (`aria-pressed`) açar ve kapatır: açıkken örnek işaret dolu, kapalıyken içi boş halkadır. Varsayılan kapalıdır, seçim adreste durur (`scoped=1`). Hesapta kapsamlı limit yoksa düğme görünmez.
- **Tempo grafiğine tıklama:** imlece en yakın çizginin (bu hafta, önceki bir hafta ya da kapsamlı limit) penceresini açar. İpucunun son satırı neyin açılacağını söyler; imleç yalnızca o zaman el işaretine döner. Bant kenarları tıklanmaz.
- **Isı haritası klavyeyle:** ARIA ızgarası, tek sekme durağı. Oklar hücreler arasında, Home/End satır başı ve sonuna, Ctrl+Home/End ilk ve son hücreye gider. Kenarda ok tuşu sayfayı kaydırmaz, olduğu yerde kalır. Odaklanan hücre üzerine gelinen gibi çerçevelenir ve okuma satırını günceller. Enter, boşluk ya da tıklama, kullanımı olan hücrede o gün ve saatin oturumlarını açar; boş hücre bağlantı değildir.
- **Saat dilimi etiketi:** oturum listesinde filtre satırının altında kaldırılabilir bir etiket ("Çar 14:00–15:00", × ile; kısa gün adı). Filtre açıkken etki sütunu ve ona göre sıralama yoktur: pay saate bölünemez.
- **Gün ve dal etiketleri (Adım 18l):** aynı yerde. Gün etiketi çubuğun aralığını yazar ("1 Kas 2026", haftada "3–9 Kas 2026"); açıkken etki sütunu gizlidir, pay güne bölünmez. Dal etiketi dal adını ya da "Dal yok"u yazar; etki gösterilir. URL: `span=<baş>-<son>` (ms), `branch=<ad>`, "Dal yok" için `branch=-`. Dışa aktarmanın kapsam satırı gün aralığını söyler.
- **Çekmecede gezinme:** eylem satırı panelin altında sabittir: Önceki · Sonraki · Dışa aktar… · Kapat. `←` `→` da aynı işi yapar; bir düğme, alan ya da iç içe iletişim kutusu odaktayken yapmaz. Yeni pencere yerinde yüklenir, içerik gelirken düzen kaymaz (`aria-busy`). Kenardaki pencerede ilgili düğme devre dışıdır.
- **Tepe cümlesi:** çekmece başlığının altında tek satır, `≈` ile: en büyük payı alan oturum ya da proje ve en büyük üç oturumun toplamdaki payı. Atıf düşük güvenliyse soluk yazılır; tahmini pencerede yoktur.
- **Model karışımı:** kartın köşesinde "Pay · Maliyet" seçici. Maliyette yığın dolar cinsindendir, sol üstte en yüksek haftanın değeri yazar. Bir haftaya tıklama o haftayla en çok örtüşen haftalık pencereyi açar; okuma satırı açılacak pencerenin kendi tarihlerini söyler, çünkü pencere sıfırlamadan sıfırlamaya koşar.
- **Pencereler listesinde limit seçici:** "Liste" sekmesinde, aralıkta ikiden fazla seçenek varsa (Tümü, haftalık, kapsamlı limitler…).

### Grafik etkileşimi (Adım 18m, ADR-085)

Bütün grafikler aynı dili konuşur. Yeni bir grafik bu kurallara uyar; uymuyorsa istisna buraya yazılır.

- **Üzerine gelme:**
  - Zaman eksenli grafikler (limit grafiği, tempo, çekmecedeki eğri) yüzen ipucu açar.
  - Kategorik grafikler (gün içi dağılım, ısı haritası, model karışımı) grafiğin altında okuma satırı kullanır. Okuma satırı her durumda yer tutar. Hiçbir şeyin üzerine gelinmemişken en yoğun işareti yazar ("En yoğun: …").
  - Tablo hücresindeki küçük grafikler (haftalık döngülerin gün çubukları) yüzen ipucu açar; ipucu odakta da açılır.
  - `title` bir değeri tek başına taşımaz. Tam sayıları tekrar edebilir (büyüklük listesi), ama değer görünür bir yerde de yazar.
  - **İstisna:** kıvılcım çizgisi. Yön gösterir; sayılar satırdadır, `title` yalnızca neyi gösterdiğini söyler.
- **Tıklama:** bir oturum kümesini ya da pencereyi temsil eden her işaret onu açar.
  - Limit grafiğinin bandı ve tempo çizgisi: pencereyi.
  - Gün içi dağılım çubuğu: o saatin oturumlarını, her gün için (`slot=<saat>`, hafta günü yok).
  - Haftalık döngülerdeki gün çubuğu: sıfırlamaya hizalı o 24 saatlik dilimin oturumlarını (`span=`).
  - Oturum maliyet çubuğu bağlanmaz.
  - İmleç yalnızca tıklama bir yere götürecekse el işaretine döner. İpucunun ya da okuma satırının son parçası neyin açılacağını söyler.
- **Klavye:** etkileşimli her grafik tek sekme durağıdır; ekran okuyucu için gizli bir satır tuşları anlatır, okuma `aria-live` ile söylenir.
  - Kategorik grafiklerde ←/→ (ısı haritasında dört yön) işaretler arasında gezer, Home/End uçlara gider, Enter tıklamayla aynıdır, Esc okumayı varsayılana döndürür.
  - Zaman grafiklerinde ←/→ imleci sabit bir adımla oynatır: "Bu hafta" ve 7 günde 1 saat, 30 günde 6 saat. PageUp/PageDown 1 gün, Home/End uçlar. Adımlar 5 dakikalık dilime oturur.
  - Odak halkası çizim alanının çevresindedir (`--focus-ring`, 2 px).
- **Aralık seçme** (yalnızca Genel Bakış'ın limit grafiği ve çekmecedeki kullanım eğrisi):
  - Sürüklemek seçer, 4 px'ten kısa hareket tıklamadır. Ölçek değişmez; yakınlaştırma ve kaydırma yoktur.
  - Seçim bırakılınca 5 dakikalık dilimlere dışa doğru yuvarlanır: maliyet bu dilimlerde tutulur.
  - Klavyede Shift ile ok tuşları seçimi genişletir, Enter açıklar, Esc kaldırır.
  - Seçim kutusu nötr bir örtüdür: `--text-1`'in %6'sı, iki kenarda 1 px `--text-2` çizgi. Renk taşımaz, bantlarla karışmaz. Animasyon yoktur.
  - Seçim adreste durur (`sel=<baş>-<son>`, ms). Aralık değişince, çekmecede komşu pencereye geçince ve çekmece kapanınca düşer.
- **Açıklama paneli:** grafiğin altında, kartın içinde, üstünde ince bir ayırıcıyla.
  - Boşken tek satırlık ipucu. Seçim bırakılınca 168 px'lik iskelet, yanıt gelince içerik; yükleme düzeni kaydırmaz.
  - İlk satır: aralık (gün içindeyse saatle), çizilen her limitin iki uç okuması ve farkı ("%12 → %19 (+7 puan)"), API karşılığı maliyet. Fark yazılamıyorsa limit soluk yazılır ve nedeni söylenir. Reset'i geçen farkta "reset dahil" yazar.
  - "Bu hafta" görünümünde ikinci satır geçen haftanın aynı aralığındaki farktır.
  - En pahalı 5 oturum: ad, proje, maliyet, aralığın maliyetindeki pay. Oturum başına puan yazılmaz.
  - Altta "Bu aralıktaki N oturumun tümü →" bağlantısı (Genel Bakış'ın öteki "tümü" bağlantıları gibi) ve yalnızca bu bilgisayardaki Claude Code oturumlarının sayıldığını söyleyen not. Sağ üstte × seçimi kaldırır.
  - Ekran okuyucu yanıt gelince yalnızca ilk satırı duyar.

### Kapasite geçmişi (Örüntüler, Adım 18n-b, ADR-087)

- Örüntüler'in son kartı. Başlığın altında limit seçici (segment kontrolü; yalnızca hesapta bulunan limitler), sonra hüküm cümlesi: "Kapasite değişmedi: son dönem öncekilere göre ≈ +%1." Altında neyle karşılaştırıldığı küçük yazıyla.
- **Grafik:** 140 px yüksek, CSS ızgarası, dönem başına bir sütun. Solda yalnızca en yüksek ve en düşük değer (`≈$4,65`). Ölçülen dönem bir bant (`--series-2`, %30) ve ortasında bir noktadır. Hükmün konusu olan dönemin noktası büyüktür ve `--text-1` çerçevelidir. Açık dönemin noktası içi boştur. Ölçülemeyen dönem (az veri, tahmini ya da boş) nokta taşımaz; tabanında noktalı bir çizgi vardır.
- Referans kesikli yatay çizgidir. Havuzlanmış hükümde dört dönemin ortak kapasitesi 3 px `--series-2` düz bir çizgidir. Plan değişikliği o dönemin solunda `--signal-warn` kesikli dikey çizgidir. Lejant yalnızca çizilen işaretleri gösterir.
- Kalibrasyon yoksa (bütün ağırlıklar 1) grafik soluk çizilir.
- Eksende dönem başlangıç tarihleri; 8'den fazla dönemde birer atlayarak.
- **Okuma satırı ve klavye** ADR-085 kurallarıyla: tek sekme durağı, `←` `→` Home End, Esc varsayılana döner. Varsayılan dönem hükmün konusudur. Satır tarihi, kapasite bandını, puanı ve gün sayısını yazar; ölçülemeyen dönemde nedenini.
- **Notlar** kartın altında küçük yazıyla: son ölçümün anlamı, `α` kaynağı, kalkmış limit, 5 saatlik limitin haftanın bütün pencerelerinin ortalaması olduğu ve gerçek bir hesapta sınanmadığı, yüzey kırılımının bilinmediği, yalnızca bu bilgisayardaki Claude Code'un sayıldığı.

### Hafta ayrıştırması (pencere çekmecesi, Adım 18n-b, ADR-087)

- Yalnızca haftalık, kapsamsız pencerenin çekmecesinde, kullanım eğrisinden sonra. Başlık "Önceki haftaya göre neden farklı?"; sağda limit seçici ve karşılaştırma seçici ("Önceki hafta · 4 hafta ortalaması"). Açık haftada karşılaştırma "aynı an"dır ve seçici yoktur.
- Değişim cümlesi: "Önceki hafta %57, bu hafta %71: +14 puan".
- **Satırlar:** kapasite, model karışımı, token türü karışımı (altında girintili token türleri), mesaj başına token; kesikli bir çizginin altında mesaj sayısı (hacim). Satır üç sütundur: ad, ortası sıfır olan çubuk izi, değer (`≈+8,1 puan`). Artış sağa, azalış sola. Çubuklar `--series-2`, alt satırlarınki %60 opaktır. Bütün çubuklar tek ölçeği paylaşır.
- Ölçülmemiş kapasite halkası çubuk çizmez, değer sütununda "ölçüm yok" yazar.
- **Okuma satırı** ADR-085 kurallarıyla, `↑` `↓` da çalışır. Çekmecenin `←` `→` gezinmesi odak buradayken çalışmaz. Varsayılan, hacim dışındaki en büyük parçadır ("En büyük: …").
- Altta karşı-olgusal cümle (varsayımını açıkça söyler) ve notlar: her parça tahmindir, parçalar farkın tamamını verir, iş birimi mesajdır ve konuşma içeriği okunmaz.

### Dışa aktarma

- "Dışa aktar…" düğmesi küçük bir iletişim kutusu açar: biçim (CSV · JSON), oturumlarda "Proje yollarını gizle", sayfanın aralığını ve filtrelerini kullandığını ve yalnızca kullanım ile meta veri içerdiğini söyleyen not. Kaydedince dosya yolu yazılır; vazgeçilirse bir şey yazılmaz.
- Adım 18i (ADR-079): başlık neyin çıkacağını adlandırır (oturumlar, haftalar, tek pencere…). Altında kapsam satırı (saat dilimi, limit ya da pencerenin tarihleri) ve satır sayısı; sayı kendi satırında, bölünmeyen boşlukla yazılır. Pencereler sayfasında dosya açık sekmeyi izler.

### Oturum şeridi (zaman grafiği, Adım 15b)

- Grafiğin altında, aynı zaman ekseninde, oturum başına 16 px'lik bir satır (Adım 18j; önceden 10 px ve adsızdı). Her çubuğun yanında, hangi yanında daha çok yer varsa orada, oturumun adı ve payı `--type-caption` ile yazar. Haftalık limitte payı en büyük 5 oturum (5 saatlik pencere yalnızca haftalık yoksa) 4 px'lik `--text-2` çubuklarla çizilir; payı bilinmeyen oturum daha soluktur.
- Konum ve genişlik uPlot'un çizim alanından (`bbox`) okunur; çok kısa oturum en az 6 px'tir.
- Her çubuk oturumun sayfasına bir bağlantıdır (Adım 18e): imleç ya da klavye odağı ortak ipucunu açar (oturum adı, zaman aralığı, `≈` pay). Renk taşımaz; kimliği ad verir.

### Büyüklük listesi (Genel Bakış)

- Etiket, en büyük satıra göre boyutlanan 6 px'lik çubuk, sağda değer. Tüm satırlar tek renk (`--signal-ok`): iş büyüklük, kimlik değil.
- Çubuğun veri ucu 3 px yuvarlak, taban düz; iz (track) yoktur. Değer `--text-2`, tabular rakam. Pay varsa dördüncü sütunda, daha soluk yazar (Adım 18m); ipucu yalnızca tam sayıları verir.
- Token türleri bu listeyle gösterilir, yığılmış çubukla değil: cache okuma diğer türleri bastırır (ADR-067). Model karışımı ilk 5 model + "Diğer modeller".

### Kıvılcım çizgisi (sparkline)

- 64×20 px, 1,5 px `--text-3` çizgi; son nokta 2 px yarıçaplı `--accent` daire. Eksen, ızgara ve etiket yoktur; satırın ipucu ne gösterdiğini söyler ("Bu haftanın günlerine göre maliyet").
- Düz seri tabana yatar. Yüksek kontrastta çizgi `CanvasText` olur.

### Segment kontrolü (ayarlar)

`Segmented` bileşeni iki ila dört kısa seçenek içindir; açılır liste bunlar için kullanılmaz. `radiogroup` olarak çalışır: oklar seçimi değiştirir, `Tab` gruptan çıkar. Seçili düğme `--surface-2` zeminli ve kalındır, altında 2 px `--accent` çizgi vardır. Kullanıldığı yerler: statusline teması, renk modu, örnek durum, terminal genişliği, öğe biçimi, sıfırlanma biçimi, çubuk genişliği ve çubuk stili. Bir seçenek isteğe bağlı bir glif örneği taşıyabilir; örnek `--font-term` ile, metinden önce ve `aria-hidden` olarak çizilir (Adım 12m: çubuk stilleri `██░░░`, `▬▬▭▭▭`, `⣿⣿⣀⣀⣀`).

### Statusline düzenleyicisi (ayarlar, Adım 12j)

- **Terminal önizlemesi:** Uygulama temasından bağımsız olarak koyudur. `--term-*` paleti Windows Terminal'in varsayılan 16 ANSI rengini kullanır, font `--font-term`'dir (Cascadia, varsa Nerd Font ya da PL yapısı). Satır sarmaz; seçilen genişlik kesikli bir sağ kenarla gösterilir. Yazı, seçilen sütun sayısı kutuya sığana kadar 13 px'ten 10 px'e küçülür (Adım 18j; yüzün harf genişliği gizli bir örnekten ölçülür). Yalnızca terminalden geniş satır ya da 10 px'te bile sığmayan kutu yatay kayar: 900 px'lik pencerede 120 sütun hâlâ kayar. Seçili öğenin span'lerinin altı çizilir; üzerine gelinen öğe 1 px çerçeveyle vurgulanır. Powerline bloklarında da görünsün diye arka plan değil çerçeve kullanılır.
- **Liste:** Seçili satır `--surface-2` zeminli ve kenarlıklıdır. Üzerine gelinen satır, metin renginin %7'siyle tonlanır, çünkü açık temada yüzeyler beyaz üstüne beyazdır. Sürüklemede bırakılacak yer 2 px `--accent` çizgiyle gösterilir; hareket yoktur (ADR-019). Gizli ve hesapta olmayan öğeler `--text-3` ile yazılır.
- **Renk örnekleri:** Terminal zemininde 22 px kareler. Seçili örneğin çevresinde `--term-fg` halka vardır.
- **Satır kartları (Adım 12l, ADR-052):** Her çıktı satırı `--surface-1` zeminli, `--radius-card` köşeli ve kenarlıklı bir karttır. Başlıkta "Satır N" (`--type-caption`, kalın) ve satırı silme düğmesi, altta kenarlıksız "+ Öğe ekle" bulunur. Kartların altında kesikli kenarlıklı "+ Satır ekle" yer alır. Boş kart, kesikli kenarlıklı bir yer tutucu gösterir ve sürüklenen öğeyi kabul eder.
- **Düzen satırları:** Ayraç, boşluk, esnek boşluk ve gizli satır sonu satırları 30 px'tir (değer satırları 36 px). Adları `--type-caption` ve `--text-2` ile yazılır. Esnek boşluk `⟷` işaretini ve satırdaki etkisini ("Sonrası sağa yaslanır"), boşluk genişliğini, ayraç glifini gösterir.
- **Önizlemede pay ve boşluklar:** Satırın boş bıraktığı sağ sütunlar (Claude Code'un 4 sütunu ve sağ pay) kenara kadar soluk çapraz taramayla gösterilir. Metni olmayan span'ler (boşluk, esnek boşluk) seçiliyken ve üzerine gelinince hafif beyaz bir tonla görünür olur.
- **Çubuk ve sıfırlanma ayarları (Adım 12m, ADR-053):** Çubuk genişliği (4/8/12) ve stili yalnızca biçim `bar` iken görünür. Sıfırlanma biçimi (Geri sayım / Saat), sıfırlanma gösteriliyorsa limit pencerelerinde görünür. Stil örnekleri UI'da çizilmez; backend'in `bar_sample` çıktısıdır.
- **Simgeler ve yeni çubuk stilleri (Adım 12p, ADR-056):** Simge seti seçici araç çubuğunda renk seçicinin ardından gelir. Nerd seti seçiliyken ya da tema Powerline iken ve bir Nerd Font kuruluyken açıklama satırı fontla ilgili notu ya da "Nerd Font simgelerini kullan" bağlantısını gösterir. Çubuk stili seçicisinin altındaki not, Powerline'da kapsül dışı stillerin çizilmediğini ya da kapsülün font ihtiyacını söyler. Dolgu örneği seçicide `--term-*` arka plan renkleriyle çizilir; renkler backend'in span'lerinden gelir. Düz temada öğe listesi de dolgu çubuğunun hücrelerini renkli çizer; diğer satırlar tek renktir. Araç çubuğu tek satırda kalsın diye "Şablonlar…" başlık satırında "Varsayılana dön…"ün yanındadır; Dışa aktar ve İçe aktar araç çubuğunun sonunda `IconButton`'dır (16 px yukarı ve aşağı ok, ipucu ve erişilebilir ad tam cümle). Bar stili seçicisi dar sütunda iki satıra kırılır (`flex-wrap`).
- **Terminal fontu (Adım 12o, ADR-055):** Giriş, önizlemenin altındaki açıklama satırında bir bağlantıdır (araç çubuğu tek satırda kalsın diye). Diyalog dört bölümdür: Nerd Font (durum, onay kutusu, ilerleme), Terminal, Terminal ayarları (satır başına Fontu seç / Geri al), Hepsini geri al. İndirme onayı ayrı bir `--surface-1` kutuda aile, sürüm, boyut, lisans ve tam URL'yi gösterir; ilerleme çubuğu `accent-color: var(--accent)`'tir. Diff ve geri dönüş özeti aynı diyalogun ikinci görünümüdür. Kurulu Nerd Font `--font-term`'in başına geçer; pencere onu çizemiyorsa (yeni kurulduysa) açıklama yeniden başlatmayı söyler.

### Kaydırma çubuğu (ADR-080)

Bütün kaydırma alanları aynı çubuğu kullanır; stil `base.css` içinde tek yerdedir.

- **Biçim:** şeffaf ray üzerinde hap biçimli tutamak. Ok düğmesi yoktur.
- **Ölçü:** çubuğun payı 12 px (`--scrollbar-size`). Tutamak 4 px görünür; imleç üzerindeyken ve sürüklenirken 6 px. Tıklanabilir alan her durumda 12 px'tir. Tutamak en az 32 px uzundur.
- **Renk:** dururken `--text-3`, imleç üzerindeyken `--text-2`, sürüklenirken `--text-1`. Dururken kartta ve çıplak zeminde en az 3:1 (`tokens.test.ts`).
- **Terminal önizlemesi** iki temada da koyu olduğu için terminal tonlarını kullanır (`--term-gray`, `--term-fg`).
- **Geçiş yoktur** (ADR-019): genişlik ve renk anında değişir.
- **Erişilebilirlik:** `prefers-contrast: more` altında tutamak `--text-1`; `forced-colors` altında sistem renkleri.
- **Kural:** bir kaydırma alanına `scrollbar-width` ya da `scrollbar-color` yazılmaz; ikisi de ortak çubuğu o öğede kapatır. Renk `--scrollbar-*` token'larıyla değiştirilir.

### Tray ikonu

- **Boyutlar:** İkon, görev çubuğunun DPI'ına göre `SM_CXSMICON` boyutunda çizilir (16 @%100, 20 @%125, 24 @%150, 32 @%200). Golden testler bu dört boyutu kapsar.
- **Geometri** (`s = px / 16`; kalınlıklar tam piksele yuvarlanır, halkalar 12 yönünden saat yönünde dolar):

  | px | Dış halka | Boşluk | İç halka | Çentik | Nokta (çap) | Halo | Duraklat çubuğu |
  |---|---|---|---|---|---|---|---|
  | 16 | 2 | 1 | 3 | 1,5 | 5 | 1 | 1 × 5 |
  | 20 | 3 | 1 | 4 | 1,9 | 6 | 1 | 1 × 6 |
  | 24 | 3 | 2 | 5 | 2,3 | 8 | 2 | 2 × 8 |
  | 32 | 4 | 2 | 6 | 3 | 10 | 2 | 2 × 10 |

- **Renk:** Her halka kendi önemine göre renklenir (ok / warn / crit, eşikler 75/90). Track tray'de **opaktır**: koyu `rgb(68 72 77)`, açık `rgb(201 206 212)`. Paneldeki yarı saydam track 16 px'te görev çubuğunda kayboluyordu (ADR-030).
- **Tema uyumu:** Görev çubuğu teması `SystemUsesLightTheme` değerinden okunur. Yüksek kontrastta ikon tek renktir: mürekkep `COLOR_WINDOWTEXT`, track 1 px ve tam piksele hizalı. Tema, ölçek veya kontrast değişince ikon yeniden çizilir.
- **Durum işaretleri:**
  - Kritik: kritik olan her halkanın ucunda küçük bir boşluk (çentik). Halka doluysa çentik 12 yönündedir.
  - Veri bayat (> 30 dk): halkalar %50 opaklıkta çizilir; işaretler tam opak kalır.
  - Hata: sağ üst köşede kritik renkte bir nokta.
  - Bildirimler susturulmuş: sağ altta iki dikey çubuk (duraklat işareti).
  - Hata noktası ve duraklat işareti saydam bir halo ile halkalardan ayrılır.
  - Veri yok: yalnızca track'ler ve ortada küçük bir nokta.
  - 5 saatlik pencere yok (ADR-041): tek halka; kalınlık dış halka + boşluk + iç halka (16 px'te 6 px), aynı merkez deliği. Tooltip'te 5 saatlik satır yer almaz.
- **Tooltip:** Çok satırlı, en fazla 127 UTF-16 birimi. Sığmazsa önce başlık düşer, sonra kısa biçim kullanılır.
  ```
  TokenRadar
  5s: %72 · 1 sa 48 dk sonra yenilenir
  Haftalık: %34 · Çar 10:59'da yenilenir
  ```
  Kapsamlı haftalık limitler (`Fable · haftalık: %80`) yalnızca %75 ve üstündeyse ayrı bir satır olarak eklenir. Tahminler `≈` taşır.

### Widget (kompakt şerit, v0.3)

Native çizilir (`tiny-skia` + layered window, ADR-058). Üst çubuk haftalık, alt çubuk 5 saatlik pencere; 5 saatlik pencere yoksa tek çubuk çizilir (ADR-041). Yüzde ve dakika çözünürlüğünde geri sayım gösterilir; `≈`, bayatlık ve önem renkleri paneldekiyle aynıdır.

- **Yüzen mod:** 220×44 px (iki satır) veya 220×28 px (tek satır), köşe yarıçapı 8 px. Zemin yarı saydam tema rengidir; layered pencerede Acrylic kullanılamaz.
  - Satırlar: `7g ███░░ %34 · Çar` ve `5s ████░ %72 · 1:48`. Sıfırlama 24 saatten uzaksa gün kısaltması, değilse yukarı yuvarlanmış `s:dd` gösterilir.
  - Metin DirectWrite ve sistem fontuyla çizilir (`Segoe UI Variable Text`, yoksa `Segoe UI`), tabular rakamlar. Değer `text-1` ve medium, etiket ve sıfırlama `text-2`.
  - Renkler uygulama temasından gelir: tema "Sistem" ise Windows'un uygulama teması (`AppsUseLightTheme`), panelle aynı. Yüksek kontrastta sistem renkleri kullanılır.
  - Opaklık (%40–100) yalnızca zemini etkiler; metin ve çubuklar her zaman opaktır.
  - Bayat değer: çubuk %50 opak, değer `text-3`. Tahmin: kesikli çubuk ve `≈`. Okunamayan limit: sağ üstte hata noktası.
- **Görev çubuğu modu (Adım 18b):** Varsayılan olarak bildirim alanının 8 px solunda durur; "Sol uçta" hizalaması ve ofset (mantıksal px) ayarlanabilir. Sürükleme yalnızca görev çubuğu boyunca yataydır ve ofseti kaydeder.
  - Yükseklik görev çubuğunun yüksekliğidir; içerik dikeyde ortalanır. Ölçek görev çubuğunun DPI'ından gelir.
  - Zemin şeffaftır (alfa 1: görünmez ama fareyi alır). Hover vurgusu görev çubuğu düğmelerinin ince dolgusudur: açıkta siyah α 10, koyuda beyaz α 15, köşe yarıçapı 4, üstten ve alttan 4 px içeride. Yüksek kontrastta opak plaka kalır.
  - Renkler uygulama temasından değil görev çubuğu temasından (`SystemUsesLightTheme`) gelir.
  - Görev çubuğu ≥ 40 mantıksal px ise iki satır, değilse tek satır kullanılır: `7g %34 ███░░ · 5s %72 ████░` (çubuk 40 px, ayırıcının iki yanında 8 px). 5 saatlik pencere yoksa yalnızca haftalık gösterilir.
  - Zemin olmadığı için zaman işaretinin halesi kutu çizmez, çubuğu keser.
  - Yandaki, üstteki, kendiliğinden gizlenen veya sığmayan görev çubuğunda yüzen moda düşülür ve bu bir kez bildirilir.

## 5. Yerleşim ve şekil

- **Grid:** 4 px tabanlı; boşluk değerleri 4/8/12/16/24.
- **Köşe yarıçapı (hiyerarşiye göre):** pencerelerde ve kartlarda 8 px (Windows 11 standardı), düğme/tooltip/iskelet gibi kontrollerde 4 px, rozet ve toggle'da 999 px.
- **Panel:** 360 px genişlik, yükseklik içeriğe göre ve en fazla 600 px. Tray'e hizalanır (görev çubuğu konumu ve çoklu monitör DPI'ı hesaba katılır).
- **Ana pencere (v0.2):** Sol tarafta dar bir navigasyon (ikon + etiket) ve içerik alanı bulunur. Minimum boyut 900×600'dür.
- **Genel Bakış (Adım 15b, ADR-067):** yukarıdan aşağı okunur ve pencere genişliğini doldurur (sınır yok). Kartlar arası `--space-4`; ızgara sütunları dar pencerede taşmaz (`minmax(min(300px, 100%), 1fr)`). 640 px'ten dar içerikte "Bu hafta" tek sütuna iner; alt sıra 320 px'in altında alt alta dizilir.
  - Adım 18j: "Şimdi" kartında halka, yanında bir ya da iki limit satırı varsa 120 px'tir (panelin boyu), üç ve üstünde 168 px; kart içeriği kadar yüksektir. "Bu hafta" kartında maliyet sütunu metni kadardır; token ve model karışımı, her birine 260 px kaldıkça yan yana durur, maliyetin altı boş kalmaz. Aşağıdaki çizim bu iki değişiklikten önceki yerleşimi gösterir.
  - Açıklamadaki göster/gizle düğmesi (kapsamlı limit) öteki girdilerle aynı mürekkeptedir (`--text-2`); açık ya da kapalı olduğunu örnek çizginin dolu ya da içi boş olması söyler (Adım 18j).

```
┌ Şimdi ───────────────────────────────────── [Canlı · 2 dk önce] ┐
│  ◯ halka    Haftalık  ███████░░░░░  %58   Çar 10:59'da yenilenir │
│  (168 px)   Bu hızla limite ulaşmaz.                             │
│             Kalibrasyon: orta güven                              │
└──────────────────────────────────────────────────────────────────┘
┌ Son 7 gün ───────────────────────────────────────────────────────┐
│  zaman grafiği (220 px): pencere bantları, 75/90 eşikleri        │
│  ▬▬   ▬      ▬▬▬▬     ▬      oturum şeridi (en çok 5)            │
└──────────────────────────────────────────────────────────────────┘
┌ Bu hafta ──────────────────────────── Hafta başlangıcı Çar 11:00 ┐
│  API karşılığı maliyet   │ Token       Girdi      ██         1,2 Mn│
│  $412,30                 │             Çıktı      █       640 bin │
│  ▲ %12 geçen haftanın    │             Cache okuma ██████████ 48 Mn│
│  aynı anına göre         │ Model karışımı  opus ███████   $380   │
│  Geçen haftanın tamamı   │                 sonnet █        $32   │
└──────────────────────────────────────────────────────────────────┘
┌ En çok tüketenler ───────────────────────────────────────────────┐
│  Oturumlar                        │ Projeler                     │
│  ad · proje    ≈ %8,4  $96  ⌒╱    │ proje   ≈ %21  $240  ⌒╱      │
│  (5 satır)                        │ (5 satır)                    │
│  Paylar şimdilik maliyete oranla dağıtılıyor… (kalibrasyon notu) │
└──────────────────────────────────────────────────────────────────┘
┌ Diğer kullanım ─────────────┐ ┌ Plan değeri ─────────────────────┐
│ Tahminimiz  ≈ %6            │ │ Bu ay $620 · Ücret $200 · ×3,1   │
│ Anthropic'in kırılımı       │ │ Ayın %64'ü geçti · Geçen ay ×4,0 │
│  claude.ai %4 · Cowork %1   │ │ Bilgi amaçlı, fatura değil.      │
└─────────────────────────────┘ └──────────────────────────────────┘
```

## 6. Hareket

| Token | Değer | Kullanım |
|---|---|---|
| `--dur-fast` | 120 ms | Hover, basma |
| `--dur-base` | 200 ms | Panel açılma ve kapanma |
| `--dur-slow` | 400 ms | Değer geçişleri |
| `--dur-sweep` | 600 ms | Tek seferlik radar taraması |
| `--ease-out` | `cubic-bezier(0, 0, 0, 1)` | Windows'un yavaşlayan eğrisi; tüm geçişler |

- `prefers-reduced-motion` tercihine tam uyulur: tüm süre token'ları 0 ms olur, tarama ve busy nabzı hiç oynamaz. Windows'ta "Animasyon efektleri" kapalıysa WebView2 bunu `reduce` olarak bildirir.
- Tarama ilk görüntülemede oynamaz; yalnızca değer değiştiğinde. Busy noktası durum busy'ye geçtiğinde iki kez atar. Adım 09'da ölçüldü: değişimden 2 sn sonra `document.getAnimations()` boştur.
- Panel açılışında 8 px yukarı kayma ve opaklık geçişi uygulanır. Kapanışta efekt yoktur, panel anında kapanır.

## 7. Erişilebilirlik

- Panel ve pencerelerin tamamı klavyeyle kullanılabilir. `Esc` paneli kapatır, `Tab` sırası mantıklıdır ve odak halkaları görünür.
- **Ekran okuyucu:** Halka bileşenleri tam cümlelik bir `aria-label` taşır. Örnek: "5 saatlik pencere yüzde 72 dolu, 1 saat 48 dakika sonra yenilenecek".
- Windows yüksek kontrast modu (`forced-colors`) desteklenir.
- Metin ölçeklemesi %200'e kadar desteklenir. Panel bu durumda kaydırılabilir hale gelir.

### Dürüst sayılar, tazelik ve hatalar (Adım 18f, ADR-076)

- **Basamak kuralı:** ölçülen yüzde tam sayıdır. Tahmini yüzde 10'dan itibaren tam sayı, altında tek ondalıklıdır (`≈%42`, `≈%3,1`). Sınır 9,95'tir, tek ondalıkla "10,0" yazılacak değer tam 10 olur. Dışa aktarılan dosyalar tam değeri taşır. Tepsi ipucu ve widget aynı kuralı izler; ölçülen değeri orada da tam sayı yazar (ADR-076 eki).
- **Güven:** `basis.dim` olan atıf değerleri (paylar, "Diğer", tahmini tepe, düşük güvenli günler, ısı haritası) `opacity: 0.6` ile çizilir ve ipucu "Düşük güven" der. Eşik arayüzde tanımlanmaz, karar arka uçtan gelir. Maliyet kesin olduğu için soluklaşmaz.
- **Ölçülen pencerenin tepesi** bir okumadır: atfının güveni ne olursa olsun düz yazılır. Tahmini pencerenin tepesi kendi `basis`'iyle çizilir ve her zaman `≈` alır.
- **Yeniden hesaplanıyor işareti:** `basis.stale` olan değerin hemen ardından `--text-2` renkte küçük bir `↻`. İpucu nedenini söyler, ekran okuyucu "(yeniden hesaplanıyor)" okur.
- **Tazelik satırı:** sayfa başlığının sağında, `--type-caption`, `--text-2`: "Yenilendi 14:32" (bugün değilse gün adıyla) ve yenile simge düğmesi. Saat arka ucun `generated_at` damgasıdır, istemci saati değil. Yenileme başarısız olursa satır `--signal-warn` renginde "Yenilenemedi; eski veri gösteriliyor · Yeniden dene" der ve eski veri ekranda kalır. Pencere çekmecesinin başlığında kendi satırı vardır. Ayarlarda satır yoktur.
- **Hatalar bölüm düzeyindedir:** yüklenemeyen kart yalnızca kendi yerinde "Bu bölüm yüklenemedi. · Yeniden dene" gösterir. Listenin sonraki sayfası yüklenemezse listenin sonunda satır içi hata ve yeniden deneme çıkar, liste otomatik yüklemeyi bırakır.
- **Maliyet öneki:** "API" başlıkta bir kez yazılır (sütun başlığı "API karşılığı", ipucu "fatura değildir"); hücre ve kartlarda değer çıplaktır: `$12,40`. Panel ve statusline'daki `API $` kuralı değişmez.
- **Model adları** her yerde `modelLabel` ile yazılır ("Opus 5.5"); aile adı tek başına büyük harfle başlar ("Opus").

## 8. Metin tonu ve terim sözlüğü

**Ton:** Kısa, kesin ve sakin. Panik yaratılmaz. Uyarılar eyleme dönüştürülebilir bilgi içerir.

- ✅ "Bu hızla 38 dk içinde dolacak, reset 1 sa 52 dk sonra."
- ❌ "DİKKAT! Limit dolmak üzere!!"

| EN | TR | Not |
|---|---|---|
| 5-hour window | 5 saatlik pencere | Kısa form: "5s" |
| Weekly limit | Haftalık limit | Kısa form: "7g" |
| Resets in 1h 48m | 1 sa 48 dk sonra yenilenir | |
| Resets Wed 10:59 | Çar 10:59'da yenilenir | `TR_SUFFIX` kullanılır |
| Burn rate | Tüketim hızı | Statusline'da `API $12.01/h` / `API $12.01/sa`; ilk 5 dakikada gösterilmez |
| Projected | Öngörülen | |
| Estimated | Tahmini | Her zaman "≈" ile birlikte |
| Session | Oturum | |
| Subagent | Alt ajan | |
| Project | Proje | |
| Other (claude.ai, Desktop) | Diğer (claude.ai, Desktop) | |
| Impact | Etki | "Bu oturumun etkisi: ≈ %23" |
| Calibration | Kalibrasyon | |
| Live / API / Estimated | Canlı / API / Tahmini | Kaynak rozetleri |
| API-equivalent cost | API karşılığı maliyet | İkincil metrik. Ana pencerede sütun başlığı kısa form "API karşılığı" (EN "API cost"); değer çıplak `$12,40` (ADR-076) |
| Refreshed 14:32 | Yenilendi 14:32 | Sayfanın veriyi en son okuduğu an; verinin yaşı değil (ADR-076) |
| Couldn't refresh | Yenilenemedi | "; eski veri gösteriliyor" ile, yanında "Yeniden dene" |
| Retry | Yeniden dene | Bölüm ve liste sonu hataları |
| being recomputed | yeniden hesaplanıyor | `basis.stale` işareti `↻`; ipucu ve ekran okuyucu metni |
| Low confidence | Düşük güven | Soluk değerin ipucu |
| Opus 5.5 | Opus 5.5 | Model adı her yerde `modelLabel` ile; kimlik (`claude-opus-5-5`) gösterilmez |
| Overview | Genel Bakış | Ana pencerenin ilk sayfası |
| This week / Top consumers | Bu hafta / En çok tüketenler | Genel Bakış bölümleri |
| against the same point last week | geçen haftanın aynı anına göre | `▲ %12` / `▼ %12`; yarım yüzdenin altı "Değişmedi" (ADR-067) |
| Model mix | Model karışımı | Fazlası "Diğer modeller" |
| Input / Output / Cache read / Cache write | Girdi / Çıktı / Cache okuma / Cache yazma | Token türleri; büyük sayılar `12,4 bin`, `3,1 Mn`, `1,2 Mr` |
| Sessions (chart lane) | Oturumlar | Grafiğin altındaki oturum şeridi |
| Transcript deleted | Transcript silindi | Claude Code dosyayı sildi; toplamlar durur |
| Effort / Fast mode | Efor / Hızlı mod | `/effort` düzeyleri: düşük, orta, yüksek, çok yüksek |
| Open folder | Klasörü aç | Yalnızca veritabanının bu oturum için bildiği klasörler |
| Group by folder | Klasöre göre grupla | Proje listesinin ağaç görünümü |
| Temporary folders | Geçici dizinler | Ayarlardaki desen listesi; "Geçici dizinleri gizle" |
| Limit use | Limit kullanımı | Genel Bakış grafiğinin adı (Adım 18g-b) |
| This week | Bu hafta | Grafik ve aralık seçicide |
| Change | Fark | Haftalık döngülerde önceki haftaya göre |
| Weekly summary | Haftalık özet | |
| Computed later | Sonradan hesaplandı | Kapanışta saklanmamış, arşivden hesaplanmış özet |
| Weekly threshold days | Haftalık eşik günleri | |
| Weekly impact | Haftalık etki | Projenin haftalık pencerelerden aldığı pay; her zaman `≈` |
| Weekly avg. | Haftalık ort. | Pencere başına ortalama pay, `≈%4,5/hafta` (EN `/wk`) |
| Weekly cycles | Haftalık döngüler | Pencereler sayfasının varsayılan görünümü |
| Hit the limit | Limite takıldı | Simge ve metinle; tahmini pencerede "Bilinmiyor" |
| Peak | Tepe | Pencerenin ölçülen en yüksek değeri |
| Session contributions | Oturum katkıları | Pencere çekmecesindeki yığılı alan |
| Week day and hour | Haftanın günü ve saat | Isı haritası |
| Time of day | Gün içi dağılım | Hafta içi / hafta sonu ortalamaları |
| Limit risk | Limite takılma riski | Yalnızca 5 saatlik pencereler |
| Export… | Dışa aktar… | CSV / JSON |
| Most expensive sessions | En pahalı oturumlar | Proje ayrıntısı |
| Hit the limit | Limite takıldı mı | Tahmini pencerede "Bilinmiyor" |
| Plan value / Plan fee | Plan değeri / Plan ücreti | "×3,1" ücretin katı; "Ayın %64'ü geçti"; her zaman "bilgi amaçlı, fatura değil" notuyla |
| Context window | Bağlam penceresi | Statusline'da kısa form her dilde "ctx" |
| Time mark (statusline) | Zaman işareti | Bar üstünde `│`, metinde `⏱ 43%` / `⏱ %43`; geçen zaman bir ölçümdür, `≈` almaz |
| Time line (mod `/radar`, panel) | Zaman çizgisi | |
| Time strip (mod pane, panel) | Zaman şeridi | Haftalık pencere: takvim günleri (`┊` gece yarısı) ve reset'ten itibaren her 24 saat (`│`), "▲ şimdi" işareti ve reset saatiyle |
| Details (mod band) | Ayrıntı | Paneli açan düğme |
| Summary / Details (panel views) | Özet / Ayrıntı | Tray panelinin iki görünümü (ADR-048) |
| Time gone | Geçen zaman | "Geçen zaman %54 · zaman çizgisinin 10 puan önünde"; tam sayı |
| Limit reset (mod band) | Limit sıfırlandı | "✓ Haftalık limit sıfırlandı", bir kez |
| (statusline cost) | `API $4,12` | `API` işareti, değerin fatura olmadığını söyler; çıkarılmaz |
| Item (statusline) | Öğe | Satırın bir parçası: limit, oturum, proje ya da düzen öğesi (ADR-049) |
| Format / Label / Color | Biçim / Etiket / Renk | Öğe ayarları; limitlerde renk yalnızca normal durumun rengidir |
| Line break / Separator / Custom text / Space / Flexible space | Satır sonu / Ayraç / Özel metin / Boşluk / Esnek boşluk | Düzen öğeleri |
| Line (editor card) | Satır | Düzenleyicide her çıktı satırı bir karttır: "Satır 2" |
| Right margin | Sağ pay | Claude Code'un 4 sütununa ek olarak sağda boş bırakılan sütunlar |
| Theme: Plain / Powerline / Rounded | Tema: Düz / Powerline / Yuvarlak | |
| Preset | Şablon | Varsayılan, Sade, Ayrıntılı, İki satır, Powerline |
| Export / Import | Dışa aktar / İçe aktar | `[statusline]` TOML metni; içe aktarma kaydetmeden önizler. Statusline araç çubuğunda simge düğmesi; ipucu: "Dışa aktar: satırı [statusline] tablosu olarak kopyala" |
| Daily budget | Günlük bütçe | Haftalık payın kalan günlere bölümü: `20%/day` / `%20/gün`; pencerenin kaynağını devralır, tahminse `≈` |
| Cache ratio | Cache oranı | Son istekte cache'ten okunan girdi: `cache 82%` / `cache %82`; "cache" çevrilmez |
| Session name / Output style | Oturum adı / Output style | "Output style" Claude Code'un terimi, çevrilmez |
| Left / Tokens left | Kalan / Kalan token | Biçim adları; satırda `58% left` / `%58 kaldı`, `124k left` / `124k kaldı` |
| Reset as: Countdown / Clock time | Sıfırlanma: Geri sayım / Saat | Saat biçimi yerel saattir: `Tue 04:20` / `Sal 04:20` |
| Bar width / Bar style: Blocks / Thin / Dots / Capsule / Solid | Çubuk genişliği / Çubuk stili: Blok / İnce / Nokta / Kapsül / Dolgu | Kapsül Nerd Fonts ≥ 3.4 ister ve Powerline bloğunda çizilen tek stildir; Dolgu arka plan hücreleriyle çizilir, font istemez (ADR-056) |
| Icons: Text / Unicode / Nerd Font | Simgeler: Metin / Unicode / Nerd Font | Etiketin yerine geçen simge seti; kullanıcının etiketi her zaman önde. `≈`, `API` ve "bu oturum" hiçbir sette değişmez (ADR-056) |
| Compactions / Total / Auto and manual | Compact sayısı / Toplam / Oto ve elle | Satırda `⟲ 2 auto 1 manual · 300k` / `⟲ 2 oto 1 elle · 300k`; "compact" çevrilmez. Bilinmeyen tetikleyici `other` / `diğer` |
| Auto off | Oto kapalı | Auto-compact kapalıysa pencere yerine: `⟲ 3 · auto off` / `⟲ 3 · oto kapalı` |
| Effort / low, medium, high, xhigh, max | Efor / düşük, orta, yüksek, çok yüksek, maks | Oturumun `/effort` düzeyi (Adım 12q). "Hızlı ve düşünme ile" biçimi: `max fast no thinking` / `maks hızlı düşünme yok` |
| Cache timer / cold | Cache süresi / soğuk | Prompt cache'in soğuyacağı yerel saat: `cache →14:32 1h`; soğuduysa `cache cold` / `cache soğuk` |
| Cache misses / miss | Cache kaçırmaları / kaçırma | `2 misses · tools changed` / `2 kaçırma · araçlar değişti`. Nedenler: tools changed / araçlar değişti, system prompt changed / sistem istemi değişti, 5m cache expired / 5 dk süre doldu, likely server side / muhtemelen sunucu |
| Recache cost / if cold | Yeniden cache maliyeti / soğursa | `if cold 45k` / `soğursa 45k`; tahmin değil, Claude Code'un sayısı (`≈` yok) |
| Spend limit | Harcama limiti | Satır etiketi `$` her dilde aynı; "Dolar" biçimi `$21/$50` |
| Pull request / approved, changes requested, pending, draft | Pull request / onaylandı, değişiklik istendi, bekliyor, taslak | Satırda `#123 ✓`, `#45 ⨯`, `#45 ∙`; GitLab'da `!45`. "Pull request" ve "worktree" çevrilmez, etiket `wt` |
| Repository | Depo | `owner/name`; "Sunucuyla" biçimi `github.com/owner/name` |
| Live refresh | Canlı yenileme | Statusline sayfasındaki seçici: Kapalı / 5 sn / 10 sn / 30 sn; açıklama bedeli söyler: "her N saniyede bir TokenRadar çalışır" (ADR-059) |
| Git status / dirty mark / ahead and behind | Git durumu / değişiklik işareti / ileride ve geride | `+2 ~3 ?1 !1 ⇡1 ⇣2`, temizse `✓`; işaret `*` (Nerd: oct-dot_fill); taranmayan izlenmeyen dosyalar `??`. "staged" → hazırlanmış, "untracked" → izlenmeyen |
| Countdown (cache timer) | Geri sayım | `cache 4m`, son iki dakikada saniyeyle `cache 1m12s` / `cache 1dk12sn`; canlı yenileme kapalıyken boştayken durur, editör bunu söyler |
| Terminal font | Terminal fontu | Ayarlardaki yardımcı ve diyalog başlığı (ADR-055) |
| Nerd Font | Nerd Font | Çevrilmez. Kademeler: "Nerd Font değil" / "Nerd Font, 3.4 öncesi" / "Nerd Font" |
| Select font / Undo | Fontu seç / Geri al | Terminal satırındaki eylemler; ikisi de diff ve onayla |
| Undo everything / Restore previous state… | Hepsini geri al / Eski haline getir… | Tek tıkla geri dönüş: ayarlar ve kurulan font, tek bir özet onayıyla |
| (statusline labels) | `in` / `out` / `time` → `girdi` / `çıktı` / `süre` | Token ve süre öğelerinin varsayılan etiketleri; `ctx`, `api`, `git` her dilde aynı |
| Active time | Etkin süre | Kullanım olan 5 dakikalık dilimler, ağaçta her dilim bir kez (Adım 18k). "Süre" tek başına kullanılmaz |
| Requests | İstek | Tekilleştirilmiş model yanıtları; alt ajanlar ve advisor çağrıları dahil |
| Thinking within output | Çıktının içinde düşünme | Çıktının alt kalemi, çıktıya eklenmez |
| Resume / Open in terminal | Devam et / Terminalde aç | Satır menüsü ve ayrıntı eylem satırı |
| Active days / First seen | Etkin gün / İlk görülme | Proje okumaları |
| Capacity | Kapasite | Limitin %1'inin karşılığı olan ağırlıklı API maliyeti, `≈$4,15` (ADR-087) |
| Intensity | Yoğunluk | Aynı iş biriminin (mesaj) maliyeti; kapasiteden ayrı tutulur |
| Model mix | Model karışımı | Ayrıştırma halkası ve Örüntüler kartı |
| Token type mix | Token türü karışımı | Girdi, çıktı, cache okuma ve yazma payları |
| Tokens per message | Mesaj başına token | |
| Messages (volume) | Mesaj sayısı (hacim) | Ayrıştırmada ayrı durur |
| Unchanged / Narrowed / Widened | Değişmedi / Daraldı / Genişledi | Kapasite hükmü |
| Can't tell | Söylenemez | Hükmün yerine, nedeniyle: "Söylenemez: kullanım az" |
| Pooled | Havuz | Az kullanımda dört dönemin birlikte ölçülmesi |

**Türkçe yazım kuralları:**
- Yüzde işareti sayıdan önce yazılır: `%72`.
- Ondalık ayırıcı virgüldür: `%23,5`. Binlik ayırıcı noktadır: `12.400`.
- Kısaltmalar: `sa`, `dk`, `sn`.
- Günler: `Pzt Sal Çar Per Cum Cmt Paz`.
- Ekler her zaman `TR_SUFFIX` fonksiyonuyla üretilir: `5'te`, `6'da`, `%72'si`. Asla elle yazılmaz.

## 9. Boş durumlar ve hata durumları

| Durum | Gösterim |
|---|---|
| İlk açılış, indeksleme sürüyor | İlerleme halkası + "Son 30 günün oturumları işleniyor… %42" + "Mevcut pencere hazır" |
| Claude Code bulunamadı | Yol seçme butonu + `CLAUDE_CONFIG_DIR` açıklaması |
| Limit verisi yok (statusline kurulmamış, API onayı yok) | İki seçenek: "Statusline köprüsünü kur (önerilen)" / "API erişimine izin ver" + loglardan tahmin modu (kesikli halka) |
| Token bayat (401) | "Claude Code'u bir kez çalıştırınca güncellenecek" (sakin, hata rengi kullanılmaz) |
| Çevrimdışı | Son değer gösterilir, yanında "X dk önce" ve bulut-çarpı ikonu |
| Format değişikliği şüphesi | "Claude Code güncellenmiş olabilir; bazı veriler okunamıyor" + tanılama butonu |
| Fiyatı bilinmeyen model (ADR-057) | "claude-… için henüz fiyat yok. TokenRadar güncellenene kadar maliyet tahminidir." (sakin, bilgi ikonu) |
