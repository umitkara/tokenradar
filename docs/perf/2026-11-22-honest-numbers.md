# Adım 18f — Dürüst sayılar ve tazelik: paket boyutu

**Tarih:** 2026-11-22 · **Dal:** `step/18f-honest-numbers` · **Karar:** ADR-076

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| İlk yükleme: giriş + en ağır analiz sayfası (gzip JS) | **93,5 KB** (Pencereler; adımın başında 89,4 KB) | ≤ 100 KB | ✅ |
| Ana pencere toplam JS (gzip, tüm tembel sayfalar) | **185,5 KB** (önce 182,6 KB) | ≤ 240 KB | ✅ |
| `panel.html` JS (gzip) | **46,4 KB** (önce 46,6 KB) | ≤ 60 KB | ✅ |

## Yöntem

- `pnpm -C app build; node scripts/check-bundle-size.mjs`.
- Açılış ve rota geçişi ölçülmedi. Adım sorgu yolunu değiştirmedi; yalnızca on iki görünüme bir zaman damgası alanı (`generated_at`) ekledi. Sayfaların yükleme düzeni de aynı kaldı: ortak `createLive` yardımcısı, sayfalardaki kopya kodun yerini aldı.

## Notlar

- İlk yüklemedeki 4,1 KB'lık artış yeni ortak parçalardan (`live.svelte.ts`, `Freshness`, `LoadError`, `Stale`, `basis.ts`) ve yeni metinlerden gelir. Parçalar tek tek ölçülmedi.
- İlk yüklemede 6,5 KB pay kaldı. 18g–18j'de Pencereler sayfasına eklenen her şey bu sınıra karşı ölçülmelidir.
