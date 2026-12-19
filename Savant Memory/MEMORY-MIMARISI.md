# MEMORY MİMARİSİ (SUB-Q)

**Kademeli hafıza: Index → Summary → Compact → Raw** · v1 · 17 Aralık 2026

## 0. İlke

> Hafıza bağlam kalitesini belirler — uzun projelerde farkı yaratan şey gerçekten budur: her seferinde sıfırdan öğretmek yerine doğru dalı açabilmek. Ama hafıza tek başına zekâ değildir: **yanlış hafıza, hafızasızlıktan daha kötüdür.** Bu yüzden doğrulama (hash/tarih kontrolü, çelişkiyi gizlemeyen summary, "emin değilsem sor" kuralı) bu mimarinin ayrılmaz parçası olmalı.
>
> Yani: **hafıza + doğrulama = uzun soluklu işte güvenilirlik.**

## 1. Dört katmanlı zincir

```
SAVANT
  │
CLI
  ├── INDEX      (~50)      Her proje/oturum için 10–20 satır: konu → dal işaretçisi
  ├── SUMMARY    (~500)     Compact özetleri + fazlar/başlıklar arası ilişki haritası
  ├── COMPACT    (~5.000)    Ana dosyanın haritası: nerede ne var (başlık → satır aralığı)
  └── RAW MD     (~20.000)   Asıl uzun metinler; yalnız gerekince açılır
```

**Sayısal denge:** 50 / 500 / 5.000 / 20.000 ≈ **1 : 10 : 100 : 400**. Amaç: çalışma kümesi modelin bağlam penceresine sığsın. Örnek: 500 özet × ~8K token ≈ 4M → özet katmanının tamamı tek pencerede taşınabilir; compact ve raw katmanları ise yalnız ilgili dal açıldığında yüklenir.

**Açılış hacmi (token):** Her CLI açılışında yalnız index okunur. 50 projede index tipik ~20K token (en kötü ~100K).

| Index boyutu | 1 açılış | 100 açılış/ay | 1M pencerenin payı |
|---|---:|---:|---:|
| Tipik ~20K | 20K | **2M** | %2 |
| Üst ~100K | 100K | **10M** | %10 |

Hacim ihmal edilebilir; fiyatlandırma için geliştiricinin yayınladığı subq.ai sayfası geçerlidir. SUMMARY/COMPACT katmanları yalnız ilgili dal açıldığında yüklendiği için aylık toplam da küçük kalır.

## 2. Örnek proje

Örnek projede 15 modül vardır. Her projede her modül bulunmayabilir.

| Katman | Örnek projede |
|---|---|
| INDEX | 15 (modül başına 1) |
| SUMMARY | 15 (belki 50–60: modül içindeki alt alanlar) |
| COMPACT | 50–60 (büyük belgeler: CODING, PROMPT, SYSTEM, PYTHON, KURALLAR …) |
| RAW MD | Klasörlerdeki tüm dosyalar (asıllar) |

Kural: dosyalar CLI klasörüne **kopyalanmaz**; yalnız **konumları** (mutlak yol + başlık yolu + satır aralığı) saklanır. Böylece RAM/context şişmez, asıllar tek yerde kalır.

## 3. Erişim algoritması

```
Kullanıcı isteği
  → 1. INDEX araması (tüm projeler, 50 index)
      ├─ kesin eşleşme → ilgili dala gir, gerekirse dur
      └─ belirsiz/eşleşme yok → aşağı in veya sor
  → 2. SUMMARY (ilgili projenin özeti + ilişki haritası)
  → 3. COMPACT (ilgili başlık/faz)
  → 4. RAW MD (yalnız gerekli satır aralığı)
  → 5. Yetmediyse ilgili proje özetleri / dosyalar
```

Her adımda durabilirsin: "kesin şu konu" ise index yeterlidir.

## 4. Doğrulama kuralları (yanlış hafızayı önlemek için)

1. **Gerçeğin kaynağı ham dosyadır.** Index/Summary/Compact türevdir; silinip yeniden üretilebilir. Ham MD asla compact ile değiştirilmez.
2. **Her işaretçi kendini doğrular:** yol + satır aralığı + tarih + hash. Dosya değişmişse dal "BAYAT" der; yanlış yere götürmez.
3. **Compact kayıplıdır; kaybı kaydet:** "şu bölümler çıkarıldı; ulaşmak için şuraya bak" satırı. Çelişen iki okuma korunur, biri sessizce kazanmaz.
4. **Eşleştirme onaylı:** birden çok proje/oturum eşleşirse tahmin etme; kullanıcıya sor ("Proje A mı Proje B mi?").
5. **Index küçük kalır:** ayrıntı Summary'de. Index büyürse hafıza avantajı kaybolur.
6. **Append-only kayıt:** compact/summary sürümlenir; eski sürüm silinmez (denetim izi).
7. **Kişisel veri:** hassas projeler (ör. kişisel veri içeren projeler) varsayılan olarak hafızaya alınmaz.

## 5. /compact · /summary · /index iş akışı

Her iş başladığında üç adım sırayla yürür (Savant ya da alt ajanlarla):

1. **/index** — yeni iş için index satırı: proje, konu etiketleri, ilgili dal, tarih.
2. **/compact** — iş sırasında okunan büyük belge(ler) haritalanır: başlık yolu → satır aralığı → ne var. 100K token'lık iş ~5–10K'ya iner.
3. **/summary** — compact özeti + hangi fazlar/başlıklar birbiriyle ilişkili → ilişki haritası.

Alt ajanlar her oturumu ayrıca compact'lar → gereksiz kredi harcanmaz, ana oturum şişmez.

## 6. SUBQ-CLI komutları (taslak)

```
subq memory index <proje>             # index'i göster
subq memory compact <proje> [--faz X] # sıkıştır (eşik: N token)
subq memory summary <proje>           # özet + ilişki haritası
subq resume <proje> [--konu "..."]    # index→summary→compact üzerinden bağlan
subq ask "..." --proje <proje>        # arka plan: konu index'te mi? evet→dalı aç
```

## 7. Hata kipleri ve koruma

| Hata | Koruma |
|---|---|
| Yanlış dal açmak | Belirsiz eşleşmede sor; hash/tarih kontrolü |
| Bayat özet | İşaretçide hash; değişince "BAYAT" |
| Özet özetinin bozulması | Compact doğrudan hamdan üretilir; zincir en çok 1 özet atlar |
| Aynı konu iki projede | Index etiketleri + çoklu eşleşmede onay |
| Context şişmesi | Yalnız ilgili dal yüklenir; index her zaman küçük |
| Kayıp bilgi | Compact'ta kayıp kaydı + ham dosyaya dönüş yolu |

## 8. Not

Bu mimari modelin içinde değil, harness'tadır: her oturum yeni başlar; hafıza CLI'daki bu yapıdan context'e geri verilir. 100 proje de verilse doğru dal açıldığı sürece kalite düşmez.
