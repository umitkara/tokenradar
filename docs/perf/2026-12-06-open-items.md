# Açık işler taraması: panel açılışı ve oturum listesi

**Tarih:** 2026-12-06 · **Dal:** `chore/open-items-cleanup` · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Sonuç

| Ölçüm | Değer | Bütçe | |
|---|---|---|---|
| Panel açılışı, sıcak (sahte sahne, 10 koşu × 3 açılış) | medyan **42,4 ms** (33,6–53,3) | ≤ 50 ms | ✅ |
| Panel açılışı, soğuk | medyan 393,4 ms | ≤ 500 ms | ✅ |
| Panel açıkken bellek (tur medyanlarının en büyüğü) | 87,3 MB | ≤ 130 MB | ✅ |
| Panel, `warm_ttl + 10 s` | 11,9 MB | ≤ 30 MB | ✅ |
| `list_sessions/span_day`, p95 | 4,09 ms (önce 3,74) | ≤ 50 ms | ✅ |
| `list_sessions/slot_year`, p95 | 16,75 ms (önce 17,49) | ≤ 50 ms | ✅ |

## Panel: v0.2.0'daki aşım bugün yok

- v0.2.0 raporu sıcak açılışı 56,2 ms ölçmüştü (3 koşu × 3 açılış). Tek açılışlar orada 45–89 ms arasında oynuyordu.
- Bu ölçüm aynı betikle ama daha çok örnekle yapıldı: `scripts/measure-panel.ps1 -Runs 10`, `spike` özelliğiyle ayrı derleme (`pnpm tauri build --no-bundle --features spike`, commit `1eb88d2`), sahte sahne. Kurulu uygulama ölçüm boyunca kapalıydı.
- 30 sıcak açılışın medyanı 42,4 ms. Yalnızca üç açılış 50 ms'i geçti (51,9, 52,4, 53,3).
- Kullanıcıyla kararlaştırılan kural gereği commit'ler ikiye bölünerek aranmadı: bisect yalnızca bugünkü değer bütçeyi aşarsa yapılacaktı. Az örnekle ve 6 ms'lik bir farkla yapılan bir bisect yanlış commit'i gösterebilirdi.
- v0.2.0'daki 56 ms'nin nedeni bilinmiyor. O günkü makine durumu ya da v0.2.0 ile bugün arasındaki bir değişiklik olabilir; v0.2.0 bu yöntemle yeniden ölçülmedi.
- Özet: `raw/2026-12-06-open-items-panel-summary.md`. Ham CSV ve günlükler depoya alınmadı.

## Oturum listesi

- `1eb88d2`: saat, gün ya da aralık süzgecinde liste, pencere paylarını ve etki temelini artık hesaplamıyor (ADR-079, ADR-083).
- `cargo bench -p tokenradar-core --bench queries -- "list_sessions/s"`, sentetik yıl veritabanı; önce ve sonra aynı oturumda. Fark iki yönde de gürültü içinde.
