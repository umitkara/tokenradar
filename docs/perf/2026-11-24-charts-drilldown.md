# Adım 18i — Grafikler ve keşif: sorgular, paket ve düzen

**Tarih:** 2026-11-24 · **Dal:** `step/18i-charts-and-drilldown` · **Karar:** ADR-079 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| `list_sessions/slot_year` (yıllık aralık, bir gün + saat dilimi, maliyete göre), p95 | 14,9 ms | ≤ 50 ms | ✅ |
| `window_limits/year` (limit seçicinin seçenekleri), p95 | 0,02 ms | ≤ 50 ms | ✅ |
| `scoped_series/30d` (Genel Bakış'ın kapsamlı çizgisi), p95 | 1,28 ms | ≤ 50 ms | ✅ |
| `get_window` (komşular, tepe cümlesi, `hit_at` ile), p95 | 5,4 ms | ≤ 50 ms | ✅ |
| `week_pace/12w` (kapsamlı katmanlar ile), p95 | 11,0 ms | ≤ 50 ms | ✅ |
| `model_mix_trend/year` (pencere eşlemesi ile), p95 | 17,7 ms | ≤ 50 ms | ✅ |
| Koşudaki en yavaş sorgu (`list_sessions/page2`), p95 | 36,4 ms | ≤ 50 ms | ✅ |
| İlk yükleme (gzip JS), en büyük açılış sayfası Genel Bakış | 98,3 KB (önce 98,2 KB) | ≤ 100 KB | ✅ |
| Ana pencere toplam JS (gzip) | 209,2 KB (önce 200,6 KB) | ≤ 240 KB | ✅ |
| Panel JS (gzip) | 46,7 KB | ≤ 60 KB | ✅ |
| Düzen denetimi: Pencereler, Örüntüler, Genel Bakış (3 boyut × TR/EN × iki tema) | 0 bulgu; Örüntüler'de ölçü değişiminde 1 kayma, `main`'de de var | 0 bulgu | ✅ |

## Yöntem

- **Sorgular:**
  - Komut: `cargo bench -p tokenradar-core --bench queries`. Sentetik yıl veritabanı kullanıldı (`examples/gen_synthetic.rs`).
  - Criterion koşusundan önce her sorgu 40 kez çalıştı; p50 ve p95 bu koşulardan alındı.
  - Yeni durumlar: `list_sessions/slot_year`, `window_limits/year`, `scoped_series/30d`. Değişen sorgular (`get_window`, `week_pace`, `model_mix_trend`) var olan durumlarla ölçüldü.
- **Paket:** `pnpm -C app build; node scripts/check-bundle-size.mjs`.
  - İlk ölçümde bütçe aşıldı: Pencereler 101,7 KB idi, çünkü çekmece ve onun çizdiği `Chart` (24,4 KB gzip) sayfanın statik içe aktarmasındaydı.
  - Çekmece ilk kullanımda yüklenecek hale getirildi. Bu kez Genel Bakış 100,5 KB'a çıktı; varsayılan "Bu hafta" görünümü yalnızca tempo grafiğini kullanıyor, 7/30 gün grafiği ise o aralık seçilince yükleniyor. Sonuç 98,1 KB oldu; tepe cümlesi metinleri ile 98,3 KB.
- **Düzen:** `node scripts/audit-layout.mjs main --only <sayfa>`, her sayfa ayrı. `--only` virgüllü listeyi tek bir metin olarak arıyor; adım dosyasındaki komut hiçbir durumu seçmedi.
  - Kurulu uygulama denetim süresince kapatıldı (kullanıcı onayıyla), sonra yeniden başlatıldı.
  - Taşınabilir kopyada limit okuması yok. Pencereler listesi ve Genel Bakış grafiği boş durumda denetlendi.
  - Yeni durumlar galeride (Vite, Playwright, 900 ve 1180 px, TR ve EN) gözle kontrol edildi: kapsamlı çizgi açık/kapalı, 7 gün görünümü, çekmece (tepe cümlesi, eylem satırı), saat dilimli oturum listesi, model karışımının ölçek seçicisi.
  - Örüntüler'deki kayma: % ölçüsüne geçişte kartlar yeniden yerleşiyor (skor 0,239). Aynı durum `main`'de (`a86c54c`) de ölçüldü; bu adımdan gelmiyor.

## Notlar

- Debug uygulaması açılışta `bindings.ts`'i yeniden yazıyor. `main`'e geçip denetim yapınca dosya değişmiş kaldı; geri alındı.
- Galeri konsolunda Fluent uyarısı: `gallery-sessions` iki kez tanımlı (Adım 16a'dan beri). Kapsam dışı, devir notunda.
