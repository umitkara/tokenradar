# Adım 18g-b — Haftalık odak arayüzü: Genel Bakış tempo grafiği, sorgular, paket

**Tarih:** 2026-11-23 · **Dal:** `step/18g-b-weekly-ui` · **Karar:** ADR-077

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| Genel Bakış'a geçiş, tempo grafiği veriyle boyanana kadar (12 geçiş) | **66 ms** medyan (55,5–75,5) | ≤ 100 ms | ✅ |
| Aynı geçiş, "Bu hafta" ve "7 gün" yan yana (7'şer geçiş) | **72 / 73 ms** medyan | — | fark yok |
| Uygulama içi IPC: `get_overview` / `week_pace(12)` / ikisi paralel (8 çağrı) | **41 / 17,5 / 47 ms** medyan | — | |
| `week_pace/12w` (sentetik yıl, p95) | **6,1 ms** | ≤ 50 ms | ✅ |
| `threshold_days/year` (p95) | **31,2 ms** | ≤ 50 ms | ✅ |
| `list_weeks/year` (`change` alanıyla, p95) | **34,0 ms** (18g-a: 36,1) | ≤ 50 ms | ✅ |
| `get_overview` (p95) | **6,9 ms** | ≤ 100 ms | ✅ |
| İlk yükleme JS (gzip, en büyük açılış sayfası Genel Bakış) | **97,2 KB** (18g-a: 93,6) | ≤ 100 KB | ✅ |
| Ana pencere toplam JS (gzip) | **195,4 KB** (18g-a: 185,6) | ≤ 240 KB | ✅ |

## Yöntem

- **Makine:** önceki kayıtlarla aynı (i5-13420H, 16 GB, %125 ölçek). Build: `pnpm -C app tauri build --no-bundle` (release).
- **Veri:** `gen_synthetic --end-now --config-dir <boş klasör>` (bir yıl, 3.000 oturum, ≈ 94 bin okuma, 3 saklanmış özet). Portable kopya, `%TEMP%` altında. Kurulu uygulama ölçüm süresince kapatıldı (kullanıcı onayıyla).
- **Geçiş:** açık pencerede CDP ile `#windows`'a gidip 1,5 s sonra `#overview`'a dönüldü. Süre, dönüşten `.pair` (veri) ve tempo kartının kanvası göründükten sonraki kareye kadardır. 15b'deki "Genel Bakış'a geçiş, veriyle boyanana kadar" ölçümüyle aynı.
- **Karşılaştırma:** aynı döngü `#overview?chart=7d` ile (eski görünüm) koşuldu; koşul "herhangi bir kanvas".
- **Sorgular:** `TR_SYNTH_DB=<db> cargo bench -p tokenradar-core --bench queries` (sabit tarihli sentetik veritabanı).
- **Ham veri:** `raw/2026-11-23-overview-pace.csv` (yalnızca süreler).

## Notlar

- İlk koşu (medyan ≈ 107 ms) uygulamanın açılışıyla çakıştı: ikinci hesap (bilgisayardaki gerçek `~/.claude`) o sırada indeksleniyordu. Sayıları kullanılmadı. Sonraki üç koşu 55–90 ms aralığında kaldı.
- Uygulama içindeki `get_overview` (≈ 41 ms) benchmark'tan (≈ 7 ms) yavaş. Ölçüm IPC'yi, serileştirmeyi ve canlı oturum birleştirmesini de içeriyor; sentetik veri gerçek veriden ağır (15b'de gerçek veriyle geçiş 42,7 ms). `week_pace` paralel çalıştığı için toplam yalnızca ≈ 6 ms uzuyor.
- Tempo grafiği ek bir uPlot örneği değil: "Bu hafta" görünümünde 7 günlük grafiğin yerine kurulur.
- İlk yükleme 3,6 KB büyüdü (aralık seçici, tempo düzeni ve grafiği Genel Bakış'ta). Özet kartı ve bildirim metinleri tembel yüklenir. Pay 2,8 KB kaldı: Genel Bakış'a yapılacak sonraki eklemeler tembel yüklenmeli.
- **Ölçüm tuzağı:** `--config-dir` var olmayan bir klasörü gösterirse uygulama seçilen dizini "yok" sayar ve birincil hesap olarak gerçek `~/.claude`'a düşer. Gerçek statusline okuması da o hesaba yazılır. Sentetik ölçüm ve görüntüler için boş da olsa var olan bir klasör gerekir.
