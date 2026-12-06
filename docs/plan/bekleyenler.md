# Zaman ya da veri bekleyenler

Devir notlarından ve ADR'lerden kalan, bugün yapılamayan işler (açık işler taraması, 2026-12-06). Her maddenin bir tetikleyicisi var: o gelince madde bir adımın ya da kısa bir oturumun işi olur. Kullanıcının elle denemesi gerekenler ayrı listede: [elle-kontrol-listesi.md](elle-kontrol-listesi.md).

| # | Ne | Neden bekliyor | Tetikleyici | Kaynak |
|---|---|---|---|---|
| 1 | Haftalık öngörü uyarısının ne zaman geldiği: 24 saatlik ufuk ve yüksek güven kuralı uyarıyı geç mi, erken mi veriyor | Hız yöntemi gerçek veride hızı ≈ 0,5× okuyor (ADR-062), 24 saatlik ufuk ters yönde etki ediyor; net etki ancak birkaç haftalık bildirimle görülür | 2026-11-20'den beri izleniyor; **2026-12-11'den sonra** (üç hafta) günlüklerdeki uyarı zamanları gerçek eşik geçişleriyle karşılaştırılır. Gerekirse ufuk kısalır ya da yeni ADR | ADR-062, ADR-063, 12t |
| 2 | Atıfta baş parçadan düşülen 0,5 puan (`ROUNDING_OFFSET`) ile ADR-060'ın yuvarlama füzyonu arasındaki çelişki | Deneysel sabit; doğruluğu birkaç haftalık atıf izinden (`attr_inspect --trace`) anlaşılır | 1 ile aynı zamanda, **2026-12-11'den sonra** ayrı bir adımda | ADR-064 |
| 3 | Limitin cache okumalarını ve 1 saatlik yazmaları fiyat tablosundan farklı sayıp saymadığı | Beşe yakın ölçülmüş haftayla öğrenilen çarpan tablodakinden güvenilir değil | **En az 10 ölçülmüş haftalık pencere**: ölçüm 2026-11-05'te başladı, kabaca **2027-01-14**. Sonuç ADR-061'i değiştirecekse yeni ADR; geçmiş atıflar yeniden hesaplanır | ADR-086, 18n |
| 4 | 5 saatlik limitin kapasite ve öngörü davranışı | Kullanıcının hesabında 5 saatlik pencere yok (2026-11-05'ten beri); yalnızca sentetik veride görüldü | 5 saatlik penceresi olan bir hesap: Adım 19'un çoklu hesabı fırsat verebilir | ADR-041, 18n |
| 5 | Statusline `pr.*` alanları, PR bağlantısı ve oturum zinciri | Kayıt biçimleri hiç gözlenmedi | PR açılan bir Claude Code oturumu. O zaman yalnızca alan adları ve biçim okunur, içerik okunmaz | 12q, 18k |
| 6 | Uygulama kapalıyken statusline gecikmesindeki p95 aykırılığı (11 koşunun 3'ünde 59–65 ms, medyan bütçede) | Beklemiyor, ama ölçüm boyunca kurulu uygulamanın kapalı kalması gerekiyor | Kullanıcının uygun olduğu bir oturum: spool kuyruk okumasını kapatan bir A/B ölçümü | 12r |
| 7 | Nerd Font yardımcısının font ayrıştırıcısı `ttf-parser` bakılmıyor (RUSTSEC-2026-0192, bilinen açık yok); `deny.toml`'da istisna | Güvenli yükseltme yok; bakımı süren bir ayrıştırıcıya (ör. `read-fonts`) geçmek ayrı bir iş | Bir sonraki statusline ya da Nerd Font işine dokunan adım; ya da `ttf-parser` için bir güvenlik bildirimi çıkarsa hemen | 12o, `deny.toml` |

## Bu listeye alınmayanlar

- **Panel ile `/usage` yan yana karşılaştırması (12s):** yeni derleme kurulduğu için artık beklemiyor; elle kontrol listesine taşındı.
- **winget PR'ı ve yeni sürüm:** dışa dönük işler; ayrıca ve kullanıcı onayıyla yapılır.
- **Statusline diyaloglarının düzen denetimi (18d):** veri ya da zaman beklemiyor, bir arayüz adımının işi.
