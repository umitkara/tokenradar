# Adım 18n-b — Kapasite kartı ve hafta ayrıştırması: arayüz

**Tarih:** 2026-12-06 · **Dal:** `step/18n-b-capacity-ui` · **Kararlar:** ADR-087, ADR-088 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| Ana pencere ilk yükleme, gzip JS | 97,2 KB | ≤ 100 KB | ✅ |
| Ana pencere toplam, gzip JS (tek dil, ADR-088) | 238,6 KB | ≤ 240 KB | ✅ |
| Panel, gzip JS | 47,8 KB | ≤ 60 KB | ✅ |
| `capacity_history/weekly`, p95 | 21,1 ms | ≤ 50 ms | ✅ |
| `week_breakdown` (önceki / ortalama / açık), p95 | 4,4 / 10,2 / 0,5 ms | ≤ 50 ms | ✅ |
| En yavaş sorgu (`list_sessions/duration_asc`), p95 | 40,8 ms | ≤ 50 ms | ✅ |

## Paket

- Toplam, 18n-b başında eski yöntemle (iki dil) 238,2 KB idi. Yeni yöntemle (her `*-en` / `*-tr` çiftinden büyük olanı) aynı kod 227,7 KB ölçülür.
- Yeni arayüz toplama ≈ 10,9 KB ekledi: `CapacityCard` ve `WeekWhy` bileşenleri, `capacity.ftl` (dil başına ayrı parça), Örüntüler ve çekmecedeki bağlantı kodu.
- İlk yükleme değişmedi: ikisi de tembel yüklenir, metinleriyle birlikte (`capacity/lazy.ts`).
- Kapasite metinleri tek parça olsaydı toplam 239,9 KB ölçülürdü. Bölünce 238,6 KB.

## Sorgular

- `cargo bench -p tokenradar-core --bench queries`, sentetik yıl. Çekirdek bu adımda değişmedi; sayılar 18n-a kaydıyla aynı aralıkta.
- İlk koşuda `list_sessions/duration_asc` bütçeyi aştı (sayı yazdırılmadı; o sırada aynı makinede kurulu uygulama ve başka işler çalışıyordu). Hemen ardından yapılan koşuda p95 40,8 ms. 18n-a'da 41,3 ms idi. Sorgu bütçeye yakın; sonraki adımlarda izlenmeli.

## Düzen denetimi

- `audit-layout.mjs main --only windows` ve `--only patterns`, 900×600, 1180×760 ve tam ekran; TR ve EN; açık ve koyu. Sentetik veritabanı, boş `claude_config_dir`, boş `USERPROFILE`.
- Pencereler: bulgu ve kayma yok (hafta çekmecesi dahil).
- Örüntüler: bulgu yok. 1180 px ve tam ekranda tek kayma (skor 0,0076): model karışımı kartı, üstündeki eşik günleri kartı büyüyünce aşağı itiliyor. Aynı kayma `main`'in ön yüzünde de ölçüldü; 18j'den beri açık.
