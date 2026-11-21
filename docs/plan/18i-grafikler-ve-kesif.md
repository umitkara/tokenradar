# Adım 18i — Grafikler ve keşif

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18g | 1–2 oturum | ⬜ |

## Amaç

Grafikleri yalnızca bakılan şeyler olmaktan çıkarıp ayrıntıya inilen yüzeyler yapmak: ısı haritasından oturumlara, bir pencereden komşusuna, bir sekmeden o sekmenin dosyasına.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Bu tema yapılır (bkz. 18e, dizinin kapsamı).
- Genel Bakış grafiğinin aralık seçicisi 18g'de gelir (tempo ile birlikte); bu adım onun üstüne kurar.

## Önerilen kararlar (kullanıcı onayı bekliyor)

1. **Kapsamlı limit serisi:** Genel Bakış grafiğinde kapsamlı haftalık limit (ör. Fable) açıklamadan açılıp kapatılabilen üçüncü bir çizgi; varsayılan kapalı.
2. **Isı haritası hücreleri:** ok tuşlarıyla gezilir; Enter ya da tıklama, o hafta günü ve saat dilimindeki oturumları açar. Oturum listesi bunun için bir "hafta günü + saat" filtresi kazanır ve filtre etiket olarak görünür (kaldırılabilir).
3. **Çekmecede gezinme:** aynı limitin önceki ve sonraki penceresine düğmeler ve `←` `→` kısayolları.
4. **"Bu tepeyi ne oluşturdu" cümlesi:** çekmecede tek satır, "En büyük pay: Refactor the indexer (≈%31), üç oturum toplamın ≈%67'si." Değerler arka uçtan; yalnızca atıf varsa.
5. **Dışa aktarma etkin sekmeyi izler:** "Haftalık döngüler" sekmesinde döngü satırları (gün dilimleri, projeler, kapsamlı tepeler) çıkar; "Liste"de bugünkü pencere satırları. İletişim kutusu neyin çıkacağını ve satır sayısını söyler.
6. **Dışa aktarma alanları:** pencere dosyasına `confidence`, `stale`, `hit_at`; günlük dosyaya `≈` haftalık puan. JSON bir zarf kazanır (aralık, üretim anı, sürüm).
7. **Tek pencere dışa aktarması:** çekmeceden, o pencerenin payları (oturum, proje, pay, maliyet).
8. **Listede limit filtresi:** Pencereler "Liste" sekmesinde limite göre süzme (`WindowFilter.limit` arka uçta hazır).

## Önce oku

- `docs/plan/18g-haftalik-odak.md` devir notu (grafik aralık seçici)
- `docs/plan/17-pencereler-oruntuler-v0.2.md` devir notu (17a), `docs/plan/18d-duzen-denetimi.md` (çekmecede yükleme kayması)
- `docs/decisions.md`: ADR-066, ADR-067, ADR-070
- `docs/design-language.md`: zaman grafiği, ısı haritası, katkı grafiği
- `app/src/lib/chart/`, `app/src/pages/main/patterns/HeatGrid.svelte`, `windows/WindowDrawer.svelte`

## Kapsam

- **Genel Bakış grafiği:** kapsamlı limit serisi; noktaya tıklayınca o anın penceresi (18e'deki bant bağlantısının devamı).
- **Isı haritası:** klavye erişimi, hücreden oturumlara inme; okuma satırı odakla da güncellenir.
- **Gün içi dağılım ve model karışımı:** haftaya tıklayınca o haftanın penceresi; model karışımında pay yerine mutlak maliyet görünümü (anahtar).
- **Pencere çekmecesi:** önceki/sonraki, tepe cümlesi, tek pencere dışa aktarması; 18d'den kalan yükleme kayması.
- **Dışa aktarma:** sekmeyi izleme, yeni alanlar, JSON zarfı.
- **Pencereler listesi:** limit filtresi.
- **Çekirdek:** oturum filtresinde hafta günü ve saat; komşu pencere kimlikleri; tepe cümlesinin alanları; döngü dışa aktarması.

## Kapsam dışı

- Grafikte yakınlaştırma ve kaydırma (uPlot `drag`): aralık seçici yeterli sayılır.
- PDF ya da görüntü dışa aktarma.
- İki haftayı seçip yan yana karşılaştırma (tempo görünümü bunu karşılar).
- Görsel düzeltmeler: eksen etiketleri, hizalama, şerit (18j).

## Görevler

- [ ] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [ ] Çekirdek: oturum filtresinde hafta günü ve saat (yerel saat dilimi), testler.
- [ ] Çekirdek: `get_window`'da komşular ve tepe cümlesi alanları.
- [ ] Çekirdek: döngü dışa aktarması, yeni alanlar, JSON zarfı; `export.ftl`.
- [ ] Genel Bakış: kapsamlı seri ve açıklama anahtarı.
- [ ] Isı haritası: odaklanabilir hücreler, gezinme, bağlantı.
- [ ] Oturum listesi: hafta günü ve saat filtresi etiketi.
- [ ] Çekmece: gezinme, cümle, dışa aktarma, yükleme kayması.
- [ ] Model karışımı: mutlak görünüm; haftaya tıklama.
- [ ] Pencereler listesi: limit filtresi.
- [ ] Galeri, testler, `design-language.md`, ölçüm.

## Teknik notlar ve tuzaklar

- Isı haritası 168 hücredir; hepsini sekme sırasına koymak klavyeyi kilitler. Tek sekme durağı ve ok tuşlarıyla gezinme (grid deseni, `VirtualList`'teki gibi).
- Isı haritası yerel takvim saatiyle, haftalık döngüler sıfırlanmaya hizalı 24 saatlik dilimlerle çalışır; bir hücreden açılan oturum listesi hücrenin tanımını kullanmalı (aynı `LocalZone`).
- Oturumlar gece yarısını ve saat sınırını aşar; "o saatte etkin olan" ile "o saatte başlayan" farklı sonuç verir. Isı haritası `usage_5m` dilimlerinden toplandığı için filtre de "o dilimde kullanımı olan oturumlar" olmalı.
- Kategorik renk dört tanedir (`CONTRIB_SESSIONS = 4`); üçüncü grafik çizgisi yeni bir renk değil, var olan seri token'larından biri olmalı ve `tokens.test.ts` kontrast denetiminden geçmeli.
- Tepe cümlesi atıf yoksa ya da pencere tahminiyse gösterilmez; `≈` taşır.
- JSON zarfı biçim kırılmasıdır; `CHANGELOG`'da belirtilir.

## Kabul kriterleri

- [ ] Isı haritası yalnızca klavyeyle okunur ve bir hücreden oturumlara inilir; açılan listedeki toplam, hücrenin değeriyle eşleşir.
- [ ] Çekmecede önceki ve sonraki pencereye geçilir; içerik gelince düzen kaymaz.
- [ ] Her sekmenin dışa aktardığı dosya, ekranda görünen satırları içerir.
- [ ] Yeni grafik çizgisi iki temada kontrast denetiminden geçer.
- [ ] Sorgular p95 ≤ 50 ms; paket bütçesi geçer.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only windows,patterns,overview
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
