# Veri Kaynakları — Gözlemlenen Formatlar ve Tuzaklar

> Bu doküman 2026-10-26/27 tarihinde gerçek bir Windows 11 makinesinde (Claude Code **v2.1.310**, Max 20x plan)
> yapılan keşfe dayanır. Formatlar belgelenmemiş olabilir ve değişebilir. Her parser **toleranslı** olmalı:
> bilinmeyen alanları yok saymalı, eksik alanlarda çökmemeli, tanımadığı şemaya rastladığında bunu loglayıp sinyal üretmeli.
> Örneklerdeki kimlikler ve değerler temsilidir.

## Özet tablo

| # | Kaynak | Ne verir | Erişim | Güven | Rol |
|---|---|---|---|---|---|
| S1 | **Statusline köprüsü** | 5s ve haftalık % (gözlemde **tam sayı, aşağı yuvarlanmış**; ADR-060), `resets_at`, `session_id`, model, maliyet, bağlam | Claude Code her yanıttan sonra komutumuzu çağırır (300 ms debounce) | Yüksek, **belgelenmiş** | **Birincil limit kaynağı** |
| S2 | **OAuth usage API** | Tüm limitler (`session`, `weekly_all`, `weekly_scoped`), yüzey kırılımı, extra usage | `GET /api/oauth/usage` + Claude Code OAuth token'ı (salt-okunur) | Yüksek ama **belgelenmemiş** | Tamamlayıcı, **açık onay gerekir** |
| S3 | **Transcript JSONL** | Mesaj bazlı token kullanımı, model, oturum, cwd, branch, zaman | `<config>/projects/**/*.jsonl` | Yüksek (ham veri) | Token, oturum ve proje analitiği |
| S4 | **Canlı oturum dosyaları** | Çalışan oturumlar: pid, durum (`busy`/`idle`), ad, cwd | `<config>/sessions/<pid>.json` | Orta (pid canlılığı doğrulanmalı) | Canlı oturum listesi |
| S5 | **Kimlik bilgisi meta verisi** | `subscriptionType`, `rateLimitTier`, `expiresAt` | `<config>/.credentials.json` (Windows/Linux), macOS'ta **Keychain** | Yüksek | Plan algılama, S2 için token |
| S6 | **Codex rollout JSONL** (v0.4) | `rate_limits.primary/secondary` (% + pencere + reset), token kullanımı | `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl` | Yüksek | Codex provider'ı |

`<config>` varsayılan olarak `~/.claude` dizinidir. `CLAUDE_CONFIG_DIR` ortam değişkeni bunu değiştirir (çoklu hesap senaryosu).

---

## S1 — Statusline köprüsü (birincil)

Kaynak: https://code.claude.com/docs/en/statusline

Claude Code, `settings.json` içindeki `statusLine.command` komutunu çalıştırır ve **stdin** üzerinden JSON gönderir. Bizim CLI'ımız (`tokenradar statusline`) bu JSON'u alır, daemon'a iletir ve bir statusline satırı basar.

**Ne zaman çağrılır:** Oturum başlangıcında, her yeni assistant mesajında, `/compact` sonrasında, izin modu değiştiğinde, `resets_at` zamanı geldiğinde, prompt cache süresi dolduğunda ve isteğe bağlı `refreshInterval` periyodunda. Güncellemeler **300 ms debounce** edilir. Yeni bir güncelleme geldiğinde **çalışmakta olan script iptal edilir**, bu yüzden CLI çok hızlı olmalı.

**Bizim için kritik alanlar:**

```jsonc
{
  "session_id": "a813d09f-…",
  "session_name": "tokenradar planning",        // olmayabilir
  "transcript_path": "C:\\Users\\…\\.claude\\projects\\…\\a813d09f-….jsonl",
  "cwd": "D:\\Projects\\…", "workspace": { "current_dir": "…", "project_dir": "…", "repo": { "host": "github.com", "owner": "…", "name": "…" } },
  "model": { "id": "claude-opus-5-5", "display_name": "Opus 5.5" },
  "version": "2.1.310",
  "cost": { "total_cost_usd": 4.12, "total_duration_ms": 1234567, "total_api_duration_ms": 345678,
            "total_lines_added": 156, "total_lines_removed": 23 },
  "context_window": { "used_percentage": 41, "context_window_size": 200000,
                      "total_input_tokens": 123456, "total_output_tokens": 7890, "current_usage": { … } },
  "vim": { "mode": "NORMAL" },                     // yalnızca vim modu açıkken
  "agent": { "name": "reviewer" },                 // yalnızca --agent ile
  "worktree": { "branch": "feature/x", … },        // yalnızca --worktree oturumlarında
  "fast_mode": false, "effort": { "level": "high" },
  "rate_limits": {                                 // YALNIZCA Pro/Max ve oturumdaki ilk API yanıtından sonra
    "five_hour": { "used_percentage": 23.5, "resets_at": 1738425600 },   // epoch saniye
    "seven_day": { "used_percentage": 41.2, "resets_at": 1738857600 }
    // "spend_limit": { … }  yalnızca Claude apps gateway arkasında
  },
  "prompt_cache": { … }
}
```

**Tuzaklar:**
- `rate_limits` ve içindeki her pencere **bağımsız olarak eksik** olabilir. Claude Code, `resets_at` geçtiğinde pencereyi JSON'dan düşürür.
- Statusline **model bazlı haftalık limiti (`weekly_scoped`) ve yüzey kırılımını vermez.** Bunlar için S2 gerekir.
- **Yuvarlama (Adım 12s, ADR-060):** `rate_limits.*.used_percentage` şimdiye kadar hep tam sayı geldi; belge ondalık olabileceğini söylüyor. Aynı penceredeki S1/S2 çiftlerinde (±30 s ve ±2 dk) `S1 − S2` farkı yalnızca 0 ya da −1, kabaca yarı yarıya; +1 hiç görülmedi. Bu, **S1'in aşağı (floor), S2'nin en yakın tam sayıya yuvarladığı** varsayımına uyuyor. Belgelenmiş değil, veriden çıkarım. Yalnızca `weekly_all` için doğrulanabildi: bu hesapta `session` yok (ADR-041), `weekly_scoped` S1'de gelmiyor. Tam sayı olmayan bir değer gelirse tam değer sayılır.
- Değerler hesap genelidir. Eşzamanlı birden çok oturum varsa, bir oturumun gördüğü Δ% diğer oturumların tüketimini de içerir.
- Kullanıcının mevcut bir statusline komutu olabilir (örneğin `statusline.py`). Kurulum sırasında bu komut **zincirleme modunda** korunmalı (bkz. ADR-009).
- Çıktı genişliği için `COLUMNS` ortam değişkeni kullanılmalı. ANSI renkleri ve OSC 8 linkleri destekleniyor.

**Windows'ta komutun çalıştırılması (Adım 07, ADR-029):**
- Resmî belgelere göre Claude Code komutu Windows'ta Git Bash kuruluysa onunla, değilse PowerShell ile çalıştırır. Git Bash yolu `CLAUDE_CODE_GIT_BASH_PATH` ile değiştirilebilir.
- Git Bash **tırnaksız ters bölüleri siler**: `python C:\Users\…\statusline.py` komutu `python C:Users…statusline.py` olarak çalışır ve sessizce hiçbir şey basmaz. Bu, `bash -c` ile doğrulandı. Planın varsaydığı "ters bölülü örnek çalışıyor" bilgisi bu yüzden büyük olasılıkla yanlıştı.
- Güvenli biçim: düz bölülü, tırnaksız yol (`D:/…/tokenradar.exe statusline`). Hem Git Bash hem PowerShell bunu aynen çalıştırır. **Gerçek bir Claude Code 2.1.311 oturumunda** bu biçimle kurulan komut her güncellemede çalıştı; uygulama kapalıyken okumalar spool'a, açıkken IPC'ye gitti.
- Boşluk içeren yollar için önce 8.3 kısa yol, o da yoksa kabuğa göre tırnaklama kullanılır. Bu durum gerçek oturumda **test edilmedi**; geliştirme makinesinin yolunda boşluk yok.
- Gerçek payload'da plandaki alt kümenin tamamı vardı (`rate_limits` dahil); CLI yalnızca bu alanları saklar.

**Yalnızca satır için okunan alanlar (Adım 12i, ADR-049):**
- `workspace.current_dir` / `project_dir`, `version`, `cost.total_duration_ms` / `total_api_duration_ms` / `total_lines_added` / `total_lines_removed`, `context_window.total_input_tokens` / `total_output_tokens` / `context_window_size`, `vim.mode`, `agent.name`, `worktree.branch`.
- Hepsi resmî belgede var (2026-11-07). Hepsi metadata ya da sayaçtır; konuşma içeriği değildir.
- `skip_serializing` ile işaretlidir: push ve spool satırının biçimi değişmez, uygulama bu alanları görmez.
- Git dalı payload'da yoksa CLI, `cwd`'den yukarı doğru `.git/HEAD` dosyasını okur (en fazla 32 dizin, en fazla 4 KiB). Yalnızca satırda `git_branch` öğesi açıksa okunur; git süreci çalıştırılmaz.

**Genişlik ve kenarlar (gözlem, 2026-11-08, Adım 12k, ADR-051):**
- Gerçek bir Claude Code oturumunda (Windows Terminal) iki pencere boyutunda prob satırları çizildi: 156 ve 120 sütun.
- `COLUMNS` her çağrıda terminalin güncel genişliğini taşıyor.
- Satır en fazla `COLUMNS − 4` sütun kaplıyor. Daha uzun satırın sonu `…` ile kesiliyor; satır sarmıyor.
- Baştaki boşluklar kırpılıyor. Satır `ESC[0m` gibi görünmeyen bir diziyle başlarsa boşluklar korunuyor. Satır içindeki boşluklar korunuyor.
- `⏱`, `▲` ve `≈` birer hücre kaplıyor; `unicode-width` de bunları 1 sayıyor.
  - **Düzeltme (2026-11-09, Adım 12p, ADR-056):** Sayım 1, ama çizim öyle değil. Cascadia Mono ve CaskaydiaMono Nerd Font Mono'da `⏱` (U+23F1), `⟲` (U+27F2) ve `⎇` (U+2387) yok. Windows Terminal üçünü de yedek fonttan, bir hücreden geniş çiziyor ve glif sonraki hücrenin üstüne biniyor. `⏱`, U+FE0E ile bile renkli emoji olarak çiziliyor. Bu yüzden `⏱` ve `⟲`'den sonra bir boşluk geliyor; `⎇`'den sonra zaten etiketin boşluğu var.
  - `◷ ⇡ ⇣ ⌂ ›` ve `▲ ≈` fontun içinde ve hücresine sığıyor. Nerd glifleri (Octicons, U+EE00–EE05 ilerleme glifleri) Mono varyantta tam bir hücre. `⌚` (U+231A) East Asian Wide, yani iki hücre; kullanılmıyor.
  - VS Code terminali ve Mono olmayan varyant henüz gözlenmedi.
- Pencere küçültülünce, komut yeniden çalışana kadar eski satır kesik görünüyor. Sağa yaslı satır bu arada `…` ile kesilir. `margin` bu daralmaya pay bırakır.

**Komutun ortamı ve renkler (gözlem, 2026-11-07, Adım 12i):**
- Gerçek bir Claude Code oturumunda (Windows Terminal, komut PowerShell 5.1 üzerinden) komutun ortamında `NO_COLOR` ve `FORCE_COLOR` yoktu. `TERM=xterm-256color` idi, `COLORTERM` yoktu, `COLUMNS` terminal genişliğini taşıyordu.
- ANSI ön plan (30–37, 90–97), arka plan (40–47, 100–107) ve soluk (2) kodlarının hepsi çizildi.
- Bu yüzden `[statusline] color = "auto"` varsayılandır: `NO_COLOR` yalnızca kullanıcı kendisi verirse renkleri kapatır.
- **Tuzak:** PowerShell 5.1 ile yazılmış bir ara komut stdin'i UTF-8 BOM ile aktarırsa, BOM'u tanımayan bir okuyucu JSON'u ayrıştıramaz. Kurulu v0.1.0 bu durumda "henüz limit verisi yok" dedi. TokenRadar'ın kendi kurulumu bu yoldan geçmez; zincirleme modunda önceki komut stdin'i doğrudan alır.

**Payload şeması (gözlem, 2026-11-08, Adım 12m, ADR-053):**
- Gerçek bir Claude Code oturumunda bir prob, mevcut TokenRadar komutunu zincirleyerek payload'ın yalnızca anahtar yollarını ve JSON tiplerini kaydetti. Değer, yol ya da sayı kaydedilmedi. Gözlemden sonra `settings.json` backup'tan birebir geri döndü (SHA-256 aynı).
- Gözlenen yollar:
  - Üst düzey: `session_id`, `session_name`, `prompt_id`, `transcript_path`, `cwd`, `version` (string); `fast_mode`, `exceeds_200k_tokens` (boolean).
  - `model.id`, `model.display_name`; `effort.level`; `thinking.enabled`; `output_style.name` (string).
  - `workspace.current_dir`, `workspace.project_dir`, `workspace.repo.{host,owner,name}` (string); `workspace.added_dirs` (array).
  - `cost.total_cost_usd`, `cost.total_duration_ms`, `cost.total_api_duration_ms`, `cost.total_lines_added`, `cost.total_lines_removed` (number).
  - `context_window.used_percentage`, `remaining_percentage`, `context_window_size`, `total_input_tokens`, `total_output_tokens` (number).
  - `context_window.current_usage.{input_tokens, output_tokens, cache_creation_input_tokens, cache_read_input_tokens}` (number).
  - `rate_limits.seven_day.{used_percentage, resets_at}` (number). Bu hesapta `five_hour` yoktu (ADR-041).
  - `prompt_cache`: `requests`, `misses`, `hit_ratio`, `expires_at`, `cache_write_tokens`, `recache_tokens_if_cold`, `miss_recache_tokens`, `expected_rebuilds` (number); `ttl` (string); `warm`, `caching_observed` (boolean); `miss_causes` (object); `last_miss_at`, `last_miss_cause` (bu oturumda null).
- 12m'de gözleme bağlı iki alan (`output_style.name`, `context_window.current_usage`) gözlendi; planlanan beş öğenin hepsi kaldı.
- **Yalnızca satır için yeni okunanlar:** `output_style.name` ve `context_window.current_usage.{input_tokens, cache_creation_input_tokens, cache_read_input_tokens}`. 12i'deki alanlar gibi `skip_serializing` ile işaretlidir; push ve spool satırının biçimi değişmez.
- **Cache oranı:** `cache_read / (input + cache_creation + cache_read)`, son istek için. `prompt_cache.hit_ratio` oturum geneli bir alternatif; belgesiz olduğu için bu adımda kullanılmadı.
- Prob değer kaydetmediği için varsayılan stilin adı doğrulanmadı (büyük olasılıkla `default`). Satır adı olduğu gibi gösterir.

**Payload şeması (gözlem, 2026-11-11, Adım 12q, ADR-059):**
- 12m'deki prob aynı yöntemle (yalnızca anahtar yolu ve JSON tipi, değer yok) yeniden kuruldu. Gözlemden sonra `settings.json` backup'tan birebir geri döndü (SHA-256 aynı).
- Açık bir PR'ı olan dalın geçici bir worktree'si açıldı; oturum bu worktree'ye geçti.
- **Yeni gözlenen yollar:** `worktree.{name, path, branch, original_cwd}` (string; belgedeki `original_branch` gelmedi) ve `workspace.git_worktree` (string).
- **Yeniden gözlenenler:** `effort.level`, `thinking.enabled`, `fast_mode`, `prompt_cache.*` (`last_miss_cause` ve `last_miss_at` yine null), `workspace.repo.{host, owner, name}`, `workspace.added_dirs` (array), `prompt_id`.
- **Belgeye dayalı, gözlenmedi** (resmi şemadan, `testdata/statusline/documented.json` ile test edilir):
  - `pr.{number, url, review_state, kind}`: Oturum ortasında worktree'ye geçildikten sonra gelmedi. Claude Code PR aramasını büyük olasılıkla oturum başında yapıyor; açık PR'ı olan bir dalda başlayan oturumla yeniden denenmeli.
  - `prompt_cache.last_miss_cause.causes`: Gözlemde hiç cache kaçırması olmadı.
  - `rate_limits.spend_limit.{used_percentage, resets_at, used_usd, limit_usd, period}`: Yalnızca Claude apps gateway arkasında gelir; bu hesapta yok.
- **Yalnızca satır için yeni okunanlar** (12i deseni, `skip_serializing`; push ve spool biçimi değişmez): yukarıdaki alanlar, `workspace.added_dirs` yalnızca sayı olarak. `pr.url` okunmaz.
- **Esnek okuma:** Yeni bir alan beklenmeyen tipte gelirse yalnızca o alan boş kalır; payload'ın geri kalanı okunur. Bilinmeyen bir efor düzeyi, kaçırma nedeni ya da inceleme durumu geldiği gibi gösterilir.
- **Cache durumu:** `caching_observed = false` ise öğe gizlenir. `warm = false`, `expires_at = null` ya da geçmiş bir `expires_at` "soğuk" demektir. Son 60 sn uyarı rengiyle gösterilir.
- **`prompt_cache.hit_ratio` (0–1)** artık `cache_ratio` öğesinin "Tüm oturum" biçimi olarak okunur. Varsayılan biçim 12m'deki son istek oranıdır.
- **Harcama limiti:** `resets_at` geçmişse satır tahmini %0 gösterir ve eski dolar tutarını düşürür (5 saatlik pencereyle aynı kural). Dolar alanları yoksa "Dolar" biçimi yüzdeye döner.
- **Worktree adı:** `worktree.name` (`--worktree` oturumu) önce gelir, yoksa `workspace.git_worktree` (bağlı bir worktree içinde başlatılmış oturum).

**Canlı yenileme ve git durumu (Adım 12r, ADR-059):**
- **`statusLine.refreshInterval`** (saniye) Claude Code'un satırı olaylardan bağımsız olarak periyodik çizmesini sağlar. TokenRadar yalnızca 5, 10 ve 30 sunar; ayar hesabın `[accounts.*.statusline] refresh_interval_sec` alanındadır. Yazarken yalnızca bu anahtar değişir; `padding`, `hideVimModeIndicator` gibi kullanıcı anahtarları korunur. Kurulumdan önce kullanıcının kendi `refreshInterval` değeri varsa kaldırma onu geri getirir (`previous` değer birebir saklanır).
- **Boştaki oturumda payload değişmez**, yalnızca `cost.total_duration_ms` gibi süre alanları ilerler. Bu alanlar push'a serileştirilmediği için tekrar, serileştirilmiş payload'ın hash'iyle anlaşılır: daemon tekrarda snapshot'ı en fazla dakikada bir yeniden kurar, spool son satırla aynı oturum ve içerik heartbeat (5 dk) içinde gelirse yazılmaz. Limit motorunun 5 dakikalık heartbeat yazımı kalır (kullanıcı kararı).
- **Git durumu payload'dan gelmez.** Uygulama `git --no-optional-locks status --porcelain=v2 --branch -z` çalıştırır (`-uno` isteğe bağlı) ve yalnızca sayıları tutar: hazırlanmış, değişmiş, izlenmeyen, çakışan dosyalar ve `# branch.ab` satırındaki ileride/geride farkı. Dosya adları okunur ama saklanmaz, log'a ve IPC'ye girmez. Rename kaydının ikinci yol alanı atlanır; upstream yoksa fark `None` olur ve `ahead_behind` biçimi gizlenir.
- **Çalışma klasörü** `workspace.current_dir`, yoksa `cwd` alanından alınır ve uygulamaya yalnızca satırda etkin bir `git_status` öğesi varken gönderilir.

---

## S2 — OAuth usage API (tamamlayıcı, onaylı)

```
GET https://api.anthropic.com/api/oauth/usage
Authorization: Bearer <claudeAiOauth.accessToken>      # sk-ant-oat… ile başlar
anthropic-beta: oauth-2025-04-20
Content-Type: application/json
```

Yanıtta `ratelimit` veya `retry-after` başlığı gözlemlenmedi.

**Gözlemlenen yanıt (2026-10-26, kısaltılmış):**

```jsonc
{
  // ESKİ düz alanlar — hâlâ dolu olabilir ama BİRİNCİL kaynak olarak "limits" dizisi kullanılmalı
  "five_hour":  { "utilization": 5.0,  "resets_at": "2026-10-26T22:29:59.942902+00:00", "limit_dollars": null, … },
  "seven_day":  { "utilization": 66.0, "resets_at": "2026-10-28T07:59:59.942923+00:00", … },
  "seven_day_opus": null, "seven_day_sonnet": null, "seven_day_oauth_apps": null, "seven_day_cowork": null,

  // Kod adlı, anlamı bilinmeyen alanlar (iguana_necktie, amber_gauge, tangelo, …) → YOK SAY
  "iguana_necktie": { "utilization": 0.0, "limit_dollars": 250, "used_dollars": 0.0, … },
  "pace": null,

  // YENİ ve BİRİNCİL: genel limit dizisi
  "limits": [
    { "kind": "session",       "group": "session", "percent": 5,  "severity": "normal",
      "resets_at": "2026-10-26T22:29:59.942902+00:00", "scope": null, "is_active": false },
    { "kind": "weekly_all",    "group": "weekly",  "percent": 66, "severity": "normal",
      "resets_at": "2026-10-28T07:59:59.942923+00:00", "scope": null, "is_active": true },
    { "kind": "weekly_scoped", "group": "weekly",  "percent": 0,  "severity": "normal",
      "resets_at": "2026-10-28T08:00:00+00:00",
      "scope": { "model": { "id": null, "display_name": "Fable" }, "surface": null }, "is_active": false }
  ],

  // Haftalık pencerede yüzey bazlı tüketim payı — "Diğer" kovası için ground truth
  "seven_day_breakdown": {
    "as_of": "2026-10-26T20:58:31Z", "window_started_at": "2026-10-21T07:59:59Z",
    "rows": [ { "key": "claude_code", "display_name": "Claude Code", "percent": 99 },
              { "key": "chat", "percent": 0 }, { "key": "cowork", "percent": 1 }, { "key": "other", "percent": 0 } ]
  },
  "weekly_scoped_shares": [ { "limit_index": 2, "used_percent_of_weekly": 0, "allowance_percent_of_weekly": 50 } ],

  "extra_usage": { "is_enabled": false, "user_disabled": true, … },
  "spend": { "used": { "amount_minor": 0, "currency": "USD", "exponent": 2 }, "enabled": false, … },
  "member_dashboard_available": false
}
```

**Kurallar ve tuzaklar:**
- **Parse önceliği:** önce `limits[]` dizisi okunur. Dizi yoksa veya boşsa düz alanlara (`five_hour`, `seven_day`, `seven_day_*`) düşülür. İki şemayı da kapsayan fixture testleri zorunludur.
- `limits[].percent` **tam sayıdır** (1 puanlık kuantizasyon) ve gözlemde en yakın tam sayıya yuvarlanır. S1 de tam sayı verir ama aşağı yuvarlar (S1 "Yuvarlama", ADR-060). Kalibrasyonda bunu hesaba katmak gerekir, bkz. [architecture.md §9](architecture.md#9-ağırlıklı-token-kalibrasyon-ve-atıf).
- `weekly_scoped` kaydı bir `scope.model.display_name` taşır (örneğin "Fable"). Bu limite yalnızca ilgili model ailesinin tüketimi sayılır.
- `severity` alanı şimdilik `normal` olarak gözlemlendi. Diğer değerleri (warning/critical vb.) UI renk durumuna eşlenmeli, ama renk eşikleri **bizim** ayarlarımızdan gelir.
- `is_active` alanının anlamı net değil. Muhtemelen "şu an bağlayıcı olan limit" demek. Saklanır ama karar mantığında kullanılmaz.
- **Token yönetimi:**
  - Access token yaklaşık 1 saatte bir dolar. Claude Code aktifken kendisi refresh eder.
  - **Biz ASLA refresh etmeyiz.** Refresh token'lar rotating; biz refresh edersek Claude Code'un elindeki token geçersizleşebilir.
  - 401 alındığında token "bayat" olarak işaretlenir. `.credentials.json` dosyasının mtime'ı değişince (Claude Code yeni token yazınca) tekrar denenir.
- Token yalnızca istek anında bellekte okunur. Diske yazılmaz, loglanmaz, IPC'den geçmez. Kullanımdan sonra `zeroize` edilir.
- 429 → üstel geri çekilme (60 s → 30 dk). Polling politikası için [architecture.md §10](architecture.md#10-polling-politikası).

---

## S3 — Transcript JSONL (`<config>/projects/**/*.jsonl`)

**Dizin yapısı:**
```
projects/
  D--Projects-Araclar-aktif-TokenRadar/            # cwd'nin kayıplı kodlaması (harf ve rakam dışındaki her karakter → "-")
    <sessionId>.jsonl                            # ana oturum (dosya adı = sessionId)
    <sessionId>/subagents/agent-<id>.jsonl          # o oturumun subagent'ları (isSidechain: true)
    <sessionId>/tool-results/…                       # büyük araç çıktıları (indekslenmez)
```

**Ölçek (gözlem):** 5.191 dosya, **11,7 GB**, 1.502 proje klasörü, 2.754 subagent dosyası ve **~331 bin assistant satırı**. En eski dosya bir ay öncesine ait, çünkü Claude Code `cleanupPeriodDays` (varsayılan 30) ayarına göre eski dosyaları siliyor. Bu da **günde ~400 MB** yeni veri demek.

**Assistant kaydı (ilgili alanlar):**

```jsonc
{
  "type": "assistant",
  "uuid": "…", "parentUuid": "…",
  "sessionId": "a813d09f-…", "isSidechain": false,
  "timestamp": "2026-10-26T20:41:12.345Z",
  "cwd": "D:\\Projects\\Araclar\\aktif\\TokenRadar", "gitBranch": "main",
  "version": "2.1.310", "entrypoint": "cli",
  "requestId": "req_011CgRVxaMgGPT7pip6Kd3Jm",
  "requestedModel": "…", "effort": "…", "advisorModel": "…",
  "message": {
    "id": "msg_011CgRVxbLid8regWW9LR3vZ",
    "model": "claude-opus-5-5",
    "content": [ /* thinking / text / tool_use — İNDEKSLENMEZ, büyük */ ],
    "usage": {
      "input_tokens": 2,
      "cache_creation_input_tokens": 13986,
      "cache_read_input_tokens": 19701,
      "output_tokens": 1117,
      "output_tokens_details": { "thinking_tokens": 511 },
      "cache_creation": { "ephemeral_1h_input_tokens": 13986, "ephemeral_5m_input_tokens": 0 },
      "server_tool_use": { "web_search_requests": 0, "web_fetch_requests": 0 },
      "service_tier": "standard", "speed": "standard", "inference_geo": "global",
      "iterations": [ { "input_tokens": 2, "output_tokens": 1117, … , "type": "message" } ],
      "fallback_credit": null
    }
  }
}
```

**Kritik tuzaklar (test vakası olarak yazılmalı):**

1. **Tekrarlanan kayıtlar:** Aynı `(message.id, requestId)` çifti birden çok satırda görünür. Gözlemde satırların **%55-63'ü** tekrardı. Bunun nedeni, Claude Code'un her içerik bloğu için ayrı bir satır yazması.
2. **Tekrarlar her zaman aynı değil:** Bazı tekrarlarda `usage` **kısmidir** (streaming ara durumu, `iterations: []`). Tekilleştirme kuralı: anahtar başına **`output_tokens` değeri en büyük olan kayıt** kazanır. "İlk kaydı tut" yaklaşımı yanlıştır. Eşitlikte aynı oturum içinde son görülen satır kazanır. Farklı oturumlar arasında ise sıra bağımsız bir kural uygulanır: önce ana oturum, sonra küçük `uuid` (ADR-026).
3. **Satır boyutu:** Tek bir satır onlarca KB olabilir (thinking imzaları, araç çıktıları). Tam parse pahalı olduğu için önce `memchr` ile `"usage"` ön filtresi uygulanır, ardından yalnızca gereken alanlar seçici deserialize edilir (`serde` + `IgnoredAny`; `content` asla materyalize edilmez).
4. **Subagent'lar:** `subagents/agent-*.jsonl` dosyalarında `isSidechain: true` bulunur. Dosyanın üst dizini ana oturumun id'sidir. Oturum toplamları hesaplanırken **subagent tüketimi ana oturuma eklenir** ve ağaç yapısı korunur. Adım 04'te doğrulandı: subagent dosyalarındaki satırların %100'ünde `sessionId` üst dizin adına (ana oturuma), `agentId` ise dosya adındaki `<id>`'ye eşit.
5. **Proje kimliği:** Dizin adı (`D--Projects-…`) kayıplı bir kodlamadır. Proje kimliği olarak kayıtlardaki **`cwd`** kullanılır (normalize edilmiş, büyük-küçük harf duyarsız Windows yolu). Dizin adı yalnızca yedek kaynak. Dizin adı oturumun **başladığı** klasörü kodlar; oturum ilk yanıttan önce bir alt klasöre geçtiyse ilk `cwd` o alt klasördür. Bu yüzden proje, ilk `cwd` ve üst klasörlerinden kodlaması dizin adına eşit olan en derin klasördür (ADR-089). Kodlama: ASCII harf ve rakam dışındaki her karakter `-` olur.
6. **Yarım satırlar:** Dosyaya yazılmakta olan son satır yarım olabilir. Offset yalnızca `\n` ile biten tam satırların sonuna ilerletilir.
7. **Kesme ve silme:** Dosya küçülürse (truncate) veya silinirse offset sıfırlanır ve dosya yeniden işlenir. Tekilleştirme sayesinde bu idempotent kalır. Claude Code'un sildiği dosyaların agregasyonları **bizde kalır**.
8. **Fiyatlandırmayı etkileyen alanlar:** `speed` (fast mode, `"fast"` değeri olası), `service_tier`, `cache_creation.ephemeral_1h` ve `ephemeral_5m` ayrımı. Ağırlıklı token hesabında hepsi kullanılır.
9. **`iterations` ve advisor:** Kayıtların çoğunda `iterations` tek elemanlıdır veya hiç yoktur. Adım 04'te 13 satırda üç elemanlı dizi görüldü: `message` + `advisor_message` + `message`. Üst düzey `usage` yalnızca `type: "message"` elemanlarının toplamıdır. `advisor_message` elemanı kendi `model` alanını taşır (ör. advisor olarak çağrılan başka bir model) ve üst düzey toplama **dahil değildir**. İndeksleyici her advisor elemanını kendi modeliyle **ayrı bir olay** olarak kaydeder (anahtar: `MsgKey::from_ids_tagged(message.id, requestId, "advisor#<i>")`, ADR-026). Yalnızca üst düzey `usage` okunursa advisor tüketimi kaybolur.
10. **Usage taşıyan başka kayıtlar:** `attachment.attachment.usage` ve `user.toolUseResult.usage` alanları subagent özetleri taşır. Bunlar zaten subagent dosyasında sayılan tüketimin özetidir, **sayılmaz**. Ön filtre `"usage"` geçen satırda üst düzey `type` alanını kontrol eder; yalnızca `assistant` kabul edilir.
11. **Aynı anahtar birden fazla dosyada:** Anahtarların ~%0,16'sı birden fazla dosyada görüldü. Desenler: ana + ana (`--resume`), subagent + subagent ve ana + subagent (`fork-context-ref`, fork edilen bağlam subagent dosyasına kopyalanır). Çoğunda `output_tokens` eşittir; bu yüzden eşitlik kuralı sıra bağımsız olmalıdır (tuzak 2).
12. **Çok uzun satırlar:** `api-request-blob` satırları onlarca MB'a çıkabilir. 4 MiB'ı aşan satırlar belleğe alınmadan atlanır. Gerçek veride atlanan satırların tamamı `api-request-blob` idi. `{"type":"` ile başlamayan atlanmış satır "şüpheli" sayılır ve uyarı loglanır.

**Adım 04 keşif bulguları (gerçek veri, 5.192 dosya, 11,4 GiB, ~1,28 milyon satır):**

| Kayıt tipi | Satır payı | Not |
|---|---|---|
| `assistant` | %25,9 | Tek tüketim kaynağı (`message.usage`). |
| `attachment` | %25,9 | Bazılarında subagent özeti `usage` var; sayılmaz (tuzak 10). |
| `user` | %16,9 | `toolUseResult.usage` subagent özeti; sayılmaz. |
| `api-request-blob` | %8,4 | `usage` yok. En uzun satırlar bunlar (tuzak 12). |
| `api-request` | %5,0 | `usage` yok. Assistant kayıtlarıyla çift sayım riski yok. |
| `atis-latch`, `mode`, `queue-operation`, `permission-mode`, `system`, `cost-state`, `api-request-shape`, `bridge-session`, `file-history-*`, `pr-link`, `tools-used`, `continued-in`, `agent-color` | toplam ~%11 | Yok sayılır. |
| `last-prompt` | %4,2 | **İstem metni içerir; asla parse edilmez.** |
| `ai-title` | %2,2 | Başlık (kaynak `ai`). |
| `agent-name` | %0,18 | Başlık (kaynak `agent`). |
| `custom-title` | <%0,01 | Başlık (kaynak `custom`, `/rename`). |
| `fork-context-ref` | <%0,01 | Fork edilen bağlam; tuzak 11. |

- **Başlık önceliği:** `custom-title` > `agent-name` > `ai-title`. Aynı kaynaktan gelen başlıklarda en son görülen kazanır. Başlık kayıtları yalnızca ana oturum dosyalarında görüldü. `sessions/*.json` içindeki `name` alanı S4 kapsamındadır (Adım 05). Başlık için içerik okunmaz.
- **`speed`:** Kayıtların ~%82'sinde `"standard"`, kalanında alan yok. `"fast"` gözlemlenmedi; desteklenir ve `Speed::Fast` olarak eşlenir.
- **`inference_geo`:** `global` veya `not_available`. `us` gözlemlenmedi (ADR-025 "Bedel").
- **`requestId` eksikliği:** Çok az sayıda satırda (`< %0,01`) `requestId` yok. Anahtar `(message.id, "")` olarak üretilir. `message.id` eksik satır görülmedi; görülürse anahtar `uuid` hash'inden üretilir ve `fallback_keys` sayacı artar.
- **`cwd`:** Her dosyada en az bir satırda `cwd` var. Yine de `cwd`'siz dosyalar için dizin adından `unresolved:<dizin>` yedeği uygulanır.
- **Compact sınırı (gözlem 2026-11-08, yalnızca anahtar yapısı):**
  - Her compact bir `type: "system"`, `subtype: "compact_boundary"` kaydı bırakır.
  - Kayıttaki `compactMetadata` alanları: `trigger` (`"manual"` ve `"auto"`, ikisi de gözlendi), `preTokens`, `postTokens`, `durationMs`, `cumulativeDroppedTokens`. Hepsi sayıdır ve içerik taşımaz.
  - Compact özeti ayrı bir mesaj kaydıdır. **Konuşma içeriğidir; asla parse edilmez.**
  - Kayıtta `uuid`, `sessionId`, `timestamp` ve `isSidechain` var. `--resume` ile açılan oturum, eski oturumun satırlarını (compact sınırları dahil) aynı `uuid` ile yeni dosyaya kopyalar (tuzak 11). Bu yüzden sayım `uuid` ile tekilleştirilir ve kayıt, kendi `sessionId`'sinin oturumuna sayılır, kopyalandığı dosyanın oturumuna değil (Adım 12n, ADR-054).
  - Sidechain ve subagent dosyalarındaki compact sınırları ana oturumun sayısına girmez.
- **Otomatik compact ayarı (belge doğrulaması 2026-11-08, Adım 12n):**
  - Transcript'te ve statusline payload'ında yok.
  - Ayar anahtarları: `autoCompactEnabled` (bool), `autoCompactWindow` (token, 100k–1M ya da `"auto"`), `modelSettings.<model>.autoCompactWindow` (aynı dosyada üst düzey değeri ezer).
  - Dosyalar, en yüksek öncelikten: managed (`%ProgramFiles%\ClaudeCode\managed-settings.d\*.json` ters alfabetik sırayla, sonra `managed-settings.json`), `<proje>/.claude/settings.local.json`, `<proje>/.claude/settings.json`, `<config>/settings.json`.
  - Ortam değişkenleri: `DISABLE_AUTO_COMPACT=1` ve `DISABLE_COMPACT=1` otomatik compact'ı kapatır; `CLAUDE_CODE_AUTO_COMPACT_WINDOW` (`200000`, `200k`, `1M`) bütün pencere ayarlarını ezer. Ayar dosyalarının `env` blokları, statusline alt sürecinin ortamına zaten girer.
  - Pencere modelin bağlam penceresiyle sınırlanır.
  - TokenRadar'ın göremediği kaynaklar: kayıt defteri ve sunucu tarafı policy'ler, Claude Code'un `--autocompact` ve `--settings` bayrakları.
  - Tetiklenme pencerenin kendisinde olmaz. Gözlemde otomatik compact'ların `preTokens / autoCompactWindow` oranının medyanı ≈0,90 çıktı; Claude Code belgelenmemiş bir pay düşüyor. **Bu oran gösterilmez** (kullanıcı kararı, ADR-054); gösterilen değer yalnızca config değeridir.
  - `~/.claude.json` içindeki `autoCompactOffer` ve `autoCompactWindowsCache` iç durumdur; kullanılmaz.


---

## S4 — Canlı oturum dosyaları (`<config>/sessions/`)

```jsonc
// sessions/6728.json   (dosya adı = pid; yanında <pid>.<hash>.key dosyası bulunur — OKUNMAZ)
{
  "pid": 6728, "sessionId": "a813d09f-…", "cwd": "D:\\Projects\\…",
  "startedAt": 1793046978868, "updatedAt": 1793047433375,
  "version": "2.1.310", "kind": "interactive", "entrypoint": "cli",
  "name": "tokenradar-a6", "nameSource": "derived",
  "status": "busy",                      // busy | idle (gözlenen)
  "statusUpdatedAt": 1793047433375,
  "messagingSocketPath": "\\\\.\\pipe\\LOCAL\\cc-msg-…"   // KULLANILMAZ
}
```

- Süreç çöktüğünde dosya geride kalabilir. Bu yüzden **pid canlılığı** (ve mümkünse `procStart` eşleşmesi) doğrulanmalı.
- `.key` dosyaları ve `messagingSocketPath` Claude Code'un iç IPC mekanizmasıdır; **dokunulmaz**.

**Adım 05 bulguları (Claude Code 2.1.311, gerçek veri):**
- `procStart`, **ondalık string** olarak yazılmış bir FILETIME'dır (100 ns, 1601 tabanlı; ör. `"134375564581785791"`). Değer, `GetProcessTimes` ile alınan süreç oluşturma zamanına **tik tik eşit** çıktı. Parser sayı ve string biçimini birlikte kabul eder; karşılaştırmada 1 ms tolerans vardır. `procStart` yoksa oluşturma zamanının `startedAt`'ten en fazla 10 dakika önce olması aranır (gözlenen fark ~1,7 s).
- Planda olmayan alanlar: `procStart`, `pidDomain` (`win32:<kullanıcı>`), `peerProtocol`, `peerFeatures`, `nameSince`. `pidDomain` yerel platform önekiyle (`win32`) başlamıyorsa dosya atlanır; başka bir ad alanının pid'i yerelde doğrulanamaz (WSL, v0.3). Kullanıcı adı kısmı okunmaz ve saklanmaz.
- Çıkmış ama başka bir sürecin handle'ı yüzünden hâlâ açılabilen süreçler `GetExitCodeProcess` ile ayıklanır (`STILL_ACTIVE` değilse ölüdür).
- Normal kapanışta Claude Code dosyayı siler; watcher bunu anında görür. Çökme sonrası kalan dosyalar, liste boş değilken 15 s'de bir yapılan canlılık kontrolüyle düşer.
- `name` alanı, `nameSource: "derived"` ile cwd'den türetilmiş kısa bir ad taşır; `LiveSession.name` olarak gösterilir. Başlık önceliğine (`TitleSource`) eklenmedi.

## S5 — Kimlik bilgisi meta verisi

`.credentials.json` → `claudeAiOauth`: `accessToken`, `refreshToken`, `expiresAt`, `refreshTokenExpiresAt`, `scopes`, `subscriptionType` (örneğin `max`), `subscriptionTypeSource`, `rateLimitTier` (örneğin `default_claude_max_20x`).

- Plan algılaması için yalnızca `subscriptionType` ve `rateLimitTier` okunur. Bunun için onay gerekmez, çünkü token'a dokunulmuyor.
- `accessToken` yalnızca S2 onayı varsa, istek anında okunur. `refreshToken` **hiçbir koşulda** okunmaz; parser bu alanı atlar.
- macOS'ta (v0.5) bu bilgiler Keychain'deki "Claude Code-credentials" kaydında tutulur.

## S6 — Codex (v0.4)

`~/.codex/sessions/YYYY/MM/DD/rollout-<ts>-<uuid>.jsonl` dosyalarındaki `token_count` olayları limit bilgisini **doğrudan** içerir:

```jsonc
"rate_limits": {
  "limit_id": "codex",
  "primary":   { "used_percent": 64.0, "window_minutes": 300,   "resets_at": 1782853839 },   // 5 saat
  "secondary": { "used_percent": 10.0, "window_minutes": 10080, "resets_at": 1783440639 },   // 7 gün
  "credits": null, "plan_type": "plus", "rate_limit_reached_type": null
}
```

Codex tarafında API çağrısı gerekmez, limit verisi yerel loglarda. `~/.codex/archived_sessions/` dizini ve `*.sqlite` dosyaları da var; Adım 20'de incelenecek.

Ek gözlemler (2026-10-27, Codex CLI 0.142.4, yalnızca anahtar adları incelendi):

- Satır zarfı `{timestamp, type, payload}` biçimindedir. İlgili satırlar: `session_meta` (dosya başına bir kez; `id`, `cwd`, `git`, `cli_version`, `originator`), `turn_context` (`model`, `effort`, `cwd`), `event_msg` + `payload.type = "token_count"` (`info.total_token_usage` / `info.last_token_usage`: `input_tokens`, `cached_input_tokens`, `output_tokens`, `reasoning_output_tokens`, `total_tokens`).
- Oturum adları `~/.codex/session_index.jsonl` dosyasındadır (`{id, thread_name, updated_at}`).
- `session_meta.base_instructions` alanı ve `response_item` satırları içerik taşır; **okunmaz**. `auth.json` **okunmaz**; plan bilgisi `rate_limits.plan_type` alanından gelir.
- Tam alan listesi ve açık sorular: [Adım 20](plan/20-codex.md).

---

## Terminal ortamı, fontlar ve terminal ayarları (Adım 12o)

Kullanım verisi değil. Nerd Font yardımcısının okuduğu ve (onayla) yazdığı yerler. Ayrıntılar ve kurallar: ADR-055.

- **Terminal türü (statusline alt sürecinin ortamı):**
  - Claude Code statusline komutuna kendi ortamını geçirir. Windows Terminal'de `WT_SESSION` (bir GUID) gelir (2026-11-08 gözlemi, 12c'deki `NO_COLOR` gibi).
  - VS Code'un entegre terminali `TERM_PROGRAM=vscode` koyar. VS Code bir WT sekmesinden başlatıldıysa `WT_SESSION`'ı da devralır; bu yüzden VS Code işareti önce bakılır.
  - Yalnızca değişkenin var olup olmadığına bakılır; değer saklanmaz, gönderilmez, loglanmaz.
- **Font dosyaları:** `C:\Windows\Fonts` ve `%LOCALAPPDATA%\Microsoft\Windows\Fonts`. Yalnızca `name`, `cmap`, `hhea`, `hmtx` tabloları okunur; TTC'ler desteklenir. Font kayıt defteri taranmaz.
- **Kod noktaları:** U+E0A0 (Powerline dal), U+F418 (`oct-git_branch`, Nerd Fonts ≥ 3.0), U+EE00 (`extra-progress_empty_left`, Nerd Fonts ≥ 3.4). Cascadia Mono, Cascadia Code ve Consolas'ta üçü de yok. Microsoft'un "Cascadia Code NF"si U+F418 içerir, U+EE00 içermez.
- **CaskaydiaMono Nerd Font Mono v3.5.1:**
  - Typographic family (ID 16) "CaskaydiaMono Nerd Font Mono", legacy family (ID 1) "CaskaydiaMono NFM", tam adlar "CaskaydiaMono NFM Regular" vb. Kayıt defteri değeri tam addan türer: `CaskaydiaMono NFM Regular (TrueType)`.
  - WebView2 (Chromium) iki aile adını da çözüyor (2026-11-09 ölçümü). Ayarlara ID 16 adı yazılır.
- **Yeni kurulan font ve çalışan programlar:** Chromium tabanlı süreçler (TokenRadar'ın WebView'u, VS Code) yalnızca başlarken kurulu olan fontları görüyor. `AddFontResourceW` ve `WM_FONTCHANGE` yetmiyor; süreç yeniden başlayınca font çözülüyor (2026-11-09, canvas ölçümü). Windows Terminal için gözlem açık.
- **Windows Terminal ayarı:**
  - Yollar: `%LOCALAPPDATA%\Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json`, aynı yolun `Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe` hali ve paketsiz kurulum için `%LOCALAPPDATA%\Microsoft\Windows Terminal\settings.json`.
  - JSONC: dosya bir yorum satırıyla başlar, sondaki virgüller olabilir.
  - Font `profiles.defaults.font.face`; eski anahtar `fontFace` okunur, yazılmaz. Profiller kendi `font.face`'leriyle `defaults`'u ezer. Eski biçimde `profiles` bir dizidir ve `defaults` yoktur.
  - Font yazılmamışsa WT "Cascadia Mono" ile çizer.
- **VS Code ayarı:** `%APPDATA%\Code\User\settings.json` ve `%APPDATA%\Code - Insiders\User\settings.json`. JSONC. Terminal fontu `terminal.integrated.fontFamily` (CSS listesi). Yoksa terminal `editor.fontFamily`'yi kullanır; o da yoksa Windows varsayılanı `Consolas, 'Courier New', monospace`'tir. Çizilen font, listede kurulu olan ilk ailedir.

---

## Kaynak füzyonu (özet)

Ayrıntılar [architecture.md §7](architecture.md#7-limit-modeli-ve-kaynak-füzyonu) içinde.

- Her limit gözlemi bir `LimitSnapshot { account, limit_kind, scope, percent, resets_at, source, observed_at }` olarak saklanır.
- **Güncel değer kuralı:** aynı limit için en yeni gözlem öndedir (kaynağı, penceresi ve zamanı gösterilir). Gözlemler 30 saniye içinde çakışırsa öncelik **S1 > S2 > tahmin** sırasıyla belirlenir.
- **Yüzde (ADR-060):** aynı penceredeki gerçek okumaların alt sınırlarının en büyüğüdür: S1 `n` → `[n, n+1)`, S2 `m` → `[m−0,5, m+0,5)`. Pratikte `max(S1, S2)`. Daha yeni bir okuma bu sınırla çelişirse sınır o okumadan yeniden başlar. Yalnızca bellekte; snapshot'lar ham kalır.
- `weekly_scoped` limitleri ve yüzey kırılımı yalnızca S2'den gelir. S2 kapalıysa bu bilgiler UI'da "kullanılamıyor (API onayı gerekli)" olarak gösterilir.
