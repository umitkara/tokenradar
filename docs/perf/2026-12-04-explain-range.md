# Adım 18m — Etkileşim dili ve "aralığı açıkla"

**Tarih:** 2026-12-04 · **Dal:** `step/18m-interaction-explain-range` · **Karar:** ADR-085 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| `explain_range` 3 saat, p95 | 7,39 ms | ≤ 50 ms | ✅ |
| `explain_range` 30 gün, p95 | 21,83 ms | ≤ 50 ms | ✅ |
| `list_sessions` gün bağımsız saat, bir yıl, p95 | 17,53 ms | ≤ 50 ms | ✅ |
| Diğer sorgular p95 (en yavaşı `list_sessions/duration_asc`) | ≤ 37,8 ms | ≤ 50 ms | ✅ |
| Ana pencere ilk yükleme, gzip JS | 97,1 KB | ≤ 100 KB | ✅ (pay 2,9 KB) |
| Aynısı, panel ilk yüklemede (ilk deneme) | 98,5 KB | ≤ 100 KB | ✅, pay 1,5 KB → tembel yükleme |
| Ana pencere toplam, gzip JS | 238,1 KB | ≤ 240 KB | ✅ (pay 1,9 KB) |

18l-b'de ilk yükleme 94,2 KB, toplam 230,2 KB idi.

## Yöntem

- **Sorgular:** `cargo bench -p tokenradar-core --bench queries`, sentetik bir yıllık veritabanı (benchmark'ın kendi üreteci).
  - `explain_range/3h`: iki gün önce başlayan 3 saatlik aralık. Her limitin uç okumaları ve farkı, maliyet, en pahalı 5 oturum, önceki hafta.
  - `explain_range/30d`: son 30 gün. Aralık birkaç haftalık reset'i geçer, fark pencere başına toplanır.
  - `list_sessions/hour_year`: bir yıl boyunca her günün 14:00 saati (`slot`, hafta günü olmadan).
- **Paket:** `pnpm -C app build; node scripts/check-bundle-size.mjs`.
  - Seçim kodu (`select.ts`) grafik parçasındadır; grafik zaten tembeldi.
  - Açıklama paneli (`ExplainPanel`) ilk seçimde yüklenir. `ExplainSlot` boşken yalnızca ipucu satırını, yüklenirken aynı yükseklikte iskeleti gösterir; bu yüzden tembel yükleme düzeni kaydırmaz.

## Paket payı daraldı

- İlk yüklemede 2,9 KB, toplamda 1,9 KB pay kaldı.
  - İlk yükleme girişi, Türkçe dil parçasını ve Genel Bakış'ı sayar. Oradaki artışı yeni metinler ile Genel Bakış'ın seçim ve bağlantı kodu getirdi.
  - Toplama `HourBars` ve `WeekCycles`'ın okuma ve klavye kodu da eklendi.
  - Kalem kalem ölçülmedi.
- Sonraki adımda ilk yüklemeye kod ekleyen her değişiklik ölçülmeli. Aday tasarruf: Genel Bakış'ın alt kartlarını tembel yüklemek.

## Düzen denetimi

- `node scripts/audit-layout.mjs main --only overview`, `--only windows`, `--only patterns`.
  - Sentetik veritabanı: `gen_synthetic --end-now --no-five-hour`.
  - Kopyanın `config.toml` dosyasında `[general] claude_config_dir` üretecin yazdığı yolla birebir aynı. Yol farklı yazılırsa (`/` ve `\` karışık) uygulama ikinci, boş bir birincil hesap açar ve sayfalar boş görünür.
  - `USERPROFILE` boş bir dizine çevrildi; veritabanında gerçek kaynak dosya yok.
  - TR ve EN, iki tema, üç boyut (12 birleşim).
- **Genel Bakış:** 0 bulgu, 0 kayma.
- **Pencereler** (liste, haftalar, iki çekmece): 0 bulgu, 0 kayma.
- **Örüntüler:**
  - İlk koşuda bir çakışma çıktı: gün içi dağılımın yeni ölçek etiketi (G3) göstergeye biniyordu. Düzeltildi; ikinci koşuda bulgu yok.
  - Model karışımı kartında bir kayma kalıyor (skor 0,0135). `main`'de de var (18i'de kaydedilmişti); bu adımın değişikliği değil.

## Elle denetim (galeri, Playwright)

- Sürükleme 5 dakikalık dilimlere oturur. 4 px'ten kısa hareket tıklamadır: tempo çizgisi ve 7 günlük bant pencereyi açar, seçim değişmez.
- Klavye: End, Shift+← ×3, Enter 3 saatlik aralığı açıklar; Esc ipucuna döner. Canlı bölge yalnızca ilk satırı okur.
- Türkçe metinler 1280 px'te ve çekmecede taşmaz.
