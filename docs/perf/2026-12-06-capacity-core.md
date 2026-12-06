# Adım 18n-a — Kapasite geçmişi ve hafta ayrıştırması: sorgular

**Tarih:** 2026-12-06 · **Dal:** `step/18n-capacity-intensity` · **Karar:** ADR-087 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| `capacity_history` (haftalık / 5 saatlik), p95 | 20,2 / 0,04 ms | ≤ 50 ms | ✅ |
| `week_breakdown` (önceki hafta / 4 hafta ortalaması / açık hafta), p95 | 3,9 / 9,9 / 0,5 ms | ≤ 50 ms | ✅ |
| İlk uygulama: `capacity_history` tek geniş `usage_5m` okumasıyla | p95 103,9 ms | ≤ 50 ms | ❌ → sorgu biçimi değişti |
| Bu adımın dokunmadığı sorgular | hepsi ≤ 41,3 ms (en yavaş `list_sessions/duration_asc`) | ≤ 50 ms | ✅ |

## Yöntem

- `cargo bench -p tokenradar-core --bench queries`, sentetik yıl veritabanı (`examples/gen_synthetic.rs`). Her sorgu Criterion'dan önce 40 kez çalışır; p50 ve p95 bu koşulardandır.
- Haftalık durumlar `list_weeks`'in döndürdüğü en yeni kapanmış haftayı ve açık haftayı kullanır.
- Sentetik veritabanında 5 saatlik pencere yoktur; `capacity_history/session` yalnızca boş yolun maliyetini ölçer. 5 saatlik limitin gerçek yükü ölçülmedi (ADR-041: referans hesapta bu pencere yok).
- Bir ara koşuda `export/daily_csv_year` bütçeyi aştı. O sırada aynı makinede derleme çalışıyordu. Sessiz koşuda 33,8 ms ölçüldü; 18k kaydında 38,6 ms idi. Sorgu bu adımda değişmedi.

## Sorgu biçimi

İlk uygulama, limitin bütün dönemlerini kapsayan tek bir `usage_5m` okumasını model ailesine göre grupluyordu. Sentetik yılda bu okuma tablonun büyük kısmını tarıyordu.

Yeni biçim:

- Maliyet dönem başına okunur; her okuma zaman indeksinde dar bir aralıktır.
- Aile ağırlıkları `models` tablosundan bir `CASE u.model_id` ifadesine çevrilir. SQLite yalnızca `bucket_ts`'e göre ve indeks sırasıyla gruplar.

## Yeni sorgular (ms)

| Sorgu | İlk p50 | İlk p95 | Son p50 | Son p95 |
|---|---|---|---|---|
| `capacity_history/weekly` | 74,49 | 103,89 | 19,33 | 20,20 |
| `capacity_history/session` | 0,09 | 0,17 | 0,03 | 0,04 |
| `week_breakdown/previous` | 4,63 | 7,27 | 3,65 | 3,93 |
| `week_breakdown/average` | 12,92 | 18,99 | 9,36 | 9,90 |
| `week_breakdown/open` | 0,58 | 1,14 | 0,43 | 0,48 |

"İlk" sütunu kalabalık bir koşudandır (aynı anda derleme çalışıyordu); oran yine de değişikliğin etkisini gösterir.
