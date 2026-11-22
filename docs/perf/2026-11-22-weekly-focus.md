# Adım 18g-a — Haftalık odak (çekirdek): sorgu süreleri

**Tarih:** 2026-11-22 · **Dal:** `step/18g-weekly-focus` · **Karar:** ADR-077

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| `week_pace/12w` (sentetik yıl, p95) | **6,3 ms** | ≤ 50 ms | ✅ |
| `threshold_days/year` | **32,6 ms** | ≤ 50 ms | ✅ |
| `list_digests/12w` (3 saklanmış, 9 sonradan hesaplanmış) | **15,4 ms** | ≤ 50 ms | ✅ |
| `get_digest/stored` · `get_digest/recomputed` | **2,4 ms** · **2,4 ms** | ≤ 50 ms | ✅ |
| `week_range/4w` | **< 0,1 ms** | ≤ 50 ms | ✅ |
| `list_weeks/year` (fark sütunuyla) | **36,1 ms** (17a kaydı: 46,6 ms) | ≤ 50 ms | ✅ |
| `get_overview` (değişmedi) | **8,7 ms** | ≤ 100 ms | ✅ |
| İlk yükleme JS (gzip) | **93,6 KB** (önce 93,5 KB) | ≤ 100 KB | ✅ |
| Ana pencere toplam JS (gzip) | **185,6 KB** | ≤ 240 KB | ✅ |

## Yöntem

- Veritabanı: `gen_synthetic` varsayılanları (bir yıl, 3.000 oturum, ≈ 94 bin okuma), yeni `--stored-summaries 3` varsayılanıyla.
  - `TR_SYNTH_DB=<db> cargo bench -p tokenradar-core --bench queries`. Her sorgu 40 kez çalışır; p50 ve p95 yazılır.
  - Benchmark'ta yeni girdiler: `week_pace/12w`, `threshold_days/year`, `week_range/4w`, `list_digests/12w`, `get_digest/stored`, `get_digest/recomputed`.
- Gerçek verinin kopyası `%TEMP%`'e alındı (`sqlite3 .backup`) ve bu derlemeyle v6'ya yükseltildi. Kurulu uygulamanın veritabanı açılmadı.
  - Geçici bir örnekle ölçüldü; örnek commit edilmedi. Sonuçlar: `week_pace` 2,4 ms, `threshold_days` (yıl) 1,4 ms, `list_digests` (12 hafta) 17,1 ms.
  - Gerçek değerler (hafta sayıları, tepeler) burada yazmaz.
- Paket: `pnpm -C app build; node scripts/check-bundle-size.mjs`. 18g-a yalnızca bağlamaları ve sentetik galeri verisine `delta` alanını ekledi.

## Notlar

- **Makine gürültüsü:** iki koşuda bütçeyi aşan sorgular değişti. İlk koşuda `project_tree/cost` 84,5 ms, `get_project` 84,6 ms; ikincisinde `list_sessions/last_active` 114,9 ms. Bu sorguların kodu bu adımda değişmedi; ikinci koşuda `project_tree` 41,6 ms idi.
  - Önceki adımlar da aynı gürültüyü kaydetti (16b, 17a). Tablodaki yeni sorgular iki koşuda da bütçedeydi; ikinci koşunun değerleri yazıldı.
- `list_weeks/year` değişmedi ya da hızlandı. Fark sütunu tek bir eski pencere okur. `hit_at` artık inceltilmemiş okumaları tarar; ölçülebilir bir maliyeti olmadı.
- `threshold_days/year` en yavaş yeni sorgu: bir yıllık okumaları tek sorguda okur ve hafta hafta birleştirir. Arayüz varsayılan olarak 12 hafta isterse süre kısalır.
- 18g-b'de Genel Bakış'a eklenecek tempo grafiği `week_pace`'i ek olarak çağıracak: ≈ 7 + 6 ms, 100 ms bütçesinin çok altında.
