# Adım 18e — Bağlantılar ve hatırlanan durum: paket, açılış ve rota geçişi

**Tarih:** 2026-11-22 · **Dal:** `step/18e-links-and-state` · **Karar:** ADR-075 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| İlk yükleme: giriş + en ağır analiz sayfası (gzip JS) | **89,4 KB** (Pencereler; adımın başında 87,6 KB) | ≤ 100 KB | ✅ |
| Ana pencere toplam JS (gzip, tüm tembel sayfalar) | **182,6 KB** (önce 179,2 KB) | ≤ 240 KB | ✅ |
| `panel.html` JS (gzip) | **46,6 KB** (önce 46,2 KB) | ≤ 60 KB | ✅ |
| Ana pencere açılışı, son sayfa geri yüklenerek (`#projects?range=7d`, 3 koşu) | 70,2 / 81,0 / 85,4 ms | ≤ 600 ms | ✅ |
| Ana pencere açılışı, Genel Bakış deep link'iyle (3 koşu) | 90,1 / 79,3 / 78,9 ms | ≤ 600 ms | ✅ |
| Rota geçişi, çerçeve (hata ayıklama derlemesi, 1 tur) | Genel Bakış 60, Pencereler 32, Oturumlar 36, Projeler 29, Örüntüler 11 ms | ≤ 100 ms | ✅ (gösterge) |

## Yöntem

- **Paket:** `pnpm -C app build; node scripts/check-bundle-size.mjs`.
- **Açılış:**
  - `pnpm -C app tauri build --no-bundle` ile release derlemesi alındı. Bu derlemenin portable kopyası, gerçek veritabanının geçici bir kopyasıyla çalıştı (`scripts/audit-layout.mjs prepare --real`, depo dışında).
  - Kurulu uygulama kullanıcı onayıyla kapatıldı ve ölçümden sonra yeniden başlatıldı.
  - Her koşuda süreç yeniden başlatıldı. Panel açılmadı; WebView2 tarayıcı süreci soğuktu. İkinci süreç `tokenradar://main` ya da `tokenradar://main/overview` ile çağrıldı.
  - Süre, `main_window`'un `cold open` günlük satırıdır: pencerenin oluşturulmasından sayfanın `main_ready` demesine kadar.
- **Rota geçişi:** Hata ayıklama derlemesi Vite sunucusuyla çalıştı. Her sayfada `route-start` ile `route:<rota>` ölçüsü arası alındı (Main.svelte), tek tur. Release ölçümü değildir; yalnızca bağlantıların geçişi yavaşlatmadığını gösterir.
- **Gezinti denetimi:** Depo dışındaki geçici bir CDP betiği 34 durumu denetledi. Hepsi geçti:
  - ayrıntıdan dönüşte "geri"nin hedefi ve adı
  - çekmecenin kaynağa dönmesi
  - geçmiş girdisinin kaynağını koruması
  - "Tümü" bağlantıları ve "… beri" çipi
  - liste konumu ve etkin satır
  - ağacın katlanması ve kaydı
  - TTL sonrası son sayfa
  - deep link önceliği
- Ham veri yoktur; sayılar burada.

## Sınırlar

- Açılış süreleri Adım 15b'nin 434 ms'siyle karşılaştırılamaz. O ölçüm ikinci sürecin başlatılmasını ve pencerenin görünmesini de içeriyordu; buradaki yalnızca webview'dan ilk boyamaya kadardır (15b'de bu kısım 72,6 ms idi).
- Pencerenin TTL sonrası yeniden açılışını hata ayıklama derlemesiyle CDP üzerinden de denedim: 547–893 ms. Bu sayı CLI çağrısını, Vite sunucusunu ve hata ayıklama portunu içerir; bütçeyle karşılaştırılamaz.
- Bellek ölçülmedi. Bu adım yeni bir süreç ya da pencere eklemedi; `VirtualList` konum belleği en çok 50 küçük kayıttır.
