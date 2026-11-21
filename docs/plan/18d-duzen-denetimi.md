# Adım 18d — Düzen denetimi: kayma ve taşma

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18c | 1–2 oturum | ⬜ |

## Amaç

Pencere boyutu, dil ve ölçek değiştikçe ortaya çıkan konum kaymalarını ve taşmaları bulmak ve gidermek. Sayfa düzenleri her boyutta tutarlı olmalı.

## Kullanıcıyla kararlaştırılanlar (2026-11-21)

- **Kapsam:** ana pencere sayfaları, ayar bölümleri (18c'den sonraki yerinde) ve tray paneli. Onboarding kapsam dışı.
- **Yöntem:** önce denetim, sonra onay. Bulgular liste halinde sunulur; hangilerinin düzeltileceğine kullanıcı karar verir.

## Önce oku

- `docs/plan/18c-ayarlar-ana-pencerede.md` devir notu
- `docs/design-language.md` (boşluk ve tipografi token'ları, §5 düzenler)
- Bellek notları: WebView'ı CDP ile sürmek, ekran görüntüsü incelemesinde dürüstlük, git'e gerçek veri girmemesi

## Kapsam

- **18d-a, denetim:** Her yüzey şu ızgarada taranır ve görüntülenir:
  - Ana pencere ve ayarlar: 900×600 (en küçük), 1180×760 (varsayılan), büyütülmüş; TR ve EN; açık ve koyu.
  - Tray paneli: Özet ve Ayrıntı; limitli, limitsiz ve boş durumlar; TR ve EN.
  - Bakılacaklar: taşan veya kesilen metin, üst üste binen öğeler, veri gelince zıplayan düzen (iskelet → içerik), kaydırma çubuğu belirince kayan içerik, hizasız sütunlar, boş kalan alan, uzun adlar (proje yolu, model adı), büyük sayılar.
  - Çıktı: yüzey başına bulgu listesi (konum, koşul, önerilen düzeltme). Görüntüler gerçek veri içerir; git'e girmez.
- **18d-b, düzeltme:** Kullanıcının onayladığı bulgular giderilir. Ortak kökler (ör. `min-width: 0` eksikliği, `scrollbar-gutter`, sabit yükseklikli iskeletler) bileşen düzeyinde çözülür.

## Kapsam dışı

- Yeni özellik, yeni sayfa, görsel dilin değişmesi (renk, tipografi).
- Onboarding ve native widget.
- %150 ölçek ve yüksek kontrast: kullanıcının sistem ayarını değiştirmeyi gerektirir; yalnızca CDP ile öykünülebildiği kadar bakılır.

## Görevler

- [ ] Denetim betiği: CDP ile boyut, dil ve tema ızgarasında görüntü alma (git dışında bir klasöre).
- [ ] Otomatik taşma taraması: `scrollWidth > clientWidth` ve görünüm alanı dışına çıkan öğeler.
- [ ] Bulgu listesi ve kullanıcı onayı.
- [ ] Onaylanan düzeltmeler; her biri için önce/sonra görüntüsü.
- [ ] Kalıcı koruma: uygun olanlar için bileşen testi veya galeri durumu.

## Teknik notlar ve tuzaklar

- Bu makinede "Animasyon efektleri" kapalı; geçişler `Emulation.setEmulatedMedia` ile denenir.
- Görüntü `PrintWindow(hwnd, hdc, 2)` ile alınır; tuş gönderilmez.
- Dev derlemesi kurulu uygulamayla aynı anda çalışamayabilir; kurulu uygulamayı kapatmak kullanıcı onayı ister.

## Kabul kriterleri

- [ ] Izgaradaki hiçbir birleşimde yatay taşma veya kesilmiş metin kalmaz (bilinçli kısaltmalar hariç, ipucu ile).
- [ ] Veri geldiğinde ve kaydırma çubuğu belirdiğinde düzen kaymaz.
- [ ] Onaylanan her bulgu ya giderilmiş ya da devir notunda gerekçesiyle açık bırakılmıştır.

## Doğrulama

```powershell
pnpm -C app check
pnpm -C app lint
pnpm -C app test
pnpm -C app build; node scripts/check-bundle-size.mjs
pnpm dev   # denetim betiği ızgarayı yeniden çeker
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
