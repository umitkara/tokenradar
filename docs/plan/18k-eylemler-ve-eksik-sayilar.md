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

- [ ] Adım başında önerilen kararları kullanıcıya sor; ADR'yi yaz.
- [ ] Spike: `wt.exe` ve `claude` çözümü, boşluklu ve Türkçe karakterli yolda başlatma, klasör değiştirmiş bir oturumda devam. Sonuç ADR'ye.
- [ ] Çekirdek: etkin süre, `Duration` sıralaması; testler ve benchmark (önce ve sonra).
- [ ] Çekirdek: istek sayısı, düşünme toplamı, proje okumaları; testler.
- [ ] Çekirdek: argüman kurucular ve denetimler; dışa aktarma alanları.
- [ ] Uygulama kabuğu: `open_terminal`, `resume_session`.
- [ ] Arayüz: `RowMenu`, `⋯`, sağ tık, klavye.
- [ ] Arayüz: eylem satırları, yeni okumalar, token ve model kartları.
- [ ] i18n (`locales/{en,tr}`), galeri, testler.
- [ ] Ölçüm (`docs/perf/`), `design-language.md`, `CHANGELOG.md`.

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

- [ ] "Etkin süre" başlıktan iki yönde sıralanır; değer ayrıntı sayfasındakiyle ve dışa aktarılan dosyayla eşleşir.
- [ ] Sağ tık, `⋯` ve Shift+F10 aynı menüyü açar; menü yalnızca klavyeyle kullanılır.
- [ ] "Devam et", boşluklu ve Türkçe karakterli bir yolda doğru klasörde `claude --resume` başlatır.
- [ ] Çalışan ve transcript'i silinmiş oturumda "Devam et" kapalıdır; komut doğrudan çağrılsa da reddeder.
- [ ] Ön yüz yol ya da komut göndermez (test).
- [ ] İstek sayısı model tablosundaki satırların toplamına eşittir.
- [ ] Ham olayı eksik oturumda düşünme değeri `–` görünür.
- [ ] Sorgular p95 ≤ 50 ms; kaydırma ve paket bütçeleri geçer.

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

_(Oturum sonunda doldurulur: yapılanlar · sapmalar · açık konular · sonraki adıma notlar)_

<!-- Taslak; adım sonunda tamamlanacak. -->
**Açık konular (taslak)**

- **Bazı oturumlar alt klasör projesine yazılıyor** (adım başındaki veri denetiminde görüldü; bu adımda düzeltilmedi):
  - Claude Code transcript'i oturumun başladığı klasörde tutar. TokenRadar ise projeyi ilk kullanım kaydının `cwd`'sinden belirliyor.
  - Oturum bir alt klasöre geçtikten sonra ilk kullanım yazıldıysa, oturum o alt klasörün projesine düşüyor. Gerçek veride 956 ana oturumdan 7'si böyle.
  - Sonuç: bu oturumların maliyeti Projeler sayfasında yanlış projede sayılıyor. "Devam et" etkilenmiyor, çünkü en eski `cwd`'yi ayrıca okuyor (ADR-081).
  - Düzeltilip düzeltilmeyeceği kullanıcının kararı. Olası yol: proje anahtarı olarak transcript dizinine karşılık gelen en eski `cwd`'yi kullanmak, ardından yeniden atama.
