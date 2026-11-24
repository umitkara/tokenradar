# Adım 18h — Listeler ve ayrıntılar

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18e | 1–2 oturum | ✅ (2026-11-24) |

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
- (2026-11-24, adımın sonunda) Uygulamada seçilenler onaylandı; ADR-078 kabul edildi.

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

- [x] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [x] Çekirdek: toplam sorguları, sıralama yönü, dalda arama; testler ve benchmark.
- [x] Çekirdek: model başına oturum toplamları; proje dışa aktarması; `open_project_dir`.
- [x] Oturum listesi: özet, başlıktan sıralama, liste sonu.
- [x] Oturum ayrıntısı: zamanlar, kimlik ve kopyalama, token ve model tabloları, alt ajanlar.
- [x] Proje listesi: özet, sıralama, dışa aktarma, canlı işaret.
- [x] Proje ayrıntısı: kapsam, eylemler, token kırılımı.
- [x] Proje seçici.
- [x] Ölçüm: filtre yanıtı ≤ 150 ms, 10.000 satırda kaydırma (`docs/perf/`).
- [x] Galeri, testler, `design-language.md`.

## Teknik notlar ve tuzaklar

- Toplam sorgusu liste sorgusuyla aynı filtreyi paylaşmalı (tek `WHERE` kurucu); ayrı yazılırsa sayılar ayrışır.
- Oturumlar ve Projeler'in veriyle boyanması sınıra yakın (17b: en kötü 94,8 ve 91,4 ms; bütçe 100). Toplam sorgusu ilk boyamayı beklemeden, ayrı gelir.
- Sıralanabilir başlıklar ARIA grid'de `aria-sort` taşır; `VirtualList` başlık satırı odak alabilmeli.
- Panoya yazma WebView'da izin gerektirmez (`navigator.clipboard.writeText`, kullanıcı hareketiyle); Tauri eklentisi eklenmez.
- `claude --resume` komutu yalnızca kimliği içerir; klasör bilgisi eklenmez (komut doğru klasörde çalıştırılmalıdır, ipucu bunu söyler).
- Efor ve klasör bilgisi yalnızca şema v4'ten sonra okunan oturumlarda vardır; eski oturumda alanlar boş durum gösterir.
- Dışa aktarma biçimi ADR-070'e uyar (BOM, CRLF, TR `;`, formül koruması, yolları gizleme seçeneği).

## Kabul kriterleri

- [x] Özet satırındaki toplamlar, aynı filtrenin dışa aktarılan dosyasındaki toplamlarla eşleşir.
- [x] Her sıralanabilir sütun başlıktan iki yönde sıralanır; URL durumu taşır.
- [x] Oturum kimliği ve devam komutu ayrıntı sayfasından kopyalanır.
- [x] Proje ayrıntısındaki başlık ve liste aynı aralığı gösterir.
- [x] Projeler dışa aktarılabilir; proje klasörü açılabilir.
- [x] Filtre yanıtı ve kaydırma bütçede.

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core   # list_sessions, list_projects, toplamlar
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only sessions,projects
```

## Devir notu

**Yapılanlar** (2026-11-24)

- **Çekirdek:**
  - `session_totals` ve `project_totals` liste sorgusuyla aynı `WHERE` kurucusunu paylaşır. Gizli proje sayısı artık toplamda; her sayfada ve ağaçta aynı.
  - `SortDir` (azalan/artan) ve iki yönde keyset sayfalama: `SessionOrder`, `ProjectOrder`. "Başlangıç" sıralaması yerine "Süre" geldi. Etkide payı olmayanlar her iki yönde de sonda.
  - Arama git dalını da tarar.
  - Oturum ayrıntısında `by_model` (maliyet ve token), alt ajan zamanları, efor ve klasörlerin ilk ve son görülmesi.
  - `get_project` bir aralık alır; 8 haftalık çubuklar aralıktan bağımsız. Proje satırında `live`.
  - `project_choices`, `project_dir` ve `open_project_dir` komutu (yol yalnızca veritabanından).
  - Proje dışa aktarması (`ExportRequest::Projects`); `export` artık `ExportOptions` alıyor.
- **Arayüz:**
  - Yeni bileşenler: `SortHeader`, `ListSummary`, `CopyButton`, `TokenBreakdown`, `RangePicker`, `ProjectPicker` (ARIA 1.2 combobox).
  - `VirtualList` başlıktan gelen tuşları satırlara uygulamaz.
  - Oturum listesi: özet, başlıktan sıralama, son etkinlik sütunu, liste sonu, ters tarih notu, token ipucu.
  - Oturum ayrıntısı: zamanlar, kimlik ve devam komutu kopyalama, token ve model kartları, alt ajan zamanları.
  - Proje listesi: özet, sıralama, dışa aktarma, canlı nokta, aralık ayrıntıya taşınır.
  - Proje ayrıntısı: tek aralık seçici, "Klasörü aç", "Yolu kopyala", token kartı.
- **Testler:**
  - Rust `queries/tests/lists.rs` (8 test): toplamlar listeye ve dışa aktarmaya eşit, iki yönde sayfalama, ayrıntı alanları, aralık.
  - vitest 297: `picker.test.ts`, `nextSort`/`toOrder`/`detailQuery`.
- **Galeri:** toplam, seçici ve canlı nokta demoları. `by_model` tokenleri oturum toplamıyla tutarlı.
- **Belgeler:** `design-language.md` (liste özeti, sıralanabilir başlık, liste sonu, proje seçici, oturum ayrıntısı, proje ayrıntısının aralığı), ADR-078, `docs/perf/2026-11-24-lists.md`.

**Doğrulama**

- `pnpm check:all` temiz. `cargo test --workspace` geçti: core 648, app 109, CLI 29, i18n 16. Clippy temiz.
- `cargo bench -p tokenradar-core --bench queries`: bütün sorgular 50 ms p95 içinde.
  - `list_sessions` 31,1 ms, `list_projects` 32,2 ms, `session_totals` 23,2 ms, `project_totals` 33,3 ms, `project_choices` 0,86 ms.
  - Aynı oturumda taban (`c214a4a`) ile karşılaştırıldı.
- Paket: ilk yükleme 98,2 / 100 KB (önce 97,2), toplam 200,6 / 240 KB.
- Galeri ekran görüntüleri incelendi: EN/TR, açık/koyu, 900 ve 1180 px, açık seçici, proje ayrıntısı. Combobox klavye ve ARIA durumu CDP ile denendi.
- **Uygulamada uçtan uca** (release derlemesi, sentetik yıl, WebView2; kurulu uygulamayı kullanıcı kapattı):
  - Filtre yanıtı: medyan Oturumlar 43 ms, Projeler 40 ms; en kötü 61 ms (bütçe 150).
  - Başlıktan sıralama: en kötü 56 ms.
  - Veriyle boyama: Oturumlar en kötü 62 ms, Projeler en kötü 44 ms (bütçe 100).
  - Kaydırma: kare p95 18,0 ms, en kötü 24 ms; 1,5 kareyi aşan kare yok.
- `audit-layout.mjs main`, `--only session` ve `--only project` ile ayrı koşuldu; plandaki virgüllü yazım hiçbir durumla eşleşmiyor.
  - Projeler'de 26 px'lik bir yerleşim kayması buldu ve düzeltildi (sapmalara bakın).
  - Kalan bulgular tasarım gereği: kısaltmalar ve seçicinin `▾` işareti.

**Sapmalar**

- **Proje satırı token taşımıyor.** İlk ölçümde `list_projects` %28 yavaşlamıştı (30,3 → 38,9 ms); nedeni satırlara eklenen token toplamlarıydı. Liste onları göstermediği için `ProjectRow.tokens` `Option` oldu. Ayrıntı, dışa aktarma ve özet okur.
- **Kaydırma ölçümü bir kare süresi değil.** Ölçüm 16a'nın yöntemiyle yapıldı (başsız Edge, boyama hariç), tabanla aynı çıktı. Gerçek kare süresi ölçülmedi.
- **Proje ayrıntısının yerleşimi:** en pahalı oturumlar üçüncü sütun yerine tam genişlikte. Başlıklar sığmıyordu.
- **TR sözlük:** projelerdeki "Son aktivite" sözlüğe uyarak "Son etkinlik" oldu.
- **Gizli proje notu özet satırına taşındı.** Gizli sayısı toplam sorgusuna geçince, ayrı satırdaki not satırlardan sonra geliyor ve listeyi 26 px itiyordu (layout denetimi). Artık özet satırının son parçası; liste boşken tam cümle ayrı satırda kalır.

**Açık konular**

- `audit-layout.mjs`'in `--only` seçeneği tek bir metin alır. Planlardaki virgüllü komutlar ya düzeltilmeli ya da betik virgülü ayıracak hale getirilmeli (küçük bir araç işi).
- Ölçüm kopyaları kurulu sürümün gerçek `~/.claude`'unu ikinci hesap olarak okuyor. Sentetik ölçümlerde bunu kapatan bir ortam değişkeni ölçümleri temizler ve gizlilik riskini kaldırır.
- İlk yüklemede 1,8 KB pay kaldı.
- Daha önceden kalan iki konu:
  - galeride `gallery-sessions` Fluent anahtarı iki kez tanımlı;
  - ADR-077'nin 18g-b ekinde yinelenen maddeler var.
- Dar düzende (900 px) Oturumlar filtre satırı iki satıra iniyor. Bu tasarım gereği; "Dışa aktar…" ikinci satırda.

**Sonraki adıma notlar**

- 18j (görsel düzeltmeler) için:
  - `SortHeader` oku sütun boşluğunu kullanıyor; sütun boşluğu daralırsa ok bitişik sütuna değebilir.
  - Proje seçici açılır kutusu 320 px genişliğinde; pencerenin sağ kenarına yakın açılırsa taşma denetlenmeli.
