# Adım 18h — Listeler ve ayrıntılar

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18e | 1–2 oturum | ⬜ |

## Amaç

Oturumlar ve Projeler sayfalarında bir listeden doğal olarak beklenenleri yerine koymak: özet, sıralama, satır eylemleri ve elde olup gösterilmeyen ayrıntılar. Projeler sayfasını Oturumlar'ın düzeyine getirmek.

## Kullanıcıyla kararlaştırılanlar

- (2026-11-22) Bu tema yapılır (bkz. 18e, dizinin kapsamı).
- (2026-11-24) Önerilen kararlar 1, 3, 4, 5, 6 ve 8 yazıldığı gibi onaylandı:
  - özet satırı;
  - oturum ve proje eylemleri;
  - token kırılımı;
  - aramada dal;
  - canlı işaret.
- (2026-11-24) **Sıralama (karar 2):** başlıktan sıralanır, `dir=asc` eklenir.
  - Oturum listesinin zaman sütunu son etkinliği gösterir; varsayılan sıralamanın başlığı budur.
  - Başlangıç ipucunda ve ayrıntıda kalır.
  - "Başlangıç" sıralaması kalkar, yerine "Süre" gelir.
  - Sıralanabilir başlıklar: zaman, süre, maliyet, token, etki.
- (2026-11-24) **Proje ayrıntısında kapsam (karar 7):** sayfanın üstünde tek bir aralık seçici vardır; "Tüm zamanlar" da seçeneklerden biridir.
  - Seçiciyi izleyenler: başlık, model karışımı, en pahalı oturumlar ve liste.
  - 8 haftalık çubuklar sabit kalır.
  - Listeden açılınca listenin aralığı taşınır. Varsayılan 30 gündür.
- (2026-11-24) **Proje seçici (karar 9):** aranabilir ARIA 1.2 combobox.
  - Geçici olmayan bütün projeleri listeler; ad ve yolda aranır.
  - Kararlar ADR-078'de.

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
