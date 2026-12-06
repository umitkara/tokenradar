# Elle denenecekler

Devir notlarında "elle denenmedi" ya da "kullanıcı bakmalı" diye kalan maddeler (açık işler taraması, 2026-12-06). Bunları ajan oturumu yapamıyor: native pencereler CDP ile sürülemiyor, tepsi menüsüne tıklanamıyor, Excel ve terminaller açılamıyor, boşta ölçümünü ajanın kendi transcript'i bozuyor.

Bir maddeyi denediğinde kutuyu işaretle ve sorun varsa yanına kısa bir not düş. Sorunlu maddeler sonraki oturumda iş olarak açılır. Not yazarken gerçek kullanım sayısı, yol ya da proje adı yazma: "çalıştı", "sığmadı", "ikinci açılışta konum kayboldu" gibi yaz.

## 0. Hazırlık

- [x] `main`'in derlemesini kur. *(2026-12-06, `2e748ac`, ajan kurdu.)* Kurulu sürüm `v0.2.0`'dan sonraki bir yerel derleme; bu listedeki çoğu madde daha yeni commit'leri gerektiriyor.
  - Kurulum dosyası yerelde derlenir; sürüm yayımlamak ya da etiket açmak gerekmez.
- [x] İlk açılışta tam yeniden indeksleme olur (göç 8, ADR-089). *(2026-12-06: ≈ 29 sn, günlükte hata yok.)*
- [ ] Sayılar öncekiyle aynı görünüyor; yalnızca alt klasörde kalan birkaç oturum başladığı projeye taşınmış.

## 1. Tepsi ve bildirimler

- [ ] Tepsi menüsünde Ayarlar, Hakkında, güncelleme denetimi ve "Başlangıç rehberi…" doğru pencereyi ve sekmeyi açıyor (11, 18c).
- [ ] Ayarlar → Bildirimler → "Geçen haftanın özetini şimdi göster": toast geliyor, tıklayınca Genel Bakış açılıyor (17).
- [ ] Panelin haftalık yüzdesi Claude Code'un `/usage` ekranıyla aynı; 1 puanlık yuvarlama farkı kalmadı (12s, ADR-060).
- [ ] *Fırsat olunca:* tepsi ipucunda bir tahmin 10'un altındaysa tek ondalıkla yazıyor (`≈%3,1`), 10 ve üstünde tam sayı (ADR-076 eki).
- [ ] *Fırsat olunca:* haftalık %75 geçildiğinde Claude Code'daki bant görünüyor ve toast bir kez çıkıyor; uygulama açıkken toast'u yalnızca uygulama gönderiyor (12d).

## 2. Widget, yüzen mod (18)

- [ ] Sürükle-bırak ve kenara yapışma; uygulama yeniden başlayınca konum geri geliyor.
- [ ] Sağ tık menüsü açılıyor, dışarı tıklayınca kapanıyor.
- [ ] `Ctrl+Alt+Shift+R` kısayolu çalışıyor.
- [ ] Tam ekran video ya da sunumda widget gizleniyor, çıkınca geri geliyor.
- [ ] Sanal masaüstü değiştirince widget yeni masaüstünde de görünüyor.

## 3. Widget, görev çubuğu modu (18b)

- [ ] Fare altında vurgu var.
- [ ] Görev çubuğu boyunca sürüklenebiliyor; ofset yeniden başlatmadan sonra geri geliyor.
- [ ] Sağ tık menüsünden yüzen moda ve geri geçiş çalışıyor; çift tıklama beklenen işi yapıyor.
- [ ] Ortalanmış görev çubuğu simgeleriyle çakışmıyor, çakışırsa hizalama ve ofsetle çözülebiliyor.
- [ ] Değer sütununda hiçbir değer kırpılmıyor, `≈%100` dahil (açık işler taraması).
- [ ] *İsteğe bağlı, sistem ayarını değiştirir:* koyu görev çubuğu ve %100 / %150 ölçek.

## 4. Ana pencere

- [ ] **Projeler:** başka bir klasörde başlayıp alt klasöre geçen oturumlar, başladıkları projede görünüyor; alt klasör ayrı bir proje olarak listelenmiyor (ADR-089).
- [ ] **Örüntüler, eşik günleri:** birden çok eşiği geçen haftada her eşik kendi şeridinde; yalnızca %75'i geçen hafta tek şerit yüksekliğinde. Sentetik veride çok eşikli hafta yoktu, ekranda görülmedi (açık işler taraması).
- [ ] **Açık tema:** oturum, proje ve pencere listelerinde fare altındaki satırın zemini ayırt ediliyor. Denetim fareyi hareket ettirmediği için görülmedi (açık işler taraması).
- [ ] **Kapasite kartı ve hafta ayrıştırması** gerçek veride anlamlı görünüyor: cümle, bant ve referans çizgisi (18n). Yalnızca sentetik veride görüldü.
- [ ] **Pencere çekmecesi:** açıklama paneli alttaki sabit eylem satırının altında kalmıyor (18m).

## 5. Dışa aktarma

- [ ] Türkçe arayüzde dışa aktarılan CSV, Excel'de (TR yerel ayarı) çift tıklamayla doğru açılıyor: Türkçe karakterler bozuk değil, sütunlar ayrı (17).

## 6. Terminal ve statusline

- [ ] VS Code terminalinde statusline: Nerd simgeleri, kapsül bar stili ve 12q'nun yeni glifleri doğru çiziliyor (12p, 12q).
- [ ] Nerd Font kurulduktan sonra Windows Terminal ve VS Code yeniden başlatılınca yazı tipi geliyor (12o).
- [ ] *İsteğe bağlı:* `NO_COLOR=1` ile açılan Claude Code'da statusline renksiz (12c).

## 7. Boşta ölçümü

- [ ] Claude Code ve bütün ajan oturumları kapalıyken, yalnızca TokenRadar tepside çalışırken 10 dakika ölç (05, 11). Ajan oturumu bunu yapamaz: kendi transcript'ine yazdığı için uygulama boşta kalmaz:
  ```powershell
  scripts/measure-memory.ps1 -ProcessName tokenradar-app -IntervalMs 1000 -DurationSec 600
  ```
  Bütçe: boşta CPU < %0,1, tepsi belleği ≤ 25 MB (`docs/performance-budget.md`). Çıktının yalnızca özet satırlarını paylaş.
