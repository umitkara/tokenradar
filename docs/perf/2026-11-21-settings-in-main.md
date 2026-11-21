# Adım 18c — Ayarlar ana pencerede: paket, açılış ve bellek

**Tarih:** 2026-11-21 · **Dal:** `step/18c-settings-in-main` · **Karar:** ADR-073 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| `main.html` JS (gzip, tüm tembel sayfalarla) | **177,8 KB** (taşımadan önce 124,8 KB; yorumlu `.ftl` ile 181,0 KB) | ≤ 180 KB | ✅ (2,2 KB pay) |
| `panel.html` JS (gzip) | **45,8 KB** (önce 47,6 KB) | ≤ 60 KB | ✅ |
| Ana pencere açılışı, Genel Bakış (panel açıkken, 3 koşu) | 65,0 / 66,6 / 71,2 ms | — | karşılaştırma |
| Ana pencere açılışı, Ayarlar → Genel (panel açıkken, 3 koşu) | 73,6 / 77,3 / 81,9 ms | — | ≈ +10 ms |
| Ana pencere + panel açık; altı ayar bölümü ve beş sayfa gezilirken | private WS tepe **117,9 MB** | ≤ 180 MB | ✅ |
| Statusline bölümünde 12 sn | 105,1–114,9 MB | ≤ 180 MB | ✅ |

## Yöntem

- **Paket:** `pnpm -C app build; node scripts/check-bundle-size.mjs`.
- **Derleme:** `pnpm tauri build --no-bundle --features spike`. Release derlemesinin portable kopyası sahte limitlerle çalıştı (`TOKENRADAR_FAKE_LIMITS=panel:no-five-hour`); veritabanı açılmadı, gerçek veri okunmadı. Kurulu uygulama kullanıcı onayıyla kapatıldı ve ölçümden sonra yeniden başlatıldı.
- **Açılış:** Her koşuda süreç yeniden başlatıldı, panel açıldı, sonra panelden `open_main` ya da `open_settings` çağrıldı. Süre `main_window`'un `cold open` log satırıdır (pencerenin oluşturulmasından sayfanın `main_ready` demesine).
- **Bellek:** `scripts/measure-memory.ps1 -RootPid <app> -IntervalMs 500 -DurationSec 75`, bütün süreç ağacı. Senaryo CDP ile sürüldü: panel → Ayarlar (Genel) → Kaynaklar → Bildirimler → Gizlilik → Hakkında → Statusline (12 sn) → beş sayfa → yeniden Statusline.
- **Ham veri:** `raw/2026-11-21-settings-in-main.csv` (yalnızca bellek ve süre).

## Sınırlar

- **Açılış süreleri Adım 15b'nin 434 ms'siyle karşılaştırılamaz.** Burada panel zaten açıktı; WebView2 tarayıcı süreci sıcaktı. Ölçüm yalnızca Genel Bakış ile Ayarlar arasındaki farkı gösterir. Süreçteki ilk WebView olarak ayarların açılması ölçülmedi.
- **Veri sahtedir.** Analiz sayfaları boş durumlarını gösterdi; gerçek veriyle bellek Adım 17b'deki gibi daha yüksek olur (134–147 MB kalıcı). Ayarların payı bunun üstüne ≈ 10–15 MB ekleyebilir; gerçek veriyle ölçülmedi.
- Bellek örneklemesi panel penceresini de içerir.
- Eski ayarlar penceresinin belleği bu oturumda ölçülmedi; ayrı pencerenin kalkmasıyla kazanılan bellek sayıya dökülmedi.
