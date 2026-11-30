# Adım 18l-b — Oturum hikâyesi ve proje etkinliği: arayüz

**Tarih:** 2026-11-30 · **Dal:** `step/18l-session-story` · **Karar:** ADR-083, ADR-084 · **Makine:** referans makine (i5-13420H, 16 GB, %125 ölçek)

## Özet

| Ölçüt | Sonuç | Bütçe | |
|---|---|---|---|
| Ana pencere ilk yükleme (giriş + büyük dil parçası + en ağır açılış sayfası Genel Bakış), gzip JS | 94,2 KB | ≤ 100 KB | ✅ |
| Aynısı, dil ayrımı olmadan (ilk deneme) | 101,5 KB | ≤ 100 KB | aşım → ADR-084 |
| Ana pencere toplam, gzip JS | 230,2 KB | ≤ 240 KB | ✅ |
| Panel, gzip JS · CSS | 47,8 KB · 6,0 KB | ≤ 60 · 15 KB | ✅ |
| Sorgular p95 | çekirdek bu bölümde değişmedi; 18l-a ölçümleri geçerli (`2026-11-30-session-story-core.md`) | ≤ 50 ms | ✅ |

## Yöntem

- **Paket:** `pnpm -C app build; node scripts/check-bundle-size.mjs`.
  - İlk yükleme artık girişi, iki dil parçasından büyüğünü (Türkçe) ve açılış sayfasını sayar (ADR-084).
  - Oturum hikâyesi grafiği (`StoryChart`) ve etkinlik grafiği (`ActivityChart`) tembel parçalardır. İlk yüklemeye değil toplama girerler.
- **Panel:** +1,1 KB. Muhtemel nedeni Vite'ın dinamik içe aktarma yardımcısının ortak parçaya taşınması. Panel dil parçası kullanmaz.

## Neden dil parçası

- 18l-b'nin metinleri iki dilde birlikte ilk yüklemeyi 101,5 KB'ye çıkardı.
- Grafik kodu zaten tembeldi. Kalan büyük kalem iki dilin Fluent dosyalarıydı; kullanıcı aynı anda yalnızca birini görür.
- Ayrımdan sonra 94,2 KB: bütçe içinde ≈ 6 KB pay.

## Düzen denetimi

- `node scripts/audit-layout.mjs main --only session-detail` ve `--only project-detail`, sentetik veritabanıyla (`gen_synthetic --end-now --no-five-hour`), TR ve EN, iki tema, üç boyut.
- Oturum ayrıntısı: 12 birleşimde 0 bulgu, 0 kayma.
- Proje ayrıntısı: kayma yok. 900×600'de gömülü listede oturum başlıkları 3–16 px kırpılıyor; kısaltma tasarım gereğidir, tam metin `title` ipucundadır (`2026-11-24-lists.md`). Bu bölüm listenin sütunlarını süzgeçsiz durumda değiştirmedi. Yeni kartlarda bulgu yok.

## Elle denetim (taşınabilir kopya, CDP)

- Bir gün çubuğuna tıklama: URL `span=` alır, etiket çıkar, etki sütunu gizlenir, listenin özet satırı çubuğun ipucundaki toplamı verir.
- Bir dala tıklama: özet satırı tablo satırının oturum sayısı ve maliyetini verir; etki sütunu görünür kalır. "Dal yok" `branch=-` yazar ve aynı şekilde eşleşir.
- Dal tablosunun ve etkinlik açıklamasının toplamı başlıktaki maliyetle yuvarlama farkı içinde aynı (≤ 0,01 $).
- "Tümü" aralığında haftalık çubuklar ve not doğru; token ölçüsünde eksen "2B" biçiminde.
