# Adım 18j — Görsel düzeltmeler

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18h, 18i | 1 oturum | ✅ (2026-11-24) |

## Amaç

2026-11-22 görsel turunda bulunan kusurları gidermek. 18e–18i sayfaların içeriğini değiştirdiği için bu adım en sonda gelir: önce liste yeniden çıkarılır, sonra düzeltilir.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Görsel bulgular temalara dağıtılmaz; ayrı bir adımdır.
- Dizi (18e–18j) bittikten sonra kullanıcı ekranları kendi gözüyle inceleyecek ve kendi gözlemlerini ekleyecek.

## Kullanıcıyla kararlaştırılanlar (2026-11-24)

- Güncellenen bulgu listesinin tamamı düzeltilir (G1–G5, O1–O13, P1–P7, R1–R4, A1–A3).
- Terminal önizlemesinde yazının alt sınırı 10 px kalır; 900 px'lik pencerede 120 sütunun yatay kayması kabul edilir (A1).
- Kullanıcı ekranları kendi gözüyle inceledi ve adımın sonucunu onayladı; ek gözlem bildirmedi.

## Önerilen kararlar (kullanıcı onayı bekliyor)

- **Yöntem 18d'deki gibidir:** önce denetim, sonra onay. Aşağıdaki liste adımın başında yeniden çekilen görüntülerle güncellenir; hangi bulguların düzeltileceğine kullanıcı karar verir.
- Düzeni değiştiren her düzeltme (ör. kartın yeniden yerleşimi) önce/sonra görüntüsüyle sunulur.

## Önce oku

- `docs/plan/18d-duzen-denetimi.md` (yöntem, betik, açık konular)
- `docs/plan/18e`–`18i` devir notları
- `docs/design-language.md` §4 (bileşenler), §5 (düzenler)
- Bellek notları: ekran görüntüsü incelemesinde dürüstlük, istenmemiş genişlik sınırı koymamak, WebView'ı CDP ile sürmek

## Kapsam

Bulgu listesi 2026-11-24'te yeniden çıkarıldı. Bakılanlar: galeri (1180 ve 900 px, TR ve EN, açık ve koyu), sentetik veriyle gerçek kabuk (900 ve 1180 px, TR), gerçek veri kopyasıyla gerçek kabuk (TR açık: 900, 1180, büyütülmüş; TR koyu: 1180, büyütülmüş; EN açık: 900, 1180, büyütülmüş). Bakılmayanlar: EN koyu kabuk, panel, diyaloglar. Hangi bulguların düzeltileceğine kullanıcı karar verir.

**Genel Bakış**

- G1. "Şimdi" kartı varsayılan boyutta yarı boş: halka, bir iki çubuk ve üç satır metin. Büyütülmüş pencerede çubuklar uzar, boşluk kalmaz.
- G2. 7 ve 30 günlük grafiğin altındaki oturum şeridi anlaşılmıyor: beş basamağa dağılmış etiketsiz gri çizgi. Altyazı eklendi ama yetmiyor.
- G3. "Bu hafta" kartının sol sütununda maliyetin altı boş; sağdaki çubuklar pencere boyunca uzuyor.
- G4. Gösterge düğmesindeki "Fable · haftalık" öteki göstergelerden koyu görünüyor.
- G5. 75 eşik çizgisi açık temada zeytin-turuncu (15a).

**Oturumlar ve Projeler**

- O1. Filtre satırı varsayılan boyutta ikiye bölünüyor (TR ve EN); 900 px'te üç, proje ağacında dört satır. Proje ayrıntısındaki gömülü listede de sarıyor.
- O2. Model filtresi yerel `<select>`, proje seçici özel bileşen: yan yana iki farklı görünüm.
- O3. Birimli değerler eş aralıklı yazıyla geniş boşluklu: süre ("2 sa 30 dk"), "≈%18/hafta", "35,6 Mn", özet satırlarındaki "1 sa önce".
- O4. Alt ajan sütununun başlığı yalnızca "↳".
- O5. Oturum ayrıntısında limite ulaşılmış pencere bandı grafiğin tamamını boyuyor.
- O6. Oturum ayrıntısındaki "Limit payları" tablosunda sütunlar bir yanda toplanıyor; büyütülmüş pencerede "Pay" ile ad arasında çok geniş boşluk.
- O7. Proje ayrıntısında haftalık çubuklar 8 haftadan azken sağa yaslı (ADR-069).
- O8. Proje ayrıntısında tek haftası olan projede ≈%0 değeri tam boy çubukla çiziliyor.
- O9. "En pahalı oturumlar"da payı olmayan satır "–" yerine boş.
- O10. Eşit boylu kart çiftlerinde kısa kartın altı boş (model karışımı, alt ajanlar).
- O11. 900 px'te ağaç görünümünde ad sütunu dar: adlar yer varken kesiliyor. Düz listede yol alt satırı da öyle.
- O12. Ağacın kökü "D:" (16b).
- O13. `<synthetic>` model adı rozet ve satır olarak görünüyor ($0,00).

**Pencereler**

- P1. Haftalık döngülerde "Fark" sütunu varsayılan boyutta üç satıra sarıyor ve işareti sayıdan ayırıyor (TR ve EN); "Anthropic'in kırılımı" iki satır. 900 px'te "Fable · haftalık" başlığı da sarıyor.
- P2. Gün çubuklarında gün adı ve ölçek yok.
- P3. "Proje yok" bir proje adı gibi listeleniyor.
- P4. Çekmecede kullanım eğrisi ile katkı grafiği hizasız; katkı grafiğinde zaman ekseni yok, "≈%52" etiketi boşta duruyor.
- P5. Katkı grafiğinde "Diğer oturumlar" grisi baskın; koyu temada daha da parlak.
- P6. Çekmecenin özet satırı ("Tepe: … API karşılığı: … Oturum: …") etiketleriyle birlikte eş aralıklı.
- P7. Liste sekmesinde özet kartı sonradan gelip tabloyu itiyor (kayma 0,07–0,12).

**Örüntüler**

- R1. Yalnızca haftalık limitli hesapta "Gün içi dağılım" kartı yandaki kartın boyuna uzuyor; eşiğe ulaşılmayan haftalarda "Haftalık eşik günleri" satırları boş ızgara.
- R2. Model karışımında yalnızca iki tarih etiketi; tek haftada dar bir sütun.
- R3. Gün içi dağılımda ve risk grafiğinde dikey ölçek yok.
- R4. Ölçü değişince 22 px kayma (0,006).

**Ayarlar ve genel**

- A1. Statusline önizlemesi yatay kaydırıyor: 900 px'te belirgin, 1180 px'te 23 px (18d).
- A2. Bildirimler sekmesinde yüklemede 40 px kayma (0,02).
- A3. Grafik ipucu imleç yakınındaki çizgiyi örtüyor (15a).

**Kusur çıkmayanlar**

- Başlığın üstündeki şerit gerçek ekranda yok; `PrintWindow` yakalama kusuru (18d'den devreden soru kapandı).
- Başlığın odak halkası fareyle gezinmede çıkmıyor, yalnızca klavye kullanımından sonra çıkıyor; beklenen davranış.
- Sentetik kabukta halkanın ortasındaki "–" sentetik veritabanının eksiği; gerçek veride doğru.

## Kapsam dışı

- Yeni özellik, yeni veri.
- Renk paletinin ya da tipografinin değişmesi (tek tek token düzeltmeleri hariç).
- Onboarding ve native widget.

## Görevler

- [x] Izgarayı yeniden çek (`audit-layout.mjs`, galeri ve portable kopya); koyu tema, EN ve 900 px dahil.
- [x] Gerçek kabukta (gezinme çubuğuyla) bak; galeri kabuğu göstermez.
- [x] Bulgu listesini güncelle ve kullanıcıya sun.
- [x] Onaylanan düzeltmeler; önce/sonra görüntüleri (git dışında).
- [x] Denetim betiğinin son koşusu; `design-language.md`.

## Teknik notlar ve tuzaklar

- İlk tur yalnızca açık temayı tek tek inceledi; koyu tema görüntüleri çekildi ama incelenmedi. Kabuk (gezinme çubuğu) hiç görülmedi.
- Gezinme çubuğu 200 px alır; gerçek pencerede içerik galeridekinden dardır, sarmalar daha erken başlar.
- Gerçek veri içeren görüntüler git'e girmez (`%TEMP%` altında kalır).
- "Şimdi" kartının boşluğu 18g'deki tempo cümlesiyle kısmen dolabilir; önce o görülmeli.

## Kabul kriterleri

- [x] Onaylanan her bulgu ya giderilmiş ya da devir notunda gerekçesiyle açık bırakılmıştır.
- [ ] Denetim betiği yatay taşma, kırpılma ve yükleme kayması bildirmez. _(Karşılanmadı: 900 px'te statusline önizlemesi ve Örüntüler'de bir yükleme kayması kaldı; çekmecedeki `overlap` bulguları betik kuralı değiştirilerek kapandı. Devir notuna bakın.)_
- [x] Paket bütçesi (18e) geçer.

## Doğrulama

```powershell
pnpm check:all
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main
node scripts/audit-layout.mjs panel
```

## Devir notu

**Yapılanlar (2026-11-24)**

- Bulgu listesinin 32 maddesi için kod değişikliği yapıldı; ikisi kısmen açık kaldı (A1 ve Örüntüler'deki yükleme kayması, aşağıda).
- **Genel Bakış:** halka az satırda 120 px (G1); oturum şeridi 16 px'lik adlı satırlar (G2); "Bu hafta" üç sütun (G3); gösterge düğmesi öteki girdilerle aynı mürekkepte (G4); `--chart-warn` (G5).
- **Oturumlar ve Projeler:** filtre satırı iki bilinçli sıra (O1); `Select` oku `▾` (O2); `.readout` kelime aralığı −0,25 em (O3); "Ajan" başlığı (O4); limite ulaşmış pencere 3 px çizgi (O5); tablolarda ad sütunu esner (O6); haftalık çubuklar tam genişlik ve ölçek tabanı (O7, O8); eksik pay `–` (O9); kartlar içerik boyunda (O10); yol ve ağaç adı ölçülen genişliğe göre (O11); `D:\` (O12, çekirdekte `queries/tree.rs`); `<synthetic>` gizli (O13).
- **Pencereler:** "Fark" tek satır, dar düzen eşiği 1.000 px, gün harfleri ve ölçek notu, "Proje yok" soluk (P1–P3); çekmecede iki grafik aynı çizim alanında ve eksende (P4), "Diğer oturumlar" %30 (P5), özet satırında yalnızca değerler mono (P6); liste sekmesinde limit seçici ve iskelet (P7).
- **Örüntüler:** kart çifti içerik boyunda, eşiksiz haftada tek şerit (R1); tek haftada yatay çubuk, çok haftada eşit aralıklı tarihler (R2); ölçek notları (R3); `≈` notunun satırı her ölçüde yer tutar (R4).
- **Ayarlar ve genel:** terminal önizlemesi yazıyı 13 → 10 px arasında sığdırır (A1); bildirimler sekmesi tercihleri bilinene kadar çizilmez (A2); grafik ipucu çizim alanının üstüne ya da altına sabitlenir (A3, `chart/tooltip.ts`).
- `docs/design-language.md` güncellendi (her değişiklik "Adım 18j" ile işaretli).

**Doğrulama**

- `pnpm check:all` temiz (319 ön yüz testi, Rust testleri, clippy, fmt).
- Paket: panel JS 46,6 / 60 KB; ana pencere ilk yükleme 98,6 / 100 KB; toplam 211,1 / 240 KB. İlk yükleme sınıra 1,4 KB kaldı.
- `audit-layout.mjs main`, sentetik veritabanı (3.000 oturum, 102 pencere, 5 saatlik pencere yok), 21 durum × 3 boyut × TR/EN × açık/koyu. Son durum:
  - Yatay taşma: yalnızca statusline önizlemesi, 900 px'te +92 px (A1, aşağıda).
  - Kırpılma yok. `ellipsis` bulguları: oturum listesinde ipuçlu alt satır (900 px, TR) ve 18d'nin iki istisnası (statusline öğe listesi).
  - Yükleme kayması: yalnızca Örüntüler, 1180 px ve büyütülmüş pencerede (aşağıda).
- `audit-layout.mjs panel`: 16 sahne × 2 görünüm × 4 bileşim, kayma dışında bulgu yok. Raporlanan kaymalar sahne değişimleridir (içerik değişiyor); aynı sahneler değişiklikten önceki koşuda da var, sayı koşudan koşuya oynuyor (67, 92, 76).
- Önce/sonra görüntüleri `%TEMP%\tr-18j` altında (galeri, kabuk, panel, ayarlar); git'e girmedi.

**Sapmalar**

- **Denetim betiğinin kuralı değişti** (`scripts/audit-layout.mjs`, `layer`): bir kaplamanın içindeki `position: sticky` çubuk artık ayrı katman sayılır ve altından kayan içerikle çakışması raporlanmaz.
  - Neden: çekmecenin grafiği uzayınca pay tablosu, alttaki eylem çubuğunun ("Önceki / Sonraki / Dışa aktar / Kapat") arkasına denk geldi ve betik bunu `overlap` saydı (her bileşimde 2–5 bulgu). Çubuk opak ve akışta son öğe: içerik sonuna kadar kaydırılınca hiçbir satır çubuğun altında kalmaz. Arayüzde değişiklik yapılmadı.
  - Bedeli: "denetim bulgu bildirmiyor" sonucu bu bulgular için betik değiştiğinden geçiyor. İleride içeriği gerçekten örten (opak olmayan ya da akış dışı) bir yapışkan çubuk da yakalanmaz. Uygulamada tek yapışkan öğe budur; yenisi eklenirse elle bakılmalı.
- İlk tam denetim yanlış veride başladı: yeni derleme için çalıştırılan `prepare` sentetik veritabanını silmişti ve kopya gerçek transcript'leri dizinledi. Koşu durduruldu, veritabanı yeniden üretildi; o koşunun görüntüleri silindi.
- Denetim üç regresyonumu yakaladı, üçü de düzeltildi: `.readout` kelime aralığı arayüz yüzlü cümlelerde boşlukları yuttu (dört Örüntüler bileşeninde `word-spacing: normal`); R4'ün not satırı yükleme yer tutucusunda yoktu (24 px kayma); proje ağacında "Tümünü aç" bağlantıları dışa aktarma düğmesini itiyordu.
- `Select` ve proje seçicinin oku ayrı öğe yerine `::after`: betik oku alanla çakışan metin sayıyordu.
- Önceki özetlerde "panel denetimi 0 bulgu" denmişti; doğrusu "kayma dışında bulgu yok"tur (yukarıda).

**Açık konular**

- **A1, karara bağlandı:** 900 px'lik pencerede 120 sütunluk önizleme hâlâ 92 px kayıyor. Kutu 637 px; sığması için yazının 8,7 px olması gerekir, alt sınır 10 px. 1180 px'te sığıyor. Kullanıcı kararı (2026-11-24): alt sınır 10 px kalır, bu kayma kabul edilir.
- **Örüntüler'de yükleme kayması** (1180 px ve büyütülmüş, skor 0,008): "Haftalık eşik günleri" kartının boyu hafta sayısına bağlı; iskelet 192 px, 11 haftada içerik yaklaşık 390 px, alttaki model karışımı kartı aşağı itiliyor. 18i'de de vardı. Satır sayısı yüklenmeden bilinmiyor.
- Isı haritasının altında maliyet ve token ölçülerinde yaklaşık 24 px boş satır kalıyor (R4'ün bedeli).
- Kartlar içerik boyunda olunca (O10, R1) kısa kartın **altında** sayfa zemini görünüyor; boşluk kartın içinden dışına taşındı.
- Düz proje listesinde 900 px'te yol alt satırı sütun genişliğine (yaklaşık 20 karakter) kısalıyor.
- Sentetik veride halkanın ortası `–` (veritabanının eksiği, gerçek veride doğru).
- Bakılmayanlar: son koşunun 252 görüntüsünden yaklaşık 15'i tek tek incelendi (TR açık 900 ve 1180, TR koyu 1180, EN açık 900); gerisi yalnızca betikle denetlendi. O11–O13 son hâliyle gerçek veride yeniden görülmedi. Diyaloglar ve widget görülmedi.
- Kullanıcı ekranları inceledi ve onayladı (2026-11-24).

**Sonraki adıma notlar**

- `prepare` veri dizinini siler: yeni derlemeden sonra sentetik veritabanı yeniden üretilmeli (`gen_synthetic --out <kopya>/data/tokenradar.db --end-now --no-five-hour --config-dir <boş dizin>` ve `config.toml`'da `claude_config_dir`). Yoksa kopya gerçek `~/.claude` dizinini okur ve Pencereler sayfası boş kalır.
- Rapor koşunun sonunda yazılır; ara sonuç yalnızca günlük satırlarıdır.
- Yeni bir yükleme yer tutucusu, yerini alan içeriğin her satırını taşımalı.
- Ana pencerenin ilk yükleme bütçesinde 1,4 KB kaldı; 19. adım yeni kod eklerse önce yer açmalı.
