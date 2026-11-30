# Adım 18l-a — Oturum hikâyesi ve proje etkinliği: çekirdek sorgular

**Tarih:** 2026-11-30 · **Dal:** `step/18l-session-story` · **Karar:** ADR-083 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| `get_session` (en pahalı oturum · son ayın en pahalısı), p95 | 0,44 · 0,85 ms (18k: 0,55) | ≤ 50 ms | ✅ |
| `project_activity` (tüm zamanlar, haftalık · 30 gün, günlük), p95 | 22,6 · 10,4 ms | ≤ 50 ms | ✅ |
| `project_branches` (tüm zamanlar · 30 gün), p95 | 10,7 · 6,0 ms | ≤ 50 ms | ✅ |
| `list_sessions` dal süzgeci (en yoğun proje, "Dal yok"), p95 | 22,1 ms | ≤ 50 ms | ✅ |
| `list_sessions` gün süzgeci (en yoğun proje, 30 gün içinde bir gün), p95 | 6,5 ms | ≤ 50 ms | ✅ |
| Bütün sorgular, p95 | en yükseği `get_project` 45,8 ms, ardından `list_sessions/duration_asc` 42,2 ms | ≤ 50 ms | ✅ |
| İlk uygulama: `get_session` | p95 36,8 ms; `usage_5m` hesapsız süzülünce tablo baştan sona taranıyordu | ≤ 50 ms | düzeltildi |

## Yöntem

- **Komut:** `cargo bench -p tokenradar-core --bench queries`. Her sorgu Criterion'dan önce 40 kez çalışır; p50 ve p95 bu koşulardandır.
- **Veri:** sentetik yıl veritabanı yeniden üretildi (`TR_SYNTH_DB`, yeni dosya). Nedeni, üreticinin artık büyüyen bağlam, compact olayları ve çeşitli dallar yazması.
  - Yeni alanlar rastgele sayı akışından çekilmez; olay zamanları ve maliyetler önceki veritabanıyla aynıdır.
  - Tek fark ana oturum olaylarının `cache_read` değeridir: rastgele değil, bağlam eğrisine göre yazılır.
- **Ortam:** kurulu TokenRadar arka planda açıktı.
- **Gürültü:** bu adımın kodu değişmeyen `get_project`, iki koşuda p95 36,4 ve 45,8 ms verdi; p50 ikisinde de ≈ 35 ms.
- **Criterion karşılaştırması:** "regressed" uyarıları eski veritabanıyla alınmış kayıtlı koşuya göredir. Anlamlı değildir.

## İlk uygulamadaki gerileme

- `get_session` ham olay kapsamını bulmak için ana oturumun istek sayısını `usage_5m`'den okur.
- İlk sürüm `WHERE session_id = ?` ile süzüyordu. Tablonun birincil anahtarı `account_id` ile başladığından SQLite zaman indeksi üzerinden bütün tabloyu taradı (`EXPLAIN QUERY PLAN`: `SCAN usage_5m USING INDEX ix_5m_acct_bucket`).
- Hesap koşulu eklenince plan birincil anahtar araması oldu ve p95 36,8 ms'den 0,44 ms'ye indi.

## Yeni sorgular (ikinci koşu, ms)

| Sorgu | p50 | p95 |
|---|---|---|
| `get_session` | 0,40 | 0,44 |
| `get_session/recent` | 0,70 | 0,85 |
| `project_activity/all` | 16,80 | 22,57 |
| `project_activity/month` | 8,30 | 10,38 |
| `project_branches/all` | 8,31 | 10,66 |
| `project_branches/month` | 4,64 | 5,96 |
| `list_sessions/branch_project` | 16,22 | 22,09 |
| `list_sessions/span_day` | 4,30 | 6,53 |

## Ölçülmeyenler

- **Paket ve boyama:** bu adımda arayüz değişmedi. 18l-b ölçer.
- **Gerçek veri:** 18l-b'de portable kopyayla.
