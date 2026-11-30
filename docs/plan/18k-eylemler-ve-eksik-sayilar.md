# Adım 18k — Eylemler ve eksik sayılar

| Sürüm | Bağımlılık | Tahmini süre | Durum |
|---|---|---|---|
| v0.3 (19'dan önce) | 18j | 1–2 oturum | ⬜ |

## Amaç

Oturum ve proje sayfalarında elde olup gösterilmeyen sayıları yerine koymak ve eylemleri (klasör, terminal, oturuma devam) ayrıntı sayfasından listelere taşımak.

Bu adım, 18e–18j'nin devamı olan üç adımlık dizinin (18k–18m) ilkidir. Dizi yeni sayfa eklemez.

## Kullanıcıyla kararlaştırılanlar (2026-11-24)

Kullanıcı konuyu "grafikleri güzelleştirelim, etkileşimi artıralım, oturum ve projelerde daha çok bilgi gösterelim; böyle bir araçtan doğal olarak beklenip eksik olanları tamamlayalım" diye açtı. Aşağıdakiler o tartışmada sunuldu ve kullanıcı "hepsi uygun" diyerek onayladı; üç ayrıntıyı ayrıca seçti.

- **Dizinin kapsamı:** üç adım.
  - 18k: eylemler ve eksik sayılar.
  - 18l: oturum hikâyesi ve proje etkinliği.
  - 18m: etkileşim dili ve "aralığı açıkla".
- **Ayrı bir görsel tur yapılmaz.** 18j yeni onaylandı; grafikler dokunuldukları adımda iyileştirilir.
- **Başlatıcı iki eylemdir:**
  - "Terminalde aç" (klasörde) ve "Devam et" (`claude --resume`).
  - "Yeni oturum başlat" düğmesi yoktur.
  - Windows Terminal varsa o, yoksa varsayılan konsol kullanılır. Editör ya da terminal seçme matrisi yoktur.
  - Transcript'i silinmiş ya da çalışmakta olan oturumda "Devam et" kapalıdır.
  - Uygulamanın kullanıcının gördüğü bir süreç başlatması yeni bir ADR ister.
- **Satır eylemleri (seçildi):** sağ tık ve Shift+F10 bir menü açar; etkin ya da üzerine gelinen satırın sonundaki `⋯` düğmesi aynı menüyü açar.
- **"Süre" sütunu (seçildi):** etkin süreyi gösterir ve ona göre sıralanır. İlk ve son etkinlik arası ipucunda ve ayrıntı sayfasında kalır. Bu, 18h'deki "Süre" kararını değiştirir.
- **Eksik sayılar:**
  - etkin süre;
  - istek sayısı ve istek başına maliyet;
  - düşünme token'ı, web arama ve web fetch sayısı (web sayıları 2026-11-30'da çıkarıldı, aşağıda);
  - projede ilk görülme, etkin gün sayısı, oturum başına ortalama.
- **Yapılmayacaklar:**
  - Eklenen ve silinen satır sayısı ile API süresi: yalnızca statusline'dan gelir, kapsama kısmi olur.
  - Araç kullanım kırılımı: içerik bloklarını okumayı gerektirir.
  - PR bağlantısı ve oturum zinciri: kayıt biçimleri gözlenmedi.
  - Çoklu seçim, sütun seçici, etiket ve not.
  - Proje başına bütçe uyarısı: maliyet API karşılığıdır, gerçek para değildir.
- **Worktree'leri ana depoya bağlama kapsam dışıdır (seçildi).** Gerçek veritabanındaki salt-okunur sayım parçalanma göstermedi: `.claude\worktrees\` altındaki projelerin hiçbirinde ana oturum yoktu, hepsi alt ajan worktree'siydi ve maliyetteki payları ihmal edilebilir düzeydeydi. Ana oturumlar worktree'lerde açılmaya başlarsa yeniden bakılır.

## Adım başında kararlaştırılanlar (2026-11-30)

Aşağıdaki on bir öneri adımın başında kullanıcıya soruldu. Kullanıcı 1'i ve 2, 4–11'i olduğu gibi kabul etti. 3'teki web sayılarını ise salt-okunur veri denetiminden sonra çıkardı (ADR-081):

- Transcript'lerde `server_tool_use` her yanıtta var, ama değeri hep 0.
- Oysa onlarca transcript'te `WebSearch` ve `WebFetch` araçları kullanılmış.
- Claude Code bu araçları ana kaydın sayacına yansıtmıyor. "0 arama" yazmak, ölçüm gibi görünen yanlış bir sayı olurdu.

1. **Etkin sürenin tanımı:** oturum ağacında (alt ajanlar dahil) kullanım olan farklı 5 dakikalık dilimlerin sayısı × 5 dk.
   - Kalıcı `usage_5m` tablosundan gelir; ham olayları silinmiş eski oturumlarda da vardır.
   - `≈` taşımaz: bir tahmin değil, tanımlı bir sayımdır. Değerler 5 dakikanın katıdır; ipucu tanımı söyler.
   - Aralık filtresi açıkken maliyet ve token gibi yalnızca aralığı sayar.
2. **İstek sayısı:** `usage_5m.events` toplamı.
   - Ayrıntıda başlık okuması ve model tablosunda sütun; "istek başına maliyet" yalnızca ayrıntıda.
   - Listede ayrı sütun olmaz; token ipucuna eklenir.
3. **Düşünme sayısı:** yalnızca ham olaylar durdukça gösterilir (varsayılan 90 gün).
   - Düşünme, token kartında çıktının alt kalemidir ("Çıktının içinde düşünme").
   - ~~Web arama ve web fetch ayrı iki satırdır.~~ Çıkarıldı (kullanıcı kararı, yukarıda).
   - Ham olayları kısmen ya da tamamen silinmiş oturumda değer `–` yazar ve ipucu nedenini söyler.
   - `usage_5m`'ye yeni sütun eklenmez (şema değişmez).
4. **Proje okumaları:**
   - "Etkin gün" (aralıkta kullanım olan yerel gün sayısı) ve "Oturum başına" (aralıktaki maliyet ÷ oturum) başlıktaki okumalara eklenir.
   - "İlk görülme" tüm zamanlar içindir; yolun altındaki açıklama satırında durur.
5. **Terminal çözümü:**
   - Sıra: `wt.exe` → yoksa yeni konsol penceresinde `cmd.exe`.
   - "Terminalde aç": `wt.exe -d <klasör>` (varsayılan profil).
   - "Devam et": `claude` çalıştırılabilir dosyası PATH ve PATHEXT ile bizim tarafımızdan çözülür. `.exe` ise doğrudan, `.cmd` ise `cmd /C` ile terminalin komutu olarak verilir. Bulunamazsa eylem hata satırı gösterir ve komutu kopyalamayı önerir.
   - Ayar eklenmez; terminal seçimi otomatiktir.
6. **Devam klasörü:** oturumun ilk klasörü (`session_attrs` içindeki en eski `cwd`), yoksa proje yolu. Claude Code oturumu başladığı klasörün proje dizininde arar.
7. **Güvenlik kuralı (ADR-068'in devamı):**
   - Ön yüz yol ya da komut göndermez; komutlar yalnızca oturum ya da proje kimliği alır.
   - Yol ve oturum kimliği veritabanından okunur. Kimlik `[A-Za-z0-9-]` dışında karakter taşıyorsa reddedilir.
   - Argümanlar dizi olarak geçer; kabuk dizgisi kurulmaz.
   - Çalışan oturum ve silinmiş transcript denetimi çekirdekte yeniden yapılır; kapalı düğmeye güvenilmez.
8. **Menü öğeleri (`RowMenu`):**
   - Oturum: Aç · Devam et · Terminalde aç · Klasörü aç · Kimliği kopyala · Devam komutunu kopyala · Projeyi aç.
   - Proje: Aç · Terminalde aç · Klasörü aç · Yolu kopyala · Oturumlarını listele.
   - ARIA `menu`: oklar, Home/End, Enter, Esc. Menü kapanınca odak satıra döner.
9. **Ayrıntı sayfalarında eylem satırı:** eylemler başlığın altında tek satırda toplanır. "Devam et" düğme görünümündedir, ötekiler metin düğmesidir.
10. **"Devam komutunu kopyala" değişmez:** yalnızca kimliği taşır. Klasörü eklemek kabuğa göre farklı tırnaklama ister; klasör sorununu "Devam et" çözer.
11. **Dışa aktarma:** oturum dosyasına `active_ms` ve `requests`, proje dosyasına `active_days` eklenir. CSV'de sütunlar sona eklenir; JSON biçim sürümü artmaz.

## Önce oku

- `docs/plan/18h-listeler-ve-ayrintilar.md` ve `docs/plan/18j-gorsel-duzeltmeler.md` devir notları
- `docs/decisions.md`: ADR-020 (ham olay saklama), ADR-026 (advisor olayları), ADR-068 (klasör beyaz listesi), ADR-074 (üst katman), ADR-078
- `docs/design-language.md`: oturum listesi, oturum ayrıntısı, proje ayrıntısı
- `docs/performance-budget.md`
- `app/src-tauri/src/ipc.rs` (`open_session_dir`, `open_project_dir`)
- `crates/tokenradar-core/src/queries/{sessions,projects}.rs`, `export.rs`
- `crates/tokenradar-core/src/statusline/shell.rs` (kabuk çözümü örneği)
- `app/src/lib/components/VirtualList.svelte`

## Kapsam

- **Çekirdek:**
  - Etkin süre: liste satırı, ayrıntı, `Duration` sıralaması.
  - İstek sayısı: ağaç toplamı ve model başına.
  - Düşünme toplamı, saklama sınırı bilgisiyle (web sayıları çıkarıldı, ADR-081).
  - Proje: ilk görülme, etkin gün.
  - Dışa aktarma alanları.
  - Terminal ve devam komutlarının argümanlarını kuran saf işlevler (birim testli).
- **Uygulama kabuğu (Tauri):** `open_terminal` (oturum ya da proje) ve `resume_session` komutları; terminal ve `claude` çözümü; süreç başlatma.
- **Arayüz:**
  - `RowMenu`, `⋯` düğmesi, sağ tık, Shift+F10 (oturum ve proje listeleri, proje ağacı).
  - Ayrıntı sayfalarında eylem satırı.
  - Yeni okumalar; token kartında düşünme satırı; model tablosunda istek sütunu.
  - "Süre" başlığı "Etkin süre" olur.
- **Belgeler:** ADR, `design-language.md`, `CHANGELOG.md` ("Süre"nin anlamı, dışa aktarma alanları).

## Kapsam dışı

- Tepsi paneli ve widget'ta eylemler.
- `tokenradar` CLI'ye terminal ya da devam komutu.
- Terminal seçimi için ayar; macOS ve Linux terminalleri (Adım 21).
- Editörde açma.
- Yeni grafik (18l); etkileşim kuralları (18m).
- Worktree'leri ana depoya bağlama.

## Görevler

- [x] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [x] Spike: `wt.exe` ve `claude` çözümü, boşluklu ve Türkçe karakterli yolda başlatma, klasör değiştirmiş bir oturumda devam. Sonuç ADR'ye.
- [x] Çekirdek: etkin süre, `Duration` sıralaması; testler ve benchmark (önce ve sonra).
- [x] Çekirdek: istek sayısı, düşünme toplamı, proje okumaları; testler.
- [x] Çekirdek: argüman kurucular ve denetimler; dışa aktarma alanları.
- [x] Uygulama kabuğu: `open_terminal`, `resume_session`.
- [x] Arayüz: `RowMenu`, `⋯`, sağ tık, klavye.
- [x] Arayüz: eylem satırları, yeni okumalar, token ve model kartları.
- [x] i18n (`locales/{en,tr}`), galeri, testler.
- [x] Ölçüm (`docs/perf/`), `design-language.md`, `CHANGELOG.md`.

## Teknik notlar ve tuzaklar

- **Sıralama anahtarı değişir.** `Duration` bugün `s.last_ts - s.first_ts`; etkin süre `u` CTE'sinde `COUNT(DISTINCT bucket_ts)` olur ve keyset sayfalamanın anahtarına girer. `list_sessions` sınıra yakın (18i: ikinci sayfa 36,4 ms, bütçe 50).
- **Ağaç düzeyinde tekil sayım.** Aynı dilimde hem ana oturum hem alt ajan çalışıyorsa dilim bir kez sayılır.
- **Zaman çizelgesinin genişleyen kovaları** (1.500 kovadan sonra) etkin süreyi etkilemez; sayım her zaman 5 dakikalık ham dilimdendir.
- **İstek sayısı advisor çağrılarını içerir.** İndeksleyici her advisor elemanını ayrı olay yazar (ADR-026). İpucu "tekilleştirilmiş model yanıtları; alt ajanlar ve advisor çağrıları dahil" der.
- **Kısmi saklama.** Ham olaylar saklama süresinden sonra silinir (ADR-020). Başı saklama sınırından eski olan oturumda düşünme toplamı eksik çıkar: sıfır ya da kısmi değer yazılmaz, `–` yazılır.
- **`wt.exe` bir uygulama yürütme takma adıdır** (`%LOCALAPPDATA%\Microsoft\WindowsApps`, yeniden ayrıştırma noktası). Varlığı dosya sınamasıyla güvenilir biçimde anlaşılmayabilir; spike'ta denenir.
- **`wt` komut satırında `;` alt komut ayırıcıdır.** `;` içeren bir yol ya da argüman kaçırılmalı (`\;`) ya da konsola düşülmelidir.
- **`claude` `.exe` ya da `.cmd` olabilir.** `CreateProcess` uzantısız adı yalnızca `.exe` olarak arar.
- **Ortam.** Başlatılan terminal uygulamanın ortamını devralır. Uygulama oturum açılışında başladıysa PATH sonradan yapılan değişiklikleri içermeyebilir.
- **Yarış.** Çalışan oturum bilgisi en çok 15 sn eskidir; komut denetimi kendisi yapar.
- **Çift tıklama iki terminal açar:** eylem kısa süre kilitlenir.
- **Sanal liste.** `⋯` düğmesi yalnızca etkin ve üzerine gelinen satırda çizilir; her satıra eklenirse kaydırma bütçesi zorlanır.
- **Sağ tık.** `contextmenu` yalnızca satırlarda bastırılır; metin alanlarında tarayıcının menüsü kalır.
- **Menü üst katmanda açılır** (ADR-074) ve pencerenin alt ya da sağ kenarında yön değiştirir.
- **Paket.** İlk yüklemede 1,4 KB kaldı. Menü ve eylem kodu ilk kullanımda `import()` ile yüklenir ya da önce yer açılır.
- **`--only` tek bir metindir:** düzen denetimi sayfa başına ayrı koşulur.

## Kabul kriterleri

- [x] "Etkin süre" başlıktan iki yönde sıralanır; değer ayrıntı sayfasındakiyle ve dışa aktarılan dosyayla eşleşir.
- [x] Sağ tık, `⋯` ve Shift+F10 aynı menüyü açar; menü yalnızca klavyeyle kullanılır.
- [x] "Devam et", boşluklu ve Türkçe karakterli bir yolda doğru klasörde `claude --resume` başlatır.
- [x] Çalışan ve transcript'i silinmiş oturumda "Devam et" kapalıdır; komut doğrudan çağrılsa da reddeder.
- [x] Ön yüz yol ya da komut göndermez (test).
- [x] İstek sayısı model tablosundaki satırların toplamına eşittir.
- [x] Ham olayı eksik oturumda düşünme değeri `–` görünür.
- [ ] Sorgular p95 ≤ 50 ms; kaydırma ve paket bütçeleri geçer. _(Sorgular ve paket geçer; kaydırma ölçülmedi. Devir notuna bakın.)_

## Doğrulama

```powershell
pnpm check:all
cargo test --workspace
cargo bench -p tokenradar-core --bench queries
pnpm -C app build; node scripts/check-bundle-size.mjs
node scripts/audit-layout.mjs main --only session
node scripts/audit-layout.mjs main --only project
```

## Devir notu

**Yapılanlar (2026-11-30)**

- **Kararlar:** ADR-081 (eylemler, başlatıcı, spike sonucu) ve ADR-082 (etkin süre için kalıcı ağaç dilim tablosu, şema v7). İkisi de kullanıcı kararı.
- **Çekirdek:**
  - Etkin süre: kullanılan 5 dakikalık dilimler, ağaçta her dilim bir kez. Yeni `tree_buckets` tablosu `usage_5m` ile aynı işlemde güncellenir; kök değişince (geç gelen ana oturum) o ağaç yeniden kurulur. Göç 7 mevcut veriden doldurur.
  - `Duration` sıralaması artık etkin süreye göredir, iki yönde.
  - İstek sayısı, düşünme toplamı (saklama süresinden eski oturumda `None`), model başına istek.
  - Proje okumaları: etkin gün, oturum başına maliyet, ilk görülme.
  - Başlatma bilgisi: ilk `cwd`, çalışıyor ve transcript silinmiş bayrakları. Dışa aktarmaya `active_ms`, `requests` ve `active_days` eklendi (CSV'de sona).
- **Uygulama kabuğu** (`launcher.rs`): `open_terminal`, `resume_session` ve `open_session_folder`. Ön yüz yalnızca kimlik gönderir; yol, `claude` ve argümanlar arka uçta çözülür. Windows Terminal yoksa yeni konsol açılır. Aynı eylem 1,5 sn içinde ikinci kez başlamaz.
- **Arayüz:**
  - `RowMenu` (ARIA menüsü, üst katman, kenarlarda yön değiştirir) ve `⋯` sütunu `VirtualList`'te. Sağ tık, `⋯` ve Shift+F10 aynı menüyü açar.
  - Oturum ve proje ayrıntısında eylem satırları ("Devam et" tek dolu düğme). `CopyButton` kaldırıldı.
  - Yeni okumalar, "Çıktının içinde düşünme" satırı ve model tablosunda istek sütunu.
  - Menü kodu ve metinleri tembel yüklenir (`actions.ts`, `RowActions.svelte`, `locales/*/actions.ftl`).
- `docs/design-language.md` (satır menüsü, eylem satırları, okumalar, sözlük), `CHANGELOG.md`, `docs/perf/2026-11-30-actions.md`.

**Doğrulama**

- `pnpm check:all` temiz: çekirdek 671, uygulama 110, ön yüz 338 test; clippy ve fmt.
- `cargo bench --bench queries`: bütün sorgular p95 ≤ 50 ms. En yakınları:
  - `list_sessions/duration_asc` 46,6 ms;
  - `list_sessions/last_active` 45,5 ms.

  Ayrıntılar `docs/perf/2026-11-30-actions.md` içinde. İlk uygulama bütçeyi aşmıştı (≈ 270 ms); ADR-082 bunun çözümüdür.
- Paket: panel JS 46,7 / 60 KB; ana pencere ilk yükleme 99,5 / 100 KB; toplam 218,5 / 240 KB.
- `audit-layout.mjs main --only session` ve `--only project`, sentetik veritabanıyla, 3 boyut × TR/EN × açık/koyu:
  - Taşma, kırpılma ya da yükleme kayması yok.
  - Bulguların hepsi `title` ipuçlu `ellipsis`. 900 px'te sentetik oturum adları 3 px kısalıyor (iki dilde), 1180 px'te proje yolları 5 px.
- Gerçek kabukta CDP ile (sentetik veri, 1180 px, TR):
  - Sağ tık, `⋯` ve Shift+F10 aynı menüyü açar. Klavyede ↓ ilk öğeden sonrakine geçer. Esc'ten sonra odak listeye döner.
  - Alt ve sağ kenarda menü yukarı ve sola açılır.
- **Uçtan uca "Devam et":**
  - Boşluklu ve Türkçe karakterli bir geçici klasörde (`…\Deneme Çalışma Ö`) Haiku ile tek istekli bir oturum açıldı. Portable kopyada ayrıntı sayfasından "Devam et" basıldı.
  - Windows Terminal `claude --resume <kimlik>` başlattı. Claude doğru klasörü gösterdi.
  - Claude bu klasör için çalışma alanı güven sorusunu sordu: `-p` ile açılan oturumda sorulmamıştı. Soru yanıtlanmadı, süreç kapatıldı.

**Sapmalar**

- **Etkin süre için kalıcı tablo** (ADR-082). Plan sorgu anında `COUNT(DISTINCT bucket_ts)` öngörüyordu; bu bütçeyi aştı.
- **Menü sütununun aralığı geri kazanıldı** (kullanıcı kararı):
  - Neden: düzen denetimi, 24 px'lik sütun ve aralığıyla ad ve yol sütunlarının 36 px daraldığını gösterdi.
  - Çözüm: düğme önceki sütunla arasındaki boşluğa uzanır; bedel 24 px.
  - Yanlış tahmin: proje yollarının sığacağını tahmin etmiştim, sığmadı. Yol sütunu boş genişliği ad sütunuyla paylaştığı için kazancın yarısı yola gitti.
- `open_session_folder` komutu plana eklendi: oturum menüsündeki "Klasörü aç" için. Yine yalnızca kimlik alır.
- Menünün yinelenen öğeleri var olan anahtarları kullanır (`session-copy-id`, `project-copy-path` vb.). Ayrı `action-*` kopyaları kaldırıldı.
- Düzen denetiminin ilk iki koşusu yanlış veride yapıldı; 18j'deki tuzağın aynısı:
  - Birincide `prepare`'den sonra sentetik veritabanı konmamıştı.
  - İkincide `config.toml`'daki `claude_config_dir` `[general]` bölümünün dışındaydı. Kopya iki koşuda da gerçek transcript'leri dizinledi.
  - Görüntüleri silindi. Sonuçlar üçüncü, temiz koşudandır.

**Açık konular**

- **Bazı oturumlar alt klasör projesine yazılıyor** (adım başındaki veri denetiminde görüldü; bu adımda düzeltilmedi):
  - Claude Code transcript'i oturumun başladığı klasörde tutar. TokenRadar ise projeyi ilk kullanım kaydının `cwd`'sinden belirliyor.
  - Oturum bir alt klasöre geçtikten sonra ilk kullanım yazıldıysa, oturum o alt klasörün projesine düşüyor. Gerçek veride 956 ana oturumdan 7'si böyle.
  - Sonuç: bu oturumların maliyeti Projeler sayfasında yanlış projede sayılıyor. "Devam et" etkilenmiyor, çünkü en eski `cwd`'yi ayrıca okuyor (ADR-081).
  - Düzeltilip düzeltilmeyeceği kullanıcının kararı. Olası yol: proje anahtarı olarak transcript dizinine karşılık gelen en eski `cwd`'yi kullanmak, ardından yeniden atama.
- **Windows dışında başlatma yok.** Komutlar `Unsupported` döner ve arayüz hatayı yazar. macOS ve Linux başlatıcısı o platformların desteğiyle birlikte ele alınmalı.
- **PATH uygulama başladığındaki haliyle kalır.** `claude` uygulama açıldıktan sonra kurulduysa "PATH'te claude bulunamadı" denir ve komutu kopyalama önerilir. Uygulama yeniden başlatılınca düzelir.
- **Güven sorusu.** Claude'un hiç güvenilmemiş bir klasöründe (ör. yalnızca `claude -p` ile kullanılmış) "Devam et" önce Claude'un güven sorusunu açar. Bu Claude'un davranışıdır; uygulama bir şey yapmaz.
- **İlk yükleme payı 0,5 KB.** 18l Genel Bakış'a ya da ortak parçalara bir şey ekleyecekse önce yer açmalı ya da tembel yüklemeli.
- **Kaydırma bütçesi ölçülmedi.** Satıra eklenen tek şey boş bir hücre; `⋯` yalnızca etkin ve fare altındaki satırda çizilir. Kabul kriterlerinin kaydırma kısmı bu yüzden açık.
- **Görülen ve düzeltilmeyen küçük şeyler:**
  - Aralık geri kazanıldıktan sonra `⋯` son sütuna yakın duruyor: "Ajan" sayısının hemen sağında ("2 ⋯"), proje listesinde kıvılcımın son noktasına ≈ 5 px.
  - Bir istekli kısa oturum "5 dk" etkin süre gösterir: ölçü 5 dakikalık dilimdir (ADR-082).
  - Açık temada liste satırının fare altı zemini (`--surface-2`) kart zemininden ayırt edilmiyor; bu adımdan önce de böyleydi.

**Sonraki adıma notlar (18l)**

- Oturum hikâyesi etkin dilimleri `tree_buckets`'tan okuyabilir: ağaç başına, birincil anahtarla, hızlı. Oturum başına (alt ajansız) dilim gerekirse kaynak `usage_5m`'dir.
- Sayfa satırı başına bir sayım daha eklenecekse önce `list_sessions/duration_asc` ölçülmeli (pay 3,4 ms).
- Satır menüsü yeni öğe alacaksa: `actions.ts`'teki `sessionMenu` ve `projectMenu`, metinler `locales/*/actions.ftl`.
