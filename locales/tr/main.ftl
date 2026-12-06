# Ana pencere (Adım 15): navigasyon, sayfa başlıkları ve sayfaların boş durumları.

main-nav = Sayfalar
main-nav-overview = Genel Bakış
main-nav-windows = Pencereler
main-nav-sessions = Oturumlar
main-nav-projects = Projeler
main-nav-patterns = Örüntüler
main-nav-settings = Ayarlar
main-nav-back = Geri

## Ayrıntı sayfasındaki "Geri", kullanıcının geldiği sayfaya döner (Adım 18e).

back-to-overview = Genel Bakış'a dön
back-to-windows = Pencerelere dön
back-to-sessions = Oturumlara dön
back-to-projects = Projelere dön
back-to-patterns = Örüntülere dön
# $name projenin ya da oturumun adıdır.
back-to-project = { $name } projesine dön
back-to-session = { $name } oturumuna dön
back-to-project-item = Projeye dön
back-to-session-item = Oturuma dön
back-to-window = Pencereye dön
# Pencere başlığı: $page sayfanın adıdır.
main-title = { $page } – TokenRadar
main-loading = Yükleniyor…
main-load-failed = Bu sayfa yüklenemedi.
main-retry = Yeniden dene

## Tazelik ve hatalar (Adım 18f)

# Sayfa başlığının yanında. $at bir saattir ("14:32") ya da gün ve saattir ("Pzt 14:32").
main-refreshed = Yenilendi { $at }
main-refreshed-tip = Bu sayfanın verisini en son okuduğu an. Limit okumalarının ne kadar eski olduğu Genel Bakış'taki kaynak rozetindedir.
main-refresh = Şimdi yenile
main-refresh-failed = Yenilenemedi; eski veri gösteriliyor
main-section-failed = Bu bölüm yüklenemedi.
main-more-failed = Sonraki satırlar yüklenemedi.
# Adım 18h: liste özetleri, liste sonu, kopyalama düğmeleri.
main-list-end = Listenin sonu
main-summary-tip = Bu filtrelerin listelediği her şeyin toplamı; yalnızca yüklenen satırların değil. Aynı filtrelerle dışa aktarılan dosya da aynı toplamı verir.
# $count biçimlenmiş, kısaltılmış olabilen bir sayıdır ("1,2 Mn").
main-tokens = { $count } token
main-tokens-total = Toplam { $count } token
main-copied = Kopyalandı
main-copy-failed = Kopyalanamadı
# Eski bir kalibrasyonla hesaplanmış değerin yanında.
main-stale = yeniden hesaplanıyor
main-stale-tip = Eski bir kalibrasyonla hesaplandı. Arka plandaki bir tur 15 dakika içinde yeniden hesaplar.
main-dim-tip = Düşük güven: kalibrasyon henüz yeterince iyi değil ya da ölçüm yok.
# API fiyatıyla hesaplanmış maliyetin sütun başlığı; ipucu bunun fatura olmadığını söyler.
main-cost = API karşılığı
main-cost-tip = API fiyatlarıyla hesaplanır; fatura değildir.

## Sonraki bir sürümde gelecek sayfalar.


## Grafikler

# Yüzde grafiğinin ekran okuyucu özeti. $name limit, $pct son değeridir.
chart-alt = { $name }, son 7 gün, son değer { PCT($pct) }
chart-empty = Bu aralıkta henüz okuma yok.
# Açıklama ve ipucu: limitine ulaşmış pencere.
chart-hit-limit = Limite ulaşıldı
chart-spans = Oturumlar
# İpucunun son satırı: tıklama, imlecin altındaki limit penceresini açar.
chart-band-open = Pencereyi açmak için tıklayın
chart-select-keys = Sol ve sağ oklar imleci taşır (Page Up ve Page Down bir gün). Aralık seçmek için Shift'i basılı tutun; Enter aralığı açıklar, Escape seçimi kaldırır. Fareyle sürükleyerek de seçebilirsiniz.
explain-label = Seçili aralığın açıklaması
explain-hint = Bir aralığı açıklamak için grafikte sürükleyin
explain-error = Bu aralık açıklanamadı.
explain-clear = Seçimi kaldır
explain-points = { $delta } puan
explain-change = { $name } { $from } → { $to } ({ $delta })
explain-change-reset = { $name } { $delta }, reset dahil
explain-gap = { $name }: değişim yok ({ $reason })
explain-gap-start = başta okuma yok
explain-gap-end = sonda okuma yok
explain-gap-before-reset = reset öncesinde okuma yok
explain-cost = { $cost } API karşılığı
explain-previous-week = Geçen hafta
explain-previous = { $week }, aynı dilim: { $delta }
explain-previous-gap = { $week }, aynı dilim: değişim yok (okuma eksik)
explain-none = Bu aralıkta Claude Code oturumu yok.
explain-sessions = Bu aralığın en pahalı oturumları
explain-all = Bu aralıktaki tüm oturumlar ({ $n }) →
explain-note = Yalnızca bu bilgisayardaki Claude Code oturumları. Limitler tam sayı olduğundan değişim 1 puan sapabilir.
chart-span-share = Haftalık limitteki payı
# Şeritteki bir oturumun ekran okuyucu adı. $value payıdır.
chart-span-alt = { $name }: { $value }

## Genel Bakış (Adım 15b)

overview-now = Şimdi
overview-calibration = Kalibrasyon: { $level ->
        [high] yüksek
        [medium] orta
       *[low] düşük
    } güven
overview-calibration-tip = Kullanımın bu limite nasıl sayıldığı { $n } aralıktan öğrenildi.
overview-calibration-none = Kalibrasyon henüz yok
overview-calibration-drift = { $dir ->
        [up] Kullanım haftalık limite artık eskisinden fazla sayılıyor ({ $since } itibarıyla); yeniden öğreniliyor.
       *[down] Kullanım haftalık limite artık eskisinden az sayılıyor ({ $since } itibarıyla); yeniden öğreniliyor.
    }
overview-estimates-only = Yalnızca tahmini değerler var. Ölçülen değerler için statusline köprüsünü kurun ya da API erişimine izin verin.
# Grafiğin altındaki oturum şeridinin açıklaması.
overview-spans-note = Alttaki çizgiler haftalık limitte en büyük paya sahip 5 oturum: ne zaman çalıştıkları ve payları. Tıklayınca oturum açılır.

overview-week = Bu hafta
# $at hafta penceresinin başladığı yerel gün ve saattir ("Çar 11:00").
overview-week-since = Hafta başlangıcı { $at }
overview-week-rolling = Haftalık pencere bilinmiyor; son 7 gün
overview-cost = API karşılığı maliyet
overview-cost-value = ${ NUM($usd, 2) }
overview-cost-tip = API fiyatlarıyla hesaplanır; fatura değildir.
overview-change = { $dir ->
        [up] ▲ { PCT($pct) }
        [down] ▼ { PCT($pct) }
       *[flat] Değişmedi
    }
overview-change-basis = geçen haftanın aynı anına göre
overview-change-none = Karşılaştıracak geçen hafta yok
overview-previous = Geçen haftanın tamamı: ${ NUM($usd, 2) }
overview-tokens = Token
overview-token-input = Girdi
overview-token-output = Çıktı
overview-token-cache-read = Cache okuma
overview-token-cache-write = Cache yazma
# Kısaltılmış sayı: $unit büyüklüktür.
overview-count = { $unit ->
        [k] { NUM($n, 1) } bin
        [m] { NUM($n, 1) } Mn
        [b] { NUM($n, 1) } Mr
       *[one] { NUM($n, 0) }
    }
chart-axis-count = { $unit ->
        [k] { NUM($n, $d) } bin
        [m] { NUM($n, $d) } Mn
        [b] { NUM($n, $d) } Mr
       *[one] { NUM($n, 0) }
    }
overview-models = Model karışımı
overview-model-rest = Diğer modeller
overview-week-empty = Bu hafta henüz kullanım yok.

overview-top = En çok tüketenler
overview-top-sessions = Oturumlar
overview-top-projects = Projeler
overview-top-share = Haftalık limitteki payı
overview-top-cost = Bu haftaki API karşılığı maliyet
overview-top-trend = Bu haftanın günlerine göre maliyet
overview-top-all-sessions = Bu haftanın tüm oturumları
overview-top-all-projects = Bu haftanın tüm projeleri
overview-learning = Paylar şimdilik maliyete oranla dağıtılıyor ve yaklaşıktır. Kalibrasyon güveni orta olunca kesinleşir. Şu an { $level ->
        [high] yüksek
        [medium] orta
       *[low] düşük
    } güven, { $n } aralık.
overview-learning-none = Paylar şimdilik maliyete oranla dağıtılıyor ve yaklaşıktır. Kalibrasyon öğrenilince kesinleşir.
overview-learning-no-week = Haftalık pencere bilinmediği için pay yok; sıralama maliyete göre.
overview-stale = Paylar eski bir kalibrasyonla hesaplandı; arka planda yenileniyor.

overview-other = Diğer kullanım
overview-other-body = Bu bilgisayardaki Claude Code dışındaki kullanım: claude.ai, Desktop, Cowork ya da başka bir bilgisayar.
overview-other-ours = Bizim tahminimiz
overview-other-ours-value = Haftalık limitin { TR_SUFFIX(PCT($pct), "poss") }
overview-other-ours-share = Toplam kullanımın { TR_SUFFIX(PCT($pct), "poss") }
overview-other-api = Anthropic'in kırılımı
overview-other-none = Kendi tahminimiz kalibrasyon güveni orta olunca hesaplanır.
overview-other-no-breakdown = Kırılım yalnızca kullanım API'si açıkken gelir.
overview-other-suspect = Tahminimiz kırılımdan 10 puandan fazla düşük. Kalibrasyon bu bilgisayardaki kullanımı fazla sayıyor olabilir.
overview-other-excess = Tahminimiz kırılımdan yüksek. Başka bir bilgisayardaki Claude Code da burada "Diğer" olarak görünür.
overview-surface-claude-code = Claude Code
overview-surface-chat = claude.ai
overview-surface-cowork = Cowork
overview-surface-other = Diğer

overview-plan = Plan değeri
overview-plan-month = Bu ay API karşılığı
overview-plan-fee = { $source ->
        [user] Plan ücreti (sizin girdiğiniz)
       *[table] Plan ücreti ({ $plan })
    }
overview-plan-usd = ${ NUM($usd, 2) }
overview-plan-ratio = ×{ NUM($x, 1) }
overview-plan-ratio-label = Ücretin katı
overview-plan-note = Bu sayılar bilgi amaçlıdır: API fiyatlarıyla hesaplanır, faturanız değildir.
overview-plan-no-fee = Bu planın ücreti bilinmiyor. Ayarlardan girebilirsiniz.
overview-plan-elapsed = Ayın { TR_SUFFIX(PCT($pct), "poss") } geçti
overview-plan-previous = Geçen ay ×{ NUM($x, 1) } (${ NUM($usd, 2) })
overview-plan-edit = Plan ücretini düzenle

## Oturumlar (Adım 16a)

sessions-filters = Filtreler
sessions-search = Oturumlarda ara
sessions-search-placeholder = Ad, proje, dal ya da oturum kimliği
sessions-range = Zaman aralığı
sessions-range-today = Bugün
sessions-range-7d = 7 gün
sessions-range-30d = 30 gün
sessions-range-all = Tümü
sessions-range-custom = Özel
# Bir bağlantının kurduğu aralık: belli bir andan şimdiye. $at yerel gün ve saattir.
sessions-range-since = { TR_SUFFIX($at, "abl") } beri
sessions-range-since-clear = Bu aralığı kaldır
sessions-slot = { $day } { $from }–{ $to }
sessions-slot-daily = Her gün { $from }–{ $to }
sessions-slot-tip = Yalnızca haftanın bu saatindeki (yerel saat) kullanım sayılır; liste ısı haritasındaki hücreyle aynı toplamı verir. Etki sütunu gizlidir: bir oturumun haftalık payı saatlere bölünemez.
sessions-slot-clear = Saat filtresini kaldır
sessions-span-tip = Yalnızca bu gündeki (ya da haftadaki) kullanım sayılır; liste etkinlik çubuğuyla aynı toplamı verir. Etki sütunu gizlidir: bir oturumun haftalık payı günlere bölünemez.
sessions-span-clear = Gün filtresini kaldır
sessions-branch-tip = Son görülen git dalı tam olarak bu olan oturumlar.
sessions-branch-clear = Dal filtresini kaldır
branch-none = Dal yok
branch-none-tip = Git deposu dışında ya da ayrık HEAD.
sessions-from = Başlangıç
sessions-to = Bitiş
sessions-project = Proje
sessions-project-all = Tüm projeler
sessions-project-none = Eşleşen proje yok.
sessions-project-unknown = Bilinmeyen proje
sessions-model = Model
sessions-model-all = Tüm modeller
sessions-live = Yalnızca çalışanlar
sessions-sort = Sıralama
sessions-sort-last-active = Son etkinlik
sessions-sort-duration = Etkin süre
sessions-sort-cost = Maliyet
sessions-sort-tokens = Token
sessions-sort-impact = Etki
sessions-list = Oturumlar
sessions-col-name = Oturum
sessions-col-last = Son etkinlik
sessions-col-duration = Etkin süre
# Adım 18k (ADR-081): etkin sürenin neyi saydığı.
sessions-active-tip = Oturumda ya da alt ajanlarında kullanım olan 5 dakikalık dilimler; her dilim bir kez sayılır. Aradaki boş zaman sayılmaz.
# $span ilk ve son etkinlik arasındaki süredir.
sessions-active-row-tip = İlk ve son etkinlik arası: { $span }
sessions-requests = { NUM($n, 0) } istek
sessions-col-models = Modeller
sessions-col-cost = Maliyet
sessions-col-tokens = Token
sessions-col-impact = Etki
sessions-col-subagents = Alt ajanlar
sessions-col-subagents-short = Ajan
sessions-running = Çalışıyor
sessions-ago = { DUR($ms) } önce
sessions-just-now = Az önce
# $start ve $end yerel gün ve saattir.
sessions-times-tip = Başlangıç { $start }, son etkinlik { $end }
sessions-count = { NUM($n, 0) } oturum
sessions-range-swapped = Başlangıç bitişten sonraydı; günler yer değiştirdi.
sessions-usd = ${ NUM($usd, 2) }
sessions-impact-weekly = Bu aralıkta haftalık limitteki pay. Kullanımdan bölüştürülür, bu yüzden tahmindir.
sessions-impact-session = Bu aralıkta 5 saatlik pencerelerdeki payların toplamı.
sessions-impact-dim = Düşük güven: kalibrasyon hâlâ öğreniyor.
sessions-deleted = Transcript silindi
sessions-deleted-tip = Claude Code bu oturumun transcript dosyasını sildi. Daha önce kaydedilen toplamlar duruyor.
sessions-loading-more = Daha fazla oturum yükleniyor…
sessions-empty = Bu aralıkta oturum yok
sessions-empty-body = Claude Code kullanım yazar yazmaz oturumlar burada görünür.
sessions-empty-filtered = Bu filtrelere uyan oturum yok
sessions-empty-filtered-body = Daha uzun bir zaman aralığı seçin ya da aramayı temizleyin.
sessions-clear = Filtreleri temizle

## Oturum ayrıntısı (Adım 16a)

session-back = Oturumlara dön
session-breadcrumb = Konum
session-open-project = Projeyi aç
session-not-found = Bu oturum artık veritabanında yok.
# $level Claude Code'un /effort değeridir; bilinmeyen değerler olduğu gibi gösterilir.
session-effort = Efor: { $level ->
        [low] düşük
        [medium] orta
        [high] yüksek
        [xhigh] çok yüksek
       *[other] { $level }
    }
session-fast = Hızlı mod
session-fast-tip = Bu oturumda en az bir istek hızlı modda çalıştı.
session-chart = Zaman içinde
# $ms bir çubuğun kapsadığı süredir.
session-chart-bucket = Bir çubuk { DUR($ms) }
# $total biçimlendirilmiş maliyettir ("$4.20").
session-chart-alt = Bu oturum zaman içinde: model ailesine göre yığılmış maliyet, ana oturumun bağlamı ve alt ajanları. Toplam { $total }.
session-chart-empty = Bu oturum için kaydedilmiş maliyet yok.
session-chart-other = Diğer modeller
session-chart-window = Limit penceresi
session-chart-keys = Dilim dilim okumak için sol ve sağ ok tuşlarını, uçlar için Home ve End'i, çalışan bir alt ajana gitmek için Enter'ı kullanın.
session-chart-context = Bağlam
session-chart-context-carried = Bağlam (son istek)
session-chart-context-tip = Ana oturumun her çubuktaki son isteğiyle gönderdiği token: girdi ve önbellek. Ölçümdür; isteksiz çubuklarda önceki değer sürer.
session-chart-context-pruned = Bağlam gösterilemiyor: bu oturumun ham olayları saklama süresini geçti.
session-chart-context-partial = Bağlam çubuklardan sonra başlıyor: en eski ham olaylar saklama süresini geçti.
session-chart-compact-auto = Oto compact
session-chart-compact-manual = Elle compact
session-chart-agents-more = ve { $n } alt ajan daha
session-chart-agents-untimed = Zamanı bilinmeyen { $n } alt ajan çizilmedi
session-compacts = Compact
session-compacts-tip = Ana oturumun bağlamının kaç kez sıkıştırıldığı: otomatik ya da /compact ile.
session-impact = Limit payları
session-impact-window = Pencere
session-impact-share = Pay
session-impact-peak = Tepe
session-impact-hit = Limite takıldı mı
session-impact-yes = Evet
session-impact-no = Hayır
session-impact-unknown = Bilinmiyor
session-impact-estimated = Tahmini pencere, ölçüm yok.
session-impact-empty = Bu oturum bilinen bir limit penceresine denk gelmedi.
session-impact-note = Paylar kullanımdan bölüştürülür ve ≈ ile gösterilir; soluk değerlerin güveni düşüktür.
session-subagents = Alt ajanlar
session-subagents-empty = Alt ajan yok.
session-subagent-untitled = Adsız alt ajan
session-cache = Cache
session-cache-hit = İsabet oranı
session-cache-write-5m = 5 dk cache yazma
session-cache-write-1h = 1 sa cache yazma
session-cache-savings = Tasarruf
session-cache-savings-value = ≈${ NUM($usd, 2) }
session-cache-savings-tip = Cache'ten okunanlar düz girdi olarak API fiyatıyla ne tutardı, eksi gerçekte ne tuttu.
session-meta = Ayrıntılar
session-branch = Git dalı
session-version = Claude Code sürümü
session-entrypoint = Başlatıldığı yer
session-dirs = Klasörler
session-dirs-none = Kayıtlı klasör yok. Klasörler ve efor yalnızca bu sürüm ilk okuduğunda transcript'i hâlâ diskte olan oturumlar için bilinir.
session-open-dir = Klasörü aç
session-dir-missing = Bu klasör artık yok.
session-dir-failed = Klasör açılamadı.
session-tokens = Token
# Adım 18h. $at yerel gün ve saattir.
session-started = Başlangıç { $at }
session-last = son etkinlik { $at }
session-id = Oturum kimliği
session-copy-id = Kimliği kopyala
session-copy-resume = Devam komutunu kopyala
# $command kopyalanan komuttur.
session-copy-resume-tip = "{ $command }" kopyalanır. Oturumun klasöründe çalıştırın: Claude Code oturumları klasöre göre bulur.
session-models = Modeller
session-model = Model
session-efforts = Efor
# $first ve $last yerel gün ve saattir.
session-seen = ilk { $first }, son { $last }

## Projeler (Adım 16b)

projects-search = Projelerde ara
projects-search-placeholder = Ad ya da yolun bir parçası
projects-group = Klasöre göre grupla
projects-hide-temp = Geçici dizinleri gizle
projects-sort-last-active = Son etkinlik
projects-sort-cost = Maliyet
projects-sort-impact = Haftalık etki
projects-sort-sessions = Oturum sayısı
projects-hidden = Geçici dizinlerdeki { NUM($n, 0) } proje gizli.
# Özet satırının bir parçası; ardından "Göster" bağlantısı gelir.
projects-hidden-part = geçici dizinlerde { NUM($n, 0) } gizli
projects-show-temp = Göster
projects-list = Projeler
projects-tree = Klasöre göre projeler
projects-col-name = Proje
projects-col-path = Yol
projects-col-sessions = Oturum
projects-col-last = Son etkinlik
projects-col-cost = Maliyet
projects-col-weekly = Haftalık ort.
projects-col-trend = 8 hafta
projects-weekly-tip = Haftalık limitten ortalama pay: projenin bu aralıktaki her haftalık pencereden aldığı pay, pencere sayısına bölünür. Kullanımdan bölündüğü için tahmindir.
projects-trend-tip = Son 8 haftanın haftalık maliyeti, toplam ${ NUM($usd, 2) }
# A weekly share averaged per weekly window.
projects-per-week = { $value }/hafta
projects-count = { NUM($n, 0) } proje
projects-expanded = açık
projects-collapsed = kapalı
projects-open-all = Tümünü aç
projects-close-all = Tümünü kapat
projects-loading = Projeler yükleniyor…
projects-empty = Bu aralıkta proje yok
projects-empty-body = Claude Code bir klasörde kullanım yazdığı anda projeler burada görünür.
projects-empty-filtered = Bu filtrelere uyan proje yok
projects-empty-filtered-body = Daha uzun bir zaman aralığı seçin, aramayı temizleyin ya da geçici dizinleri gösterin.

## Proje ayrıntısı (Adım 16b)

project-back = Projelere dön
project-not-found = Bu proje artık veritabanında yok.
project-weekly-average = Haftalık ortalama
project-copy-path = Yolu kopyala
project-weeks = Haftalık etki
project-weeks-empty = Henüz kayıtlı haftalık pencere yok.
project-weeks-note = Her haftalık pencereden alınan pay, kullanımdan bölünür (≈). Kesikli çubuklar tahmini pencerelerdir.
project-weeks-by-cost = Henüz pay yok: kalibrasyon hâlâ öğreniyor. Çubuklar her haftanın maliyetini gösterir.
project-activity = Etkinlik
project-activity-metric = Ölçü
project-activity-empty = Bu aralıkta kullanım yok.
project-activity-note-day = Her gün bir çubuk. Bir güne tıklayınca aşağıdaki liste yalnızca o günün oturumlarını gösterir.
project-activity-note-week = 92 günden uzun aralıklarda her hafta (pazartesiden pazara) bir çubuk. Bir haftaya tıklayınca aşağıdaki liste yalnızca o haftanın oturumlarını gösterir.
project-activity-idle = Kullanım yok
project-activity-total = Toplam
project-activity-click = Oturumları süzmek için tıklayın
project-activity-alt-day = Bu projenin gün başına kullanımı, model ailesine göre yığılmış. Toplam { $total }.
project-activity-alt-week = Bu projenin hafta başına kullanımı, model ailesine göre yığılmış. Toplam { $total }.
project-activity-keys = Çubuk çubuk okumak için sol ve sağ ok tuşlarını, oturumları o çubuğa süzmek için Enter'ı kullanın.
project-side-failed = Bu bölüm yüklenemedi. Bir sonraki güncellemede yeniden denenecek.
project-branches = Dallar
project-branch = Dal
project-branches-other = Diğer { $n } dal
project-branches-note = Dal, oturumun son görülen dalıdır; oturum içinde dal değişirse maliyetin tamamı son dala yazılır.
project-branches-empty = Bu aralıkta oturum yok.
project-branch-filter = Yalnızca bu dalın oturumlarını listele
project-branch-clear = Bütün dalları yeniden göster
project-week-estimated = tahmini pencere
project-models-empty = Kayıtlı kullanım yok.
project-top = En pahalı oturumlar
project-top-empty = Oturum yok.
project-sessions = Oturumlar

## Pencereler (Adım 17a)

span-4w = 4 hafta
span-12w = 12 hafta
span-all = Tümü
span-custom = Özel
windows-tabs = Görünüm
windows-tab-weeks = Haftalık döngüler
windows-tab-strip = 5 saatlik pencereler
windows-tab-list = Liste
windows-limit = Limit
windows-limit-all = Tüm limitler
windows-filters = Pencere filtreleri
windows-empty = Bu aralıkta pencere yok.
windows-col-week = Hafta
windows-col-days = Günler
windows-col-peak = Tepe
windows-col-hit = Limite takıldı
windows-col-projects = En çok etkileyen projeler
windows-col-surfaces = Anthropic'in kırılımı
windows-col-start = Başlangıç
windows-col-end = Bitiş
windows-col-limit = Limit
windows-col-sessions = Oturum
windows-col-cost = Maliyet
windows-col-other = Diğer
windows-hit-no = Hayır
windows-hit-unknown = Bilinmiyor
windows-estimated = Tahmini
windows-open = Sürüyor
windows-limit-five = 5 saatlik pencere
windows-days-note = Günler, sıfırlanmadan başlayan 24 saatlik dilimlerdir. Değerleri bu bilgisayardaki Claude Code kullanımının ≈ tahminidir ve "Diğer"i içermez; bu yüzden toplamları tepe değerin altında kalabilir.
windows-days-by-cost = Henüz güvenilir bir kalibrasyon yok, bu yüzden günler maliyeti gösteriyor.
windows-days-scale = En yüksek çubuk { $value }.
windows-day-tip = { $when } · { $value } · { $cost }
windows-day-future = { $when } · henüz gelmedi
windows-day-future-short = Henüz gelmedi
windows-day-share = Haftalık pay
windows-day-open = Bu günün oturumları için tıklayın
windows-days-keys = Sol ve sağ oklar haftanın günleri arasında gezinir; Enter o günün oturumlarını açar.
windows-project-none = Proje yok
windows-strip-none-title = Bu hesapta 5 saatlik pencere yok
windows-strip-none-body = Doğrulanmış Ultra hesaplarında yalnızca haftalık limitler var. Onları haftalık döngüler gösteriyor.
windows-strip-legend = Dolgu tepe değeri gösterir. Kırmızı kenarlık pencerenin limite takıldığını, kesikli kenarlık tahmini olduğunu söyler.
windows-strip-days = Günler
windows-block-tip = { $from }–{ $to } · tepe { $peak }{ $hit ->
    [yes] {" "}· limite takıldı
   *[no] {""}
}
window-close = Kapat
window-previous = ← Önceki
window-previous-tip = Aynı limitin bundan önceki penceresi (←)
window-next = Sonraki →
window-next-tip = Aynı limitin bundan sonraki penceresi (→)
# $points: the largest session's ≈ points of the limit (the share table's figure); $top: its part
# of the window's use (Other included) or of its cost.
window-cause = { $unit ->
    [percent] { $name } ≈{ $points } puan aldı, kullanımdaki payı { $top }
   *[cost] { $name }, bu pencerenin maliyetinden { $top } pay aldı
}{ $sessions ->
    [1] .
   *[other] ; en büyük { $sessions } oturum birlikte { $all }.
}
window-curve = Kullanım
window-curve-none = Bu pencerenin okuması yok: kayıtlardan tahmin edildi.
window-contrib = Oturum katkıları
window-contrib-rest = Diğer oturumlar
window-contrib-note = Her oturumun payı, maliyetiyle aynı biçimde zamana yayıldı.
window-contrib-cost = Bu pencerede bölüştürülecek bir yüzde yok, bu yüzden katkılar maliyeti gösteriyor.
window-contrib-empty = Bu pencerede Claude Code kullanımı yok.
window-shares = Paylar
window-share-other = Diğer (claude.ai, Desktop)
window-shares-empty = Henüz atıf yapılmadı.
# Payların altında: Anthropic'in bu penceredeki kırılımı. $pct Claude Code dışındaki paydır.
window-other-breakdown = Anthropic'in kırılımı: Claude Code dışında { PCT($pct) }.
window-shares-dim = Paylar yaklaşıktır: maliyete göre ya da düşük güvenli bir kalibrasyonla bölündü.
window-alerts = Bildirimler
window-alerts-empty = Bu pencere için bildirim yok. Kayıt 30 gün tutulur.
window-alert = { $rule ->
    [threshold] %{ $threshold } aşıldı
    [projection] Limite ulaşacağı öngörüldü
    [final] Limitten önceki son uyarı
    [reset] Limit sıfırlandı
   *[other] { $rule }
}
window-not-found = Bu pencere artık yok.

## Örüntüler (Adım 17a)

patterns-filters = Örüntü filtreleri
patterns-heatmap = Haftanın günü ve saat
patterns-metric = Ölçü
patterns-metric-percent = ≈ % haftalık
patterns-metric-cost = Maliyet
patterns-metric-tokens = Token
patterns-heat-label = Haftanın gününe ve saate göre kullanım, yerel saat
patterns-cell-tip = { $day } { $hour } · toplam { $total } · { $days ->
    [0] etkinlik yok
   *[other] { $days } etkin günde ortalama { $mean }
}
patterns-cell-open = oturumları için tıklayın ya da Enter'a basın
patterns-heat-legend-low = Az
patterns-heat-legend-high = Çok
patterns-percent-none = Henüz güvenilir bir kalibrasyon yok, bu yüzden ≈ % gösterilemiyor. Maliyet ya da token seçin.
patterns-empty = Bu aralıkta kullanım yok.
patterns-percent-note = ≈ %, bu bilgisayardaki kullanımın haftalık kalibrasyonla tahminidir; başka yerdeki kullanım içinde değildir.
patterns-hours = Gün içi dağılım
patterns-weekday = Hafta içi
patterns-weekend = Hafta sonu
patterns-hours-note = Aralıktaki hafta içi ve hafta sonu günlerinin gün başına ortalaması.
patterns-hour-tip = { $hour } · hafta içi { $weekday } · hafta sonu { $weekend }
patterns-hour-busiest = En yoğun:
patterns-hour-open = oturumları için tıklayın
patterns-hour-keys = Sol ve sağ oklar saatler arasında gezinir; Enter o saatin aralıktaki her günde oturumlarını açar.
patterns-risk = Limite takılma riski en yüksek saatler
patterns-risk-none-title = 5 saatlik pencere yok
patterns-risk-none-body = Bu bölüm 5 saatlik pencerelere bakar. Doğrulanmış Ultra hesaplarında yalnızca haftalık limitler var.
patterns-risk-few = Henüz yeterli veri yok: { $min } pencerenin { $n } tanesi var.
patterns-risk-statement = Pencereleriniz en çok { $from }-{ $to } arasında başlayınca limite takılıyor ({ $n } pencerenin { $hit } tanesi).
patterns-risk-flat = Öne çıkan bir başlangıç saati yok: { $n } pencerenin { $hit } tanesi limite takıldı.
patterns-risk-hit = Limite takıldı
patterns-risk-high = %90'a ulaştı
patterns-risk-windows = Tüm pencereler
patterns-risk-tip = { $hour } · { $n } pencere · { $hit } takıldı · { $high } tanesi %90 ve üstü
patterns-risk-scale = En yüksek çubuk { NUM($n, 0) } pencere.
patterns-mix = Haftalara göre model karışımı
patterns-capacity = Kapasite geçmişi
patterns-mix-note = Her haftanın API karşılığı maliyetindeki pay.
patterns-mix-scale = Karışım ölçeği
patterns-mix-scale-share = Pay
patterns-mix-scale-cost = Maliyet
patterns-mix-total = toplam { $cost }
patterns-mix-open = tıklayınca { $from } – { $to } haftalık penceresi açılır (sıfırlanmadan sıfırlanmaya; günleri sütununkinden farklı)
patterns-mix-tip = { $when } haftası · { $parts }

## Dışa aktarma (Adım 17a)

export-button = Dışa aktar…
export-title = { $what ->
    [sessions] Oturumları
    [projects] Projeleri
    [windows] Pencereleri
    [weeks] Haftalık döngüleri
    [window] Bu pencereyi
   *[daily] Günlük toplamları
} dışa aktar
export-format = Biçim
export-hide-paths = Proje yollarını gizle
export-scope = Bu sayfada görünen aralığı ve filtreleri kullanır.
export-scope-slot = Görünen aralığı ve filtreleri, yalnızca seçilen saatteki kullanımla kullanır; haftalık ve 5 saatlik pay sütunları dahil edilmez.
export-scope-span = Görünen aralığı ve filtreleri, yalnızca seçilen gündeki kullanımla kullanır; haftalık ve 5 saatlik pay sütunları dahil edilmez.
export-scope-limit = Görünen aralığı ve yalnızca seçilen limitin pencerelerini kullanır.
export-scope-weeks = Görünen aralıktaki her haftalık döngü için bir satır: günleri, en çok kullanan projeler, kapsamlı tepeler ve önceki haftaya göre değişim.
export-scope-window = Bu penceredeki oturumlar payları ile birlikte, ayrıca Diğer.
export-rows = { $n } satır
export-privacy = Yalnızca kullanım ve meta veri. İstem ya da yanıt yok.
export-save = Kaydet…
export-saved = Kaydedildi: { $path }
export-failed = Dosya yazılamadı: { $error }

## Haftalık odak (Adım 18g-b, ADR-077)

overview-chart = Limit kullanımı
overview-chart-range = Grafik aralığı
overview-chart-week = Bu hafta
overview-chart-7d = 7 gün
overview-chart-30d = 30 gün
pace-this-week = Bu hafta
# $date: haftanın ilk günü, ör. "18 Kas".
pace-last-week = Geçen hafta
pace-week-of = { $date } haftası
pace-day = { $n }. gün
# $n: bandın kapsadığı eski hafta sayısı.
pace-band = Daha eski { $n } hafta (en düşük–en yüksek)
pace-band-value = { $low }–{ $high }
pace-open = Tıklayın: { $name } penceresini açın
pace-now = Şimdi
pace-empty = Bu hafta henüz haftalık okuma yok.
pace-first = Şimdi { $now }. Karşılaştırma ilk hafta kapanınca başlar.
# $when: last (hemen önceki hafta) | dated (daha eski bir hafta, $date). $before ve $now yüzdedir.
pace-compare = { $when ->
    [last] Geçen hafta bu anda limitin { TR_SUFFIX($before, "poss") } kullanılmıştı; şimdi { $now }.
   *[dated] { $date } haftasında bu anda limitin { TR_SUFFIX($before, "poss") } kullanılmıştı; şimdi { $now }.
}
pace-gap = { $when ->
    [last] Geçen haftanın bu anından okuma yok; şimdi { $now }.
   *[dated] { $date } haftasının bu anından okuma yok; şimdi { $now }.
}
pace-unmeasured = Okuması olmayan { $n } tahmini hafta çizilmedi.
span-week = Bu hafta
windows-col-delta = Fark
windows-col-delta-tip = Bir önceki haftaya göre: tepe puan, maliyet yüzde olarak. Açık haftada fark yoktur.
# $delta: işaretli sayı, ör. "+12" ya da "−8". $approx: yes | no.
windows-delta-peak = { $approx ->
    [yes] ≈
   *[no] {""}
}{ $delta } puan
windows-delta-cost = maliyet { $approx ->
    [yes] ≈
   *[no] {""}
}{ $delta }
window-digest = Haftalık özet
window-digest-peak = Tepe { $approx ->
    [yes] ≈
   *[no] {""}
}{ PCT($pct) }
window-digest-stored = Saklandı: { $date }
window-digest-stored-tip = Özetin, hafta kapandığı andaki hâli.
window-digest-recomputed = Sonradan hesaplandı
window-digest-recomputed-tip = Bu hafta kapandığında özet saklanmadı; arşivden şimdi hesaplandı.
window-digest-dismiss = Özeti kapat
window-digest-open = Haftayı aç
patterns-thresholds = Haftalık eşik günleri
patterns-thresholds-empty = Henüz okuması olan kapanmış hafta yok. İlk hafta kapanınca burada görünür.
patterns-threshold-days = Sıfırlanmadan itibaren haftanın günleri, 1'den 7'ye
patterns-threshold-words = Geçilen eşikler
# $pct: %75, %90 ya da %100; $day: sıfırlanmadan itibaren 1–7; $gap: okumalardaki bir boşlukta geçildiyse yes.
patterns-threshold-crossed = { $pct }: { $gap ->
    [yes] en geç { $day }. gün
   *[no] { $day }. gün
}
patterns-threshold-tip = { $pct } geçildi: { $at }
patterns-threshold-gap-tip = { $pct }, okumalardaki bir boşlukta, { $at } öncesinde geçildi
patterns-threshold-none = %75'e ulaşılmadı (tepe { $peak })
patterns-threshold-none-nopeak = %75'e ulaşılmadı
patterns-threshold-peak = tepe { $peak }
# $n haftanın $reached tanesinde $pct geçildi; $day tipik gün.
patterns-threshold-typical = { TR_SUFFIX($pct, "acc") } çoğunlukla { $day }. günde geçiyorsunuz ({ $n } haftanın { $reached } tanesinde).
patterns-threshold-legend = Geçilen eşik
patterns-threshold-legend-gap = Boşlukta geçildi
patterns-threshold-unmeasured = Okuması olmayan { $n } tahmini hafta dahil edilmedi.
patterns-mix-single = Bu aralıkta tek hafta var ({ $week }): payları tek çubukta.

## Satır menüsü ve eylemler (Adım 18k, ADR-081)

action-menu = Eylemler
action-resume = Devam et
action-resume-tip = Oturumun ilk klasöründe, yeni bir terminalde claude --resume çalıştırır.
action-terminal = Terminalde aç
action-terminal-session-tip = Oturumun ilk klasöründe.
action-refused-running = Oturum çalışıyor; ikinci bir kopya aynı transcript'e yazardı.
action-refused-transcript-deleted = Claude Code bu oturumun transcript'ini silmiş; devam edilecek bir şey yok.

session-requests = İstek
session-requests-tip = Tekilleştirilmiş model yanıtları; alt ajanlar ve advisor çağrıları dahil.
session-per-request = İstek başına
session-thinking = Çıktının içinde düşünme
session-thinking-tip = Düşünme token'ları çıktı olarak faturalanır ve zaten çıktının içindedir.
session-thinking-unknown-tip = Yalnızca ham olaylardan sayılır; ham olaylar saklama süresi dolunca silinir ve bu oturumun bir kısmı daha eski.
project-active-days = Etkin gün
project-active-days-tip = Bu aralıkta kullanım olan yerel gün sayısı.
project-per-session = Oturum başına
# $at yerel bir tarihtir.
project-first-seen = İlk görülme { $at }
