[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Shqip](README.sq.md) · [Հայերեն](README.hy.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Čeština](README.cs.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Русский](README.ru.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Romani čhib](README.rmy.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Татарча](README.tt.md) · [Türkçe](README.tr.md) · [Українська](README.uk.md) · [Русиньскый](README.rue.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **PolyTabletop**

Έκδοση: 1.0.0 · Τελευταία ενημέρωση: 2026-11-28

## Τι είναι

Το PolyTabletop είναι μια clean-room συλλογή επιτραπέζιων παιχνιδιών γραμμένη σε Rust: 1200 παιχνίδια που παίζονται εναντίον του υπολογιστή, στο τερματικό ή σε γραφικό παράθυρο, καθώς και παιχνίδι με κοινό πληκτρολόγιο και παιχνίδι δύο παικτών μέσω δικτύου.

## Χρήση

- Μεταγλώττιση: `cargo build --release`. Λίστα παιχνιδιών: `polytabletop list`. Παιχνίδι: `polytabletop play chess`.
- Γλώσσα: `--lang xx` ή η μεταβλητή `POLYTABLETOP_LANG` (κωδικοί: en, ro, fr, it, es, pt, de, hu, sq, hy, bg, hr, cs, el, yi, ru, mk, pl, rmy, sr, sk, tt, tr, uk, rue, eo, la); η εντολή `polytabletop langs` τους εμφανίζει.
- Γραφική διεπαφή: `cargo run --release -p polytabletop-gui`· η γλώσσα επιλέγεται στις ρυθμίσεις.
- Νέα έκδοση; Το `polytabletop check-update` ρωτά το `api.github.com` (το GitHub βλέπει τη διεύθυνση IP σας) αν υπάρχει νεότερη έκδοση. Μόνο όταν το ζητήσετε· δεν γίνεται καμία λήψη.

```
cargo build --release
./target/release/polytabletop list
./target/release/polytabletop play chess
./target/release/polytabletop --lang el play go --you two
```

## Παιχνίδια

Αυτή τη στιγμή παίζονται 1200 παιχνίδια, στο τερματικό και στη γραφική διεπαφή, στις εξής κατηγορίες:

| Κατηγορία | Παιχνίδια |
|---|---|
| Αφηρημένα | 100 |
| Κλασικά | 100 |
| Οικογενειακά | 100 |
| Στρατηγικής | 100 |
| Πάρτι | 100 |
| Συνεργατικά | 100 |
| Χαρτιά | 100 |
| Παιχνίδια ρόλων (RPG) | 100 |
| Μινιατούρες | 100 |
| Συλλεκτικά χαρτιά (TCG) | 100 |
| Παιδικά | 100 |
| Ζάρια | 100 |
| **Σύνολο** | **1200** |

## Γλώσσες

Το PolyTabletop μιλά 27 γλώσσες (English, Română, Français, Italiano, Español, Português, Deutsch, Magyar, Shqip, Հայերեն, Български, Hrvatski, Čeština, Ελληνικά, ייִדיש, Русский, Македонски, Polski, Romani čhib, Српски, Slovenčina, Татарча, Türkçe, Українська, Русиньскый, Esperanto, Latina). Η γραμμή εντολών, η γραφική διεπαφή και ο ιστότοπος είναι μεταφρασμένα και στις 27· οι τίτλοι και οι κανόνες των παιχνιδιών είναι μεταφρασμένοι όπου υπάρχει μετάφραση, αλλιώς εμφανίζονται στα αγγλικά. Τα γίντις γράφονται από δεξιά προς τα αριστερά. Οι μεταφράσεις δεν έχουν ελεγχθεί από φυσικούς ομιλητές.

## Clean-room και εμπορικά σήματα

Οι κανόνες προέρχονται μόνο από δημόσιες περιγραφές των παιχνιδιών· δεν χρησιμοποιείται κώδικας, κείμενο, γραφικά ή δεδομένα εμπορικών προϊόντων. Ονόματα μαρκών δεν χρησιμοποιούνται ποτέ σε αναγνωριστικά, τίτλους ή περιεχόμενο.

## Άδεια

`Apache-2.0`· τα πλήρη κείμενα στα [LICENSE](LICENSE). Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Συντελεστές

Δημιουργός: Alexio (Alexandru-Ionuț Chiuță), μέρος της σειράς trade-free εφαρμογών «Fără Frontiere» («χωρίς σύνορα»). Επικοινωνία: alexio@trom.tf. Σελίδα παρουσίασης: <https://polytabletop.chiuta.ro>.

Πλήρης τεκμηρίωση (στα αγγλικά και στα ρουμανικά): [README.md](README.md), [docs/](docs/).
