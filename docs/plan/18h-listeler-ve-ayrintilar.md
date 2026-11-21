# Adım 18h — Listeler ve ayrıntılar

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18e | 1–2 oturum | ⬜ |

## Amaç

Oturumlar ve Projeler sayfalarında bir listeden doğal olarak beklenenleri yerine koymak: özet, sıralama, satır eylemleri ve elde olup gösterilmeyen ayrıntılar. Projeler sayfasını Oturumlar'ın düzeyine getirmek.

## Kullanıcıyla kararlaştırılanlar (2026-11-22)

- Bu tema yapılır (bkz. 18e, dizinin kapsamı).

## Önerilen kararlar (kullanıcı onayı bekliyor)

1. **Özet satırı:** listenin üstünde "128 oturum · $412,30 · 96,4 Mn token", filtrelenmiş kümenin tamamı için (yüklenen sayfalar için değil). Değerler ayrı bir toplam sorgusundan gelir.
2. **Sıralama sütun başlığından:** başlığa tıklamak sıralar, yeniden tıklamak yönü çevirir. Açılır liste kalkar; dar düzende kalır. URL'ye `dir=asc` eklenir.
3. **Oturum eylemleri (ayrıntı sayfasında):** oturum kimliğini kopyala, `claude --resume <kimlik>` komutunu kopyala. Liste satırında eylem yoktur (satır yüksekliği ve klavye modeli korunur).
4. **Proje eylemleri:** proje ayrıntısında "Klasörü aç" ve "Yolu kopyala". Klasör, oturumdaki gibi yalnızca arka uçtan ve veritabanındaki yolla açılır.
5. **Token kırılımı:** oturum ve proje ayrıntısında dört satır (girdi, çıktı, cache okuma, cache yazma), Genel Bakış'taki gibi. Listede tek sayı kalır; ipucunda kırılım.
6. **Git dalı:** arama dalı da tarar; oturum listesinde dal filtresi yoktur (önce aramanın yetip yetmediği görülür).
7. **Proje ayrıntısında kapsam:** başlık okumaları sayfadaki aralık seçiciyi izler; "tüm zamanlar" bir aralık seçeneğidir. Bugün başlık tüm zamanları, alttaki liste son 30 günü gösteriyor.
8. **Canlı işaret:** proje listesinde, çalışan oturumu olan projede nokta.
9. **Proje seçici:** 200 proje sınırı kalkar; seçici aranabilir olur (ADR-068'de yerel `<select>` seçilmişti, bu onu değiştirir).

## Önce oku

- `docs/plan/16-oturumlar-ve-projeler.md` devir notu (16a, 16b, bilinen sınırlar)
- `docs/decisions.md`: ADR-068, ADR-069, ADR-070 (dışa aktarma biçimi)
- `crates/tokenradar-core/src/queries/{sessions,projects}.rs`, `export.rs`
- `app/src/lib/components/VirtualList.svelte`

## Kapsam

- **Oturum listesi:** özet satırı, sütun başlığından sıralama, "listenin sonu" bilgisi, aramada dal, özel aralıkta ters tarih uyarısı.
- **Oturum ayrıntısı:**
  - Başlıkta başlangıç ve bitiş zamanı; oturum kimliği ve kopyalama eylemleri.
  - Token kırılımı; model başına maliyet ve token tablosu.
  - Alt ajanlarda sıralama (maliyete göre) ve zaman.
  - Klasör ve efor değerlerinde ilk ve son görülme.
- **Proje listesi:** özet satırı, sıralama, dışa aktarma düğmesi, canlı işaret, gizli proje sayısının her sayfada doğru olması.
- **Proje ayrıntısı:** kapsam uyumu, klasörü açma ve yolu kopyalama, token kırılımı, model karışımında token.
- **Proje seçici** (önerilen karar 9).
- **Çekirdek:** toplam sorguları (`session_totals`, `project_totals`), artan sıralama, dalda arama, model başına oturum toplamları, `open_project_dir` komutu, proje dışa aktarması (`export` türü `projects`).

## Kapsam dışı

- Çoklu seçim, karşılaştırma, sütun seçici, kayıtlı görünümler.
- Proje adını değiştirme ya da projeleri birleştirme.
- Dal ya da efor kırılım grafikleri.
- Konuşma içeriğinde arama: yapılmaz (pazarlık konusu değil).

## Görevler

- [ ] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [ ] Çekirdek: toplam sorguları, sıralama yönü, dalda arama; testler ve benchmark.
- [ ] Çekirdek: model başına oturum toplamları; proje dışa aktarması; `open_project_dir`.
- [ ] Oturum listesi: özet, başlıktan sıralama, liste sonu.
- [ ] Oturum ayrıntısı: zamanlar, kimlik ve kopyalama, token ve model tabloları, alt ajanlar.
- [ ] Proje listesi: özet, sıralama, dışa aktarma, canlı işaret.
- [ ] Proje ayrıntısı: kapsam, eylemler, token kırılımı.
- [ ] Proje seçici.
- [ ] Ölçüm: filtre yanıtı ≤ 150 ms, 10.000 satırda kaydırma (`docs/perf/`).
- [ ] Galeri, testler, `design-language.md`.

## Teknik notlar ve tuzaklar

- Toplam sorgusu liste sorgusuyla aynı filtreyi paylaşmalı (tek `WHERE` kurucu); ayrı yazılırsa sayılar ayrışır.
- Oturumlar ve Projeler'in veriyle boyanması sınıra yakın (17b: en kötü 94,8 ve 91,4 ms; bütçe 100). Toplam sorgusu ilk boyamayı beklemeden, ayrı gelir.
- Sıralanabilir başlıklar ARIA grid'de `aria-sort` taşır; `VirtualList` başlık satırı odak alabilmeli.
- Panoya yazma WebView'da izin gerektirmez (`navigator.clipboard.writeText`, kullanıcı hareketiyle); Tauri eklentisi eklenmez.
- `claude --resume` komutu yalnızca kimliği içerir; klasör bilgisi eklenmez (komut doğru klasörde çalıştırılmalıdır, ipucu bunu söyler).
- Efor ve klasör bilgisi yalnızca şema v4'ten sonra okunan oturumlarda vardır; eski oturumda alanlar boş durum gösterir.
- Dışa aktarma biçimi ADR-070'e uyar (BOM, CRLF, TR `;`, formül koruması, yolları gizleme seçeneği).

## Kabul kriterleri

- [ ] Özet satırındaki toplamlar, aynı filtrenin dışa aktarılan dosyasındaki toplamlarla eşleşir.
- [ ] Her sıralanabilir sütun başlıktan iki yönde sıralanır; URL durumu taşır.
- [ ] Oturum kimliği ve devam komutu ayrıntı sayfasından kopyalanır.
- [ ] Proje ayrıntısındaki başlık ve liste aynı aralığı gösterir.
- [ ] Projeler dışa aktarılabilir; proje klasörü açılabilir.
- [ ] Filtre yanıtı ve kaydırma bütçede.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core   # list_sessions, list_projects, toplamlar
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only sessions,projects
```

## Devir notu

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_
