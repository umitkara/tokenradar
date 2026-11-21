# Adım 18j — Görsel düzeltmeler

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18h, 18i | 1 oturum | ⬜ |

## Amaç

2026-11-22 görsel turunda bulunan kusurları gidermek. 18e–18i sayfaların içeriğini değiştirdiği için bu adım en sonda gelir: önce liste yeniden çıkarılır, sonra düzeltilir.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Görsel bulgular temalara dağıtılmaz; ayrı bir adımdır.
- Dizi (18e–18j) bittikten sonra kullanıcı ekranları kendi gözüyle inceleyecek ve kendi gözlemlerini ekleyecek.

## Önerilen kararlar (kullanıcı onayı bekliyor)

- **Yöntem 18d'deki gibidir:** önce denetim, sonra onay. Aşağıdaki liste adımın başında yeniden çekilen görüntülerle güncellenir; hangi bulguların düzeltileceğine kullanıcı karar verir.
- Düzeni değiştiren her düzeltme (ör. kartın yeniden yerleşimi) önce/sonra görüntüsüyle sunulur.

## Önce oku

- `docs/plan/18d-duzen-denetimi.md` (yöntem, betik, açık konular)
- `docs/plan/18e`–`18i` devir notları
- `docs/design-language.md` §4 (bileşenler), §5 (düzenler)
- Bellek notları: ekran görüntüsü incelemesinde dürüstlük, istenmemiş genişlik sınırı koymamak, WebView'ı CDP ile sürmek

## Kapsam

Görsel turun bulguları (galeri, sentetik veri, 1180 px, TR, açık tema). 18e–18i'den sonra geçerliliği yeniden denetlenir.

**Genel Bakış**

- "Şimdi" kartı yalnızca haftalık limitli hesapta yarı boş: halka, tek çubuk ve üç satır metin.
- Grafiğin altındaki oturum şeridi anlaşılmıyor: beş basamağa dağılmış etiketsiz gri çizgi, ≈ 70 px.
- "Bu hafta" kartının sol sütununda maliyetin altı boş; sağdaki çubuklar pencere boyunca uzuyor.

**Oturumlar ve Projeler**

- Filtre satırı 1180 px'te ikiye bölünüyor (sıralama ve dışa aktarma ikinci satırda); proje ayrıntısındaki gömülü listede de.
- Süre sütunu eş aralıklı yazıyla geniş boşluklu ("2 sa 30 dk").
- Alt ajan sütununun başlığı yalnızca "↳".
- Oturum ayrıntısında limite ulaşılmış pencere bandı grafiğin tamamını boyuyor ve çubukları bastırıyor.
- Proje ayrıntısında haftalık çubuklar sağa yaslı, kartın sol üçte biri boş (ADR-069'da bilinçli seçilmişti; yeniden değerlendirilir).

**Pencereler**

- Gün çubuklarında gün adı ve ölçek yok.
- "Proje yok" bir proje adı gibi listeleniyor.
- Limite takılan hafta satırı yalnızca küçük bir simgeyle ayrışıyor.
- Çekmecede kullanım eğrisi ile katkı grafiği hizasız; katkı grafiğinde zaman ekseni yok.

**Örüntüler**

- Model karışımında yalnızca iki tarih etiketi.
- Gün içi dağılımda dikey ölçek yok.

**Önceki adımlardan devreden**

- 75 eşik çizgisi açık temada zeytin-turuncu görünüyor (15a).
- Grafik ipucu imleç yakınındaki çizgiyi örtüyor (15a).
- Ağacın kökü "D:" olarak görünüyor (16b).
- Statusline düzenleyicisi 900 px'te yatay kaydırıyor; diyaloglar taranmadı (18d).
- `PrintWindow` görüntülerinde başlığın üstündeki şerit ekranda doğrulanmadı (18d).

## Kapsam dışı

- Yeni özellik, yeni veri.
- Renk paletinin ya da tipografinin değişmesi (tek tek token düzeltmeleri hariç).
- Onboarding ve native widget.

## Görevler

- [ ] Izgarayı yeniden çek (`audit-layout.mjs`, galeri ve portable kopya); koyu tema, EN ve 900 px dahil.
- [ ] Gerçek kabukta (gezinme çubuğuyla) bak; galeri kabuğu göstermez.
- [ ] Bulgu listesini güncelle ve kullanıcıya sun.
- [ ] Onaylanan düzeltmeler; önce/sonra görüntüleri (git dışında).
- [ ] Denetim betiğinin son koşusu; `design-language.md`.

## Teknik notlar ve tuzaklar

- İlk tur yalnızca açık temayı tek tek inceledi; koyu tema görüntüleri çekildi ama incelenmedi. Kabuk (gezinme çubuğu) hiç görülmedi.
- Gezinme çubuğu 200 px alır; gerçek pencerede içerik galeridekinden dardır, sarmalar daha erken başlar.
- Gerçek veri içeren görüntüler git'e girmez (`%TEMP%` altında kalır).
- "Şimdi" kartının boşluğu 18g'deki tempo cümlesiyle kısmen dolabilir; önce o görülmeli.

## Kabul kriterleri

- [ ] Onaylanan her bulgu ya giderilmiş ya da devir notunda gerekçesiyle açık bırakılmıştır.
- [ ] Denetim betiği yatay taşma, kırpılma ve yükleme kayması bildirmez.
- [ ] Paket bütçesi (18e) geçer.

## Doğrulama

```powershell
pnpm check:all
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main
node scripts/audit-layout.mjs panel
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
