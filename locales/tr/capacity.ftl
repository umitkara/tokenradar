# Kapasite geçmişi ve hafta ayrıştırması (Adım 18n, ADR-087). İki bileşenle birlikte yüklenir,
# ana pencerenin ilk yüklemesinde değildir.

capacity-limit = Limit
capacity-limit-weekly = Haftalık
capacity-limit-five = 5 saatlik
# $name: kapsamlı limitin modeli, ör. "Fable".
capacity-limit-scoped = { $name }

## Pencere çekmecesindeki ayrıştırma

why-title = Önceki haftaya göre neden farklı?
why-against = Karşılaştır
why-against-previous = Önceki hafta
why-against-average = 4 hafta ortalaması
# $before, $after: limitin yüzdesi; $delta: işaretli puan ("+12", "−8"); $approx: yes | no.
# $compared: previous | average | same_moment.
why-change = { $compared ->
    [average] Önceki haftaların ortalaması { $before }, bu hafta { $after }:
    [same-moment] Geçen hafta bu anda { $before }, şimdi { $after }:
   *[previous] Önceki hafta { $before }, bu hafta { $after }:
} { $approx ->
    [yes] ≈
   *[no] {""}
}{ $delta } puan
# $n: ortalamaya giren hafta sayısı.
why-average-weeks = { $n } haftanın ortalaması.
why-early = Henüz erken: açık hafta 3 etkin gün ya da 15 puan biriktikten sonra karşılaştırılır.
why-no-reference = Karşılaştırılacak önceki bir hafta henüz yok.
why-no-usage = Haftalardan birinde mesaj ya da puan yok: bölünecek bir fark yok.
why-ring-capacity = Kapasite
why-ring-model-mix = Model karışımı
why-ring-token-mix = Token türü karışımı
why-ring-tokens-per-message = Mesaj başına token
why-ring-volume = Mesaj sayısı (hacim)
why-token-input = Girdi
why-token-output = Çıktı
why-token-cache-read = Cache okuma
why-token-cache-write5m = Cache yazma, 5 dk
why-token-cache-write1h = Cache yazma, 1 sa
why-token-other = Diğer fiyatlar
# $points: "≈ +3,2".
why-points = { $points } puan
why-no-measure = ölçüm yok
why-largest = En büyük:
# Bir halkanın okuması. $before / $after biçimlendirilmiş gelir.
why-read-capacity = Kapasite: limitin %1'i { $before } → { $after } ağırlıklı maliyete karşılık geldi
why-read-model-mix = Model karışımı: token başına ağırlıklı fiyat { $change }
why-read-token-mix = Token türü karışımı: maliyetin taban maliyete oranı { $before } → { $after }
why-read-token-mix-scoped = Token türü karışımı: milyon token başına maliyet { $before } → { $after }
why-read-tokens-per-message = Mesaj başına token: { $before } → { $after }
why-read-volume = Mesaj sayısı: { $before } → { $after }
# $name: token türü; $before/$after: taban maliyete oran.
why-read-token = { $name }: taban maliyete oranı { $before } → { $after }
why-read-points = { $points } puan
why-read-no-measure = Kapasite: ölçüm yok (tahmini hafta). Öbür halkaların açıklamadığı kısım burada, sayısız kalır.
# $usd: "$4,10".
why-usd-point = ≈{ $usd } / puan
why-usd-mtok = ${ NUM($usd, 2) } / Mn token
why-ratio = { NUM($n, 2) }×
why-keys = Halkaları tek tek okumak için yukarı ve aşağı ok tuşlarını, uçlar için Home ve End'i, en büyüğe dönmek için Escape'i kullanın.
# $family: model ailesi; $messages: sayı; $points: işaretli "≈ −9"; $more: more | less.
why-counterfactual = { NUM($messages, 0) } { $family } mesajı o haftanın ortalama Opus mesajı kadar harcasaydı hafta { $points } puan { $more ->
    [more] daha çok
   *[less] daha az
} kullanırdı.
why-note = Her parça bir tahmindir (≈); parçaların toplamı farkın tamamını verir. İş birimi mesajdır: konuşma içeriği okunmadığı için "aynı işi yaptım" doğrudan sınanamaz.
why-note-subagents = Mesajlara alt ajan mesajları da dahildir.
why-note-estimated = Haftalardan biri tahmini: kapasite geri kalandan ayrılamaz ve sayısız gösterilir.
why-note-scoped = Kapsamlı limit tek bir modeli sayar, bu yüzden model karışımı yoktur.
why-note-five = Puan, sıfırlaması hafta içinde kalan 5 saatlik pencerelerin tepelerinin toplamıdır.

## Örüntüler sayfasındaki kapasite geçmişi

capacity-chart = Dönem başına kapasite
# $change: işaretli yüzde ("+%3"); hep tahmindir.
capacity-verdict-unchanged = Kapasite değişmedi: son dönem öncekilere göre ≈{ $change }.
capacity-verdict-narrowed = Kapasite daraldı: ≈{ $change }. Limitin %1'i öncekinden daha az kullanıma karşılık geliyor.
capacity-verdict-widened = Kapasite genişledi: ≈{ $change }. Limitin %1'i öncekinden daha çok kullanıma karşılık geliyor.
capacity-unknown-low-usage = Söylenemez: kullanım az, dört dönem havuzlanınca da yetmiyor.
capacity-unknown-no-history = Söylenemez: karşılaştırılacak yeterli geçmiş henüz yok.
# $change: işaretli yüzde ya da boş.
capacity-unknown-unclear = Söylenemez: fark ({ $change }) %10 ile %15 arasında ya da bantlar örtüşüyor.
capacity-unknown-retired = Bu limit artık hesapta yok. Geçmişi okunur kalır.
capacity-unknown-not-measured = Söylenemez: yalnızca tahmini pencereler var, ölçülmüş dönem yok.
capacity-unknown-no-calibration = Söylenemez: henüz kalibrasyon yok ve kullanım birkaç modele dağılmış. Ağırlık olmadan modeller arası kayış kapasite değişimi gibi görünür.
# $n: referansa giren dönem sayısı.
capacity-reference = { $n ->
    [one] 1 önceki dönemle karşılaştırıldı.
   *[other] Önceki { $n } dönemin ortancasıyla karşılaştırıldı.
}
capacity-pooled = Tek dönem yetmediği için son 4 dönem havuzlandı ve önceki 4 dönemle karşılaştırıldı.
capacity-latest = Son ölçüm: limitin %1'i başına { $value } ağırlıklı API karşılığı maliyet.
capacity-alpha-equal = Kalibrasyon yok: bütün modeller eşit ağırlıkta, düşük güven.
capacity-alpha-weekly = Model ağırlıkları haftalık limitin kalibrasyonundan.
capacity-retired = Artık hesapta yok
capacity-five-note = 5 saatlik limit, haftanın bütün pencereleri birlikte ölçülür. Bu limit 5 saatlik penceresi olan gerçek bir hesapta sınanmadı.
capacity-surfaces-none = Bu limitin yüzey kırılımı yok: claude.ai'deki kullanım ayrılamaz.
capacity-note = Yalnızca bu bilgisayardaki Claude Code sayılır: claude.ai ya da başka bir bilgisayar kapasiteyi düşük gösterir. Sayfanın aralığından bağımsızdır: son 16 dönem.
capacity-legend-band = Bant
capacity-legend-reference = Referans
capacity-legend-pooled = Havuz
capacity-legend-plan = Plan değişikliği
# Okuma satırı. $range: dönemin tarihleri.
capacity-read-measured = { $range }: %1 başına { $value } ({ $low } – { $high }) · { $days } günde { NUM($points, 0) } puan
capacity-read-thin = { $range }: ölçmek için az ({ $days } günde { NUM($points, 0) } puan; 3 günde 20 puan gerekir)
capacity-read-estimated = { $range }: ölçüm yok (tahmini pencere)
capacity-read-empty = { $range }: kullanım yok
capacity-read-open = açık
capacity-read-plan = plan değişti
# $points: Claude Code dışında kullanılan puan.
capacity-read-surfaces = başka yüzeylerde ≈{ NUM($points, 0) } puan: düşük görünebilir
capacity-read-latest = Karşılaştırılan:
capacity-keys = Dönemleri tek tek okumak için sol ve sağ ok tuşlarını, uçlar için Home ve End'i, karşılaştırılan döneme dönmek için Escape'i kullanın.
capacity-empty = Okuması olan bir dönem henüz yok.
