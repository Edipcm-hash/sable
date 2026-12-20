# ACVP test vektörleri

> [English](README.md) | **Türkçe**

Bu dosyalar, resmi NIST ACVP internal-projection vektörlerinin **alt kümeleridir**:

- Kaynak: [usnistgov/ACVP-Server](https://github.com/usnistgov/ACVP-Server)
- Commit: [`c719d09ba78c58c8a2083f0967c23fafb2e088bc`](https://github.com/usnistgov/ACVP-Server/commit/c719d09ba78c58c8a2083f0967c23fafb2e088bc)
- Alındığı tarih: 2026-12-20
- Orijinal dosyalar `gen-val/json-files/` altında yer alır:
  - `ML-KEM-keyGen-FIPS203/internalProjection.json`
  - `ML-KEM-encapDecap-FIPS203/internalProjection.json`
  - `ML-DSA-keyGen-FIPS204/internalProjection.json`
  - `ML-DSA-sigGen-FIPS204/internalProjection.json`
  - `ML-DSA-sigVer-FIPS204/internalProjection.json`

Yalnızca Sable'ın parametre kümeleriyle ilgili gruplar dahil edilmiştir. Orijinal
`testGroups` kayıtları bunun dışında değiştirilmemiştir.

## `ml_kem_768_acvp.json`

- ML-KEM-768 anahtar üretimi: 25 test.
- ML-KEM-768 kapsülleme: 25 test.
- ML-KEM-768 kapsül açma: 10 test, örtük reddetme durumları dahil.
- Anahtar doğrulama grupları (`decapsulationKeyCheck`, `encapsulationKeyCheck`) dahil edilmemiştir.
- SHA-256: `eaaf65503cb9f3cadb2b860072cc263dd1eb81a895c22c590ae57b2b746bdefa`

## `ml_dsa_65_acvp.json`

- ML-DSA-65 anahtar üretimi: 25 test.
- ML-DSA-65 imza üretimi: 15 deterministik, harici arayüzlü, saf ML-DSA testi.
- ML-DSA-65 imza doğrulama: 15 harici arayüzlü, saf ML-DSA testi
  (geçerli ve değiştirilmiş imza/mesaj durumları).
- Ön karma ve dahili arayüz grupları dahil edilmemiştir.
- SHA-256: `dac4e08bf3b7762b2bd2abbf33e756bf7d96d52fa1b791f22a60e826ce8d0a59`

Vektörler, NIST tarafından herkese açık doğrulama için üretilmiş test anahtarları içerir;
bunlar üretim ortamına ait gizli değerler değildir.
