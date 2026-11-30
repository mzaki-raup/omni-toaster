# OmniToaster — panduan pengguna

OmniToaster tinggal di kawasan pemberitahuan (dulang) di sebelah jam dan
memaparkan toastnya sendiri: peringatan yang anda tetapkan, Azan dan waktu
solat untuk lokasi anda, perubahan cuaca apabila anda minta diberitahu, dan —
jika anda mahu — masa yang disebut dengan kuat. Semua yang diketahuinya kekal
dalam satu folder di sebelah program.

Panduan ini menyusuri aplikasi mengikut urutan anda akan menemuinya. Tetingkap
Tetapan menggunakan perkataan yang sama, panel demi panel, jadi kedua-duanya
boleh dibaca bersama.

## 1. Pasang dan jalankan

- OmniToaster mudah alih: tiada pemasang. Buka zip muat turun ke folder yang
  boleh anda tulis dan jalankan `OmniToaster.exe`.
- Larian pertama mencipta `OmniToasterData` di sebelah exe dan membuka Tetapan.
  Tiada apa ditulis ke `%APPDATA%`, dan tiada apa meninggalkan mesin sehingga
  anda menghidupkan ciri yang memerlukan rangkaian.
- Menutup Tetapan tidak menamatkan aplikasi; ia terus berjalan di dulang.
  Keluar ada dalam menu dulang.
- Untuk bermula bersama Windows, hidupkan **Mula bersama Windows** dalam Umum.
  Ia mati sehingga anda memintanya, dan memindahkan folder tidak mengapanya —
  tetapan itu mengikutinya.

## 2. Larian pertama

Tetapan terbuka pada **Umum**: bahasa (Inggeris atau Bahasa Melayu, digunakan
secara langsung), tema (Gelap, Cerah, atau ikut Windows), dan jam (Automatik
ialah 24 jam dalam Bahasa Melayu dan mengikut Windows dalam Inggeris). Bar
tajuk, menu dulang dan setiap panel mengikut bahasa yang anda pilih.

Ikon dulang ialah aplikasi itu mulai saat itu: klik kanan untuk menu.

## 3. Menu dulang

- **Buka Tetapan** — tetingkapnya.
- **Jeda Semua Pemberitahuan** — 30 minit, 1 jam, atau sehingga anda sambung.
  Semasa dijeda, peringatan dan masa yang disebut menunggu; Azan dan penggera
  tidak pernah. Tooltip menyatakan bila jeda tamat.
- **Toast Ujian** — toast contoh, dengan gaya yang anda pilih.
- **Tunda Yang Terakhir** — memindahkan peringatan terakhir ke hadapan mengikut
  panjang tundanya.
- **Keluar OmniToaster** — bertanya dahulu, kerana tiada apa dihantar selepasnya.

## 4. Peringatan

Tetapan ▸ Peringatan menyenaraikan peringatan anda sebagai kad, setiap satu
dengan masa seterusnya, dan borang kad yang dipilih di sebelah kanan.

- **Peringatan Baru**: tajuk dan mesej, kemudian bila ia patut berbunyi — sekali
  pada satu masa, setiap hari, setiap minggu pada hari pilihan, setiap beberapa
  minit atau jam, atau pada satu tarikh. Peringatan juga boleh jadi ulang tahun
  atau pemasa.
- **Rupa dan bunyinya sendiri**: ikon, gambar, warna aksen dan bunyi, masing-
  masing dipilih daripada Pustaka atau dimuat naik di situ juga. Jika
  dibiarkan kosong, jenis peringatan yang membekalkannya.
- **Penggera** kekal di skrin sehingga ditutup; peringatan lain hilang selepas
  tempohnya. Tunda memindahkannya ke hadapan mengikut panjang yang anda
  tetapkan dalam panel.
- **Peringatan terlepas** (PC dimatikan atau tidur) disenaraikan di atas dengan
  Tunda dan Tutup dan bukannya tiba sebagai limpahan toast. Tetingkap
  tangkapannya ditetapkan dalam panel yang sama.
- Panel itu juga menyimpan sejarah apa yang berbunyi dan apa yang anda lakukan.

## 5. Waktu solat dan Azan

Tetapan ▸ Solat bermula dengan lokasi, kemudian sumber dan zon.

- **Lokasi**: taip bandar atau koordinat, atau biar aplikasi mencadangkan satu
  pada larian pertama. Waktu solat dan cuaca boleh mempunyai lokasi
  masing-masing.
- **Sumber**: dalam Malaysia lalainya **JAKIM e-Solat**, mengikut kod zon. Di
  luar Malaysia, atau mengikut pilihan, waktunya dikira; panel menyatakan yang
  mana satu anda lihat, dan menyatakan apabila waktu kiraan hanyalah anggaran
  dalam Malaysia.
- **Pemberitahuan setiap solat**: setiap solat boleh diberitahu, termasuk Imsak
  dan Dhuha. Peringatan sebelum setiap solat adalah pilihan dan mempunyai
  minitnya sendiri.
- **Azan**: setiap solat mempunyai templatnya sendiri (tajuk, mesej, aksen,
  ikon, gambar dan bunyi) dan memainkan Azan. Azan penuh dan Azan Subuh terbina
  dalam; bunyi daripada Pustaka boleh menggantikannya. Tandakan **Guna gaya
  tersuai** untuk memberi toast satu solat bentuk, lebar, kelegapan, sempadan,
  kaca, bayang atau latar belakangnya sendiri; hanya yang anda ubah menjadi milik
  solat itu, dan yang lain terus mengikut Penampilan.
- **Waktu hari ini** dipaparkan dengan sumbernya, dan salinan yang diambil
  dicache supaya aplikasi boleh bermula luar talian. Satu set data turut
  dibawa dalam aplikasi sebagai pilihan terakhir; labelnya menyatakan
  **salinan tersimpan**, **data luar talian** atau **dikira**.

## 6. Cuaca

Tetapan ▸ Cuaca mati sehingga anda menghidupkan **Beritahu saya apabila cuaca
berubah**, dan ia mempunyai lokasinya sendiri (bermula sebagai lokasi waktu
solat sekali, dan tidak lagi mengikutinya).

- Ia bertanya kepada Open-Meteo, dengan lokasi dibundarkan kepada kira-kira
  satu kilometer.
- Ia menyemak mengikut selang yang anda tetapkan (kira-kira setiap 15 minit
  pada yang terpendek, iaitu sesering perkhidmatan itu dikemas kini).
- Perubahan hanya diberitahu apabila keadaan baharu telah dilihat dua kali
  berturut-turut, jadi ramalan yang berkelip tidak menghasilkan limpahan toast.
  Pilih keadaan yang anda peduli: cerah, berawan, berangin, hujan renyai,
  hujan, hujan lebat, ribut, salji, kabus, jerebu.
- Penurunan suhu yang pantas juga boleh diberitahu, dengan darjah dan jamnya.
- **Jerebu** datang daripada bacaan kualiti udara Open-Meteo (PM2.5 pada atau
  melebihi 35 µg/m³, kabus masih mengalahkannya). **Berangin** ialah langit
  cerah atau berawan dengan angin pada atau melebihi 30 km/j. Mematikan panel
  menghantar apa-apa.

## 7. Pengumuman masa

Tetapan ▸ Pengumuman menyebut masa dengan kuat, dalam bahasa aplikasi.

- **Jadual**: setiap jam, setiap 30 minit, setiap 15 minit, awal hari, akhir
  hari (masing-masing dengan masanya sendiri), atau sehingga 24 masa tersuai
  `HH:MM`.
- **Cara disebut**: 24 jam atau 12 jam, dan sama ada tarikh disebut juga.
- **Suara**: Automatik memilih suara yang ada pada Windows untuk bahasa
  aplikasi; suara juga boleh dipilih mengikut nama. Jika Windows tiada suara
  untuk bahasa itu, aplikasi menyatakannya dalam panel dan dalam log, menyebut
  dalam bahasa satu lagi, atau memainkan denting apabila pilihan denting
  dihidupkan; petunjuk persediaan menamakan halaman Windows untuk menambah
  suara.
- **Sebut Sekarang** menyebut serta-merta, walau apa pun jadualnya.
- Pengumuman digugurkan, bukan ditangguhkan, jika masanya telah berlalu atau
  Azan atau klip lain sedang dimainkan: dua bunyi tidak pernah berebut pembesar
  suara.

## 8. Waktu senyap

Waktu senyap ada pada panel Pengumuman. Pilih mula dan tamat; julat yang
tamatnya selepas mulanya berada dalam satu hari, dan julat yang melintasi
tengah malam (22:00 hingga 06:00, contohnya) berfungsi seperti tertulis.
Semasa waktu senyap, masa yang disebut, perubahan cuaca dan peringatan biasa
menunggu; **Azan dan setiap Penggera tidak pernah ditahan**. Pengumuman yang
ditahan digugurkan, bukan dimainkan lewat.

## 9. Penampilan dan Animasi

Tetapan ▸ Penampilan memilih bentuk toast, kedudukannya pada monitor, aksen,
dan sama ada ikon atau gambar mendahului. Pratontonnya ialah toast sebenar,
dilukis oleh kod yang sama. Tetapan ▸ Animasi memilih cara toast masuk dan
keluar, berapa lama ia kekal, dan boleh mengurangkan gerakan.

## 10. Pustaka

Tetapan ▸ Pustaka menyimpan gambar, ikon dan bunyi yang dimuat naik sekali dan
kemudian digunakan semula oleh mana-mana pemberitahuan. Gambar dan ikon
disemak sebelum disalin (5 MB, 4096 × 4096, data imej sebenar); bunyi juga
disemak (20 MB, sepuluh minit). Ia disimpan di bawah nama cincang kandungan,
jadi fail yang sama ditambah dua kali disimpan sekali, dan gambar yang dibawa
bersama disenaraikan di sebelah milik anda.

## 11. Kemas kini

Tetapan ▸ Kemas Kini memaparkan versi yang sedang berjalan dan dari mana
salinan ini mendapat kemas kininya — ditentukan oleh tempat ia dibina dan
dimuat turun, dipaparkan tetapi tidak boleh disunting. **Semak Kemas Kini**
boleh dimatikan, yang tidak menghantar apa-apa; semakan sekali sehari yang
pilihan tidak pernah memasang sendiri.

**Semak Sekarang** menyemak, dan versi yang lebih baharu dimuat turun, disahkan
dengan manifes bertandatangan dan cheksumnya, lalu diletakkan di sebelah
program yang berjalan. **Mulakan Semula untuk Siap** menukarnya; jika versi
baharu tidak bermula, versi lama dikembalikan.

## 12. Data anda

Semuanya dalam `OmniToasterData` di sebelah exe:

- `config/settings.toml` — tetapan.
- pangkalan data — peringatan, templat, sejarah, cache.
- `assets/` — gambar dan bunyi yang diimport, disimpan di bawah nama cincang.
- `cache/` — thumbnail dan cache.
- `logs/` — log harian, disimpan 14 hari; dan `logs/crash/`, 20 laporan ranap
  terbaharu. Kedua-duanya kekal di mesin.

**Sandaran** ialah menyalin folder semasa aplikasi ditutup. Memulihkannya ialah
menyalinnya kembali. Memindahkan folder tidak mengapa asalkan autostart
ditunjuk kepadanya semula (aplikasi menyegarkan laluan itu jika ia hidup dan
folder telah berpindah).

## 13. Penyelesaian masalah

- **Tiada apa tiba**: adakah jeda atau waktu senyap? Tooltip dulang menyatakan
  bila jeda tamat, dan waktu senyap ada pada panel Pengumuman.
- **Tiada bunyi**: semak kelantangan dan peranti output; peringatan tanpa bunyi
  sendiri menggunakan bunyi jenisnya; pilihan denting dimainkan apabila tiada
  suara pertuturan.
- **Masa disebut dalam bahasa yang salah**: Windows tiada suara untuk bahasa
  aplikasi. Tambah satu dalam Tetapan Windows ▸ Masa & Bahasa ▸ Pertuturan,
  atau pilih suara mengikut nama dalam panel Pengumuman.
- **Tiada waktu solat**: luar talian dan belum ada cache masih memaparkan waktu
  terbina dalam atau kiraan, dengan labelnya; semak zon dan lokasi.
- **Cuaca tidak pernah berubah**: panel dihidupkan, lokasi ditetapkan,
  pemberitahuan dihidupkan, dan keadaan yang anda mahu ditanda.
- **Kemas kini ditolak**: muat turun tidak sepadan dengan manifes
  bertandatangannya, atau ia tidak bermula lalu dikembalikan. Cuba lagi; log
  menyatakan yang mana.
- **Aplikasi tidak mahu bermula dua kali**: ia sudah berjalan; ia
  menyatakannya dan bukannya membuka salinan kedua.

Log dan laporan ranap (bahagian 12) menyatakan apa yang berlaku; ia tidak
mengandungi tajuk peringatan, koordinat atau laluan peribadi, jadi ia boleh
dilampirkan pada isu sebagaimana adanya.

## 14. Nyahpasang

Keluar dari dulang. Padam folder yang anda buka zip — termasuk
`OmniToasterData` — dan matikan **Mula bersama Windows** dahulu jika ia
dihidupkan. Tiada apa lagi untuk dibuang.

## 15. Lesen dan atribusi

OmniToaster dilesenkan MIT. Waktu solat rasmi datang daripada **JAKIM
e-Solat** (Jabatan Kemajuan Islam Malaysia); cuaca dan kualiti udara daripada
Open-Meteo, dan tekaan lokasi larian pertama daripada ipapi.co. Set data solat
luar talian dibawa bersama supaya aplikasi masih berfungsi tanpa rangkaian.
