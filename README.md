# Necrom

![Necrom](brand/banner.png)

Linux ve Android'de çalışan, Rust ve Blender ile sıfırdan yazılmış, PS2 görünümlü korku zar düellosu. Tarayıcıdaki [pdiceland](https://github.com/Padrosum/pdiceland) kurallarının yerli yeniden yazımıdır. GPL-3.0-or-later.

## Neden böyle

Oyun bir web sayfası değil. Pencere, Vulkan, Bevy 0.20 ve Blender 5'in ürettiği glTF sahnedir. Zarlar kodla kurulur; elle saklanan `.blend` yoktur. `./build-assets.sh` sunağı, zarları, iblisleri ve sesleri baştan üretir.

Atış önceden belirlenir. Zar o yüze oturacak biçimde döner. Fizik motoruna bırakılan bir zar yüz seçiminde adil değildir; sonuç kuralların çektiği yüzdür, görüntü onu izler. Rakibin bonusu yüz oturduktan sonra eklenir: zarın üstündeki rakam doğal yüz, bilgi şeridindeki sayı toplamdı.

## Kurallar

İki raunt alan düelloyu kazanır. Beraberlik raunt saymaz. Üç canla başlanır, tavan altıdır. Düello kaybı bir can yer ve karşılaşmayı tüketir: aynı iblise yeniden kilitlenilmez, sıradaki gelir. Üç karşılaşma bir aşamadır. Aşama sonu `50 × aşama` altın verir.

| İblis | Zar | Ödül |
| --- | --- | --- |
| Küçük İmp | d6 | 100 |
| Gölge İblis | d6+1 | 150 |
| Cadı | d6+1 | 160 |
| Hortlak | d8 | 200 |
| Gulyabani | d8 | 210 |
| Cehennem Tazısı | d8+1 | 250 |
| Albastı | d8+1 | 260 |
| Karakoncolos | d10 | 300 |
| İblis | d10+1 | 350 |
| Kör Rahibe | d10+2 | 380 |
| Örümcek Ana | d12+1 | 430 |
| Başiblis | d12+2 | 500 |

Sekiz aşamanın her biri üç iblis dizer; Cadı'dan Başiblis'e doğru sertleşir. Sekizinci aşamadan sonra son dizi tekrar eder, on yedinciden sonra yalnız Başiblis kalır.

Aşama bonusu `floor((aşama − 1) / 2)` her rakip zarına eklenir. Altın, zar oturunca yazılır.

Galibiyet çarpanı, ölü dalı bırakır. Özgün kodda `1,5×` koşulu her zaman `2×` koluna düşüyordu ve hiç çalışmıyordu. Burada:

- **2×** rakibin toplamı senin toplamının en fazla yarısıysa.
- **1,5×** doğal 6 ile kazandıysan ve bu ezici değilse (pratikte 6'ya karşı 4 veya 5).
- **1×** diğer galibiyetler.

Tüccar karşılaşmalar arasında açılır. Fiyat `round(taban × (1 + (aşama − 1) × 0,15))`. Kan iksiri 1 can, kara iksir canı doldurur, yürek taşı azami canı 1 artırır ve 1 can verir. Azami can 6'da durur.

## Görüntü ve korku

Sahne PS2 dönemi gibi çizilir. 3B kamera pencereden küçük bir tuvale (yaklaşık 300 satır, ör. 1600×900 pencerede 533×300) çizer. Tuval `assets/shaders/ps2.wesl` son işleminden geçer: kanal başına 5 bit renk, 4×4 Bayer dither, film tanesi, vinyet. Sonra keskin piksellerle pencereye büyütülür. Arayüz tam çözünürlükte kalır. Dokular 32–128 piksel ve en yakın komşu süzgeçli, modeller az çokgenli (sunak ~23 bin üçgen, iblisler 700–2900).

On iki iblisin altısı Türk folklorundan: Cadı, Gulyabani, Albastı, Karakoncolos, Kör Rahibe, Örümcek Ana. Logo ve banner `blender/brand.py` + `tools/brand.py` ile üretilir (`brand/`).

Korku sistemleri `crates/necrom/src/horror.rs` içindedir. İblisin başı rastgele seğirir, çenesi takırdar, kolları ağır ağır sallanır, göğsü soluk alır. Atışta zara eğilir ve parmakları sabırsızca kıpırdar; düelloyu kaybedince geri savrulur. Kollar Blender'da `ArmL`/`ArmR` eklemlerine ayrılır. Yenilgide mumlar söner, ekran kana çeker, iblis masaya atılıp çığlık atar, kamera sarsılır. Son canda kalp atışı başlar, karanlıktan ara sıra fısıltı gelir.

Menüdeki **Sakin mod** (R ya da `NECROM_CALM=1`) kamera sarsıntısını, nefes salınımını, ani baş seğirmesini ve mum sönmelerini kapatır.

Arayüz [Hallmark](https://github.com/Nutlope/hallmark) ret kapılarına göre kuruldu: renk ve boşluk tek token bloğunda (`hud.rs`), başlık yüzü Noto Serif Display, orta noktalı meta dizisi ve uzun tire yok, her bilgi ekranda bir kez. Her tuş ipucu aynı zamanda dokunulabilir düğmedir.

Hedef zayıf donanımda 60 kare/sn. Gölge haritası, MSAA ve ton eşleme yoktur; az sayıda gölgesiz nokta ışık ve doğrusal kara sis kullanılır. Bu makinede dikey eşitleme kapalıyken 1280×720 pencerede 200+ kare/sn ölçüldü.

## İndir

Hazır paketler [Releases](https://github.com/Padrosum/necrom/releases) sayfasında:

- **Linux:** `Necrom-<sürüm>-x86_64.AppImage`. `chmod +x` ver ve çalıştır. Vulkan sürücüsü gerekir.
- **Android:** `Necrom-<sürüm>-android-arm64.apk`. Android 12+, arm64, Vulkan.

Paketler `v*` etiketiyle GitHub Actions'ta üretilir (`.github/workflows/release.yml`). Yerelde AppImage: `./packaging/appimage.sh`. APK: `android/README.md`.

## Çalıştırma

Rust 1.97+, Blender 5 ve bir Vulkan sürücüsü gerekir.

```bash
./build-assets.sh
cargo run --release -p necrom
```

Geliştirme derlemesi `cargo run -p necrom`. Kurallar, pencere açmadan `cargo test -p necrom-rules` ile sınanır.

`NECROM_SEED` atış dizisini sabitler. `NECROM_MUTE=1` sesi kapatır. `NECROM_RES=480x270` iç çözünürlüğü zorlar. `NECROM_FPS=1` beş saniyede bir kare hızını yazar, `NECROM_NOVSYNC=1` dikey eşitlemeyi kapatır. `NECROM_STAGE=7 NECROM_FOE=2` denemek için inişte doğrudan o aşamanın o iblisine atlar.

## Tuşlar

Dokunmatikte ekrandaki düğmeler aynı işi görür. Klavyede Space veya Enter asıl eylemdir: menüde iniş, eğitimde sonraki sayfa, atış, oturmuş sonucu kabul, aşama sonu, ölümden sonra menü. Zar dönerken Space dönüşü keser ve sonucu hemen yazar. M tüccar. Esc tüccarı, mağazayı kapatır veya eğitimi atlar. Tüccarda 1, 2, 3 satın alır. Menüde S mağazayı, H eğitimi, R sakin modu açar, B bir kahve ısmarlar, Q çıkar.

## Elmas ve mağaza

Yenilen her iblis elmas bırakır: Küçük İmp 1, Gölge İblis ve Cadı 2, Hortlak ve Gulyabani 2, Cehennem Tazısı, Albastı ve Karakoncolos 3, İblis ve Kör Rahibe 4, Örümcek Ana 4, Başiblis 5. Elmas inişler arası kalır ve ana menüdeki mağazada harcanır: zar puanı her seviye atışına +1 ekler (en çok 3), zar tasarımları görünüğü değiştirir. Kayıt `~/.local/share/necrom/kayit.json` dosyasında durur; `NECROM_SAVE` ile yol değiştirilir.

## Lisans

Oyun kodu GPL-3.0-or-later. Noto Sans, `assets/fonts/OFL.txt` altındaki SIL Open Font License 1.1 ile gelir. Sesler bu depoda üretilir; üçüncü parti örnek kullanılmaz.

## Destek ol

**Geliştiriciye destek ol:** [buymeacoffee.com/padrosum](https://buymeacoffee.com/padrosum)
