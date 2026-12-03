# OriginTrail & Umanitek PQC Hardening Suite — Master Architecture

## 1. Cilj projekta
Ovaj repozitorijum predstavlja set modularnih, *open-source* konektora, biblioteka i bezbednosnih alata koji ublažavaju rizik od slabljenja RSA i kriptografije eliptičkih krivih (ECC: `secp256k1`, `Ed25519`, `P-256`) u ekosistemu OriginTrail DKG i forenzičkih tokova rada (poput Umanitek Guardian Agent sistema).

Svi moduli rade na **aplikativnom i transportnom sloju** (ne zahtevaju *hard fork* blokčejna niti izmenu jezgra `ot-node`-a) i dizajnirani su da budu odmah upotrebljivi u produkciji.

---

## 2. Struktura foldera (Monorepo)

Napravi sledeću strukturu foldera i snimi odgovarajući `SPEC.md` u svaki od njih:

```text
dkg-pqc-suite/
├── 00_MASTER_ARCHITECTURE.md        # Ovaj fajl (globalna pravila za agenta)
├── Cargo.toml                       # Rust workspace konfiguracija
├── pqc-dkg-signer/                  # Modul 1: Hibridno PQC potpisivanje Knowledge Assets
│   └── SPEC.md
├── pqc-tls-proxy-connector/         # Modul 2: Fail-closed hibridni TLS 1.3 & MCP proxy
│   └── SPEC.md
├── forensic-audit-bridge/           # Modul 3: SLH-DSA lokalni dokazi + DKG Merkle sidrenje
│   └── SPEC.md
└── dkg-pqc-scanner-cli/             # Modul 4: CBOM i TLS PQC dijagnostički skener
    └── SPEC.md
```

---

## 3. Model pretnji (Threat Model)
1. **Kompromitacija eliptičkih krivih (ECC Break):** Napadač falsifikuje `Ed25519` ili `secp256k1` potpise na blokčejnu ili P2P sloju.
   * *Mitigacija:* Svaki *Knowledge Asset* i dokazni paket nosi nezavisan NIST PQC potpis (`ML-DSA-65` ili `SLH-DSA`) unutar samog sadržaja, čiji je integritet zaštićen Merkle heširanjem.
2. **Harvest Now, Decrypt Later (HNDL):** Napadač danas snima TLS saobraćaj ka DKG čvorovima ili API-jima za forenzičke dokaze i dekriptuje ga kasnije.
   * *Mitigacija:* Forsiranje hibridnog TLS 1.3 (`X25519MLKEM768`) sa strogim *fail-closed* ponašanjem.
3. **Downgrade i parser napadi:** Napadač manipuliše hibridnim zaglavljima da natera klijenta da verifikuje samo klasični (ECC) potpis i ignoriše PQC potpis.
   * *Mitigacija:* Verifikacija u hibridnom režimu **mora** biti logičko `AND` (oba potpisa moraju proći).

---

## 4. Obavezna pravila za AI Coding Agenta
Prilikom implementacije bilo kog modula, agent **MORA** da poštuje sledeća pravila:

1. **ZABRANJENA sopstvena kriptografija:** Koristiti isključivo proverene, standardizovane Rust biblioteke koje prate NIST FIPS 203 (`ML-KEM`), FIPS 204 (`ML-DSA`) i FIPS 205 (`SLH-DSA`), kao i `rustls`, `sha2`, `blake3`, `ed25519-dalek`.
2. **Fail-Closed po defaultu:** Ako PQC potpis nedostaje, neispravan je, ili TLS veza ne podržava hibridni KEM, operacija **mora** da vrati grešku. Spuštanje na klasični režim je dozvoljeno samo eksplicitnim `--allow-legacy-fallback` flagom uz jasno upozorenje u logovima.
3. **Bez curenja tajni:** Privatni ključevi se nikada ne loguju, koriste `zeroize` pri oslobađanju iz memorije i čuvaju se kriptovani (`AES-256-GCM` + `Argon2id`).
4. **Deterministički testovi:** Svaki modul mora imati unit i integracione testove koji obavezno pokrivaju:
   * *Happy path* (uspešno potpisivanje/verifikacija/prenos).
   * *Tamper test* (izmena 1 bajta u payload-u mora oboriti verifikaciju).
   * *Downgrade test* (uklanjanje PQC potpisa iz hibridnog paketa mora oboriti verifikaciju).