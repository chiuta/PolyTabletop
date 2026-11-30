# Joc în rețea (doi oameni)

```
polytabletop host ID [--port P] [--seed N] [--side 1|2|random] [--timeout SECUNDE] [--bind ADRESA] [--token T]
polytabletop join HOST:PORT [--token T]
```

`host` ascultă implicit doar pe `127.0.0.1:P` (implicit 7878; mod sigur: nimeni din rețea nu se poate conecta). Pentru un adversar
de pe altă mașină: `--bind 0.0.0.0` (sau IP-ul interfeței) și, recomandat, `--token SECRET` (sau variabila `POLYTABLETOP_TOKEN`,
ca secretul să nu apară în lista de procese); adversarul rulează `join HOST:PORT --token SECRET`. Fără token, serverul deschis rețelei
afișează un avertisment: protocolul nu are altă autentificare și nu este criptat (tokenul circulă în clar; pe internet folosiți un tunel SSH/VPN).
Tokenul: 1-128 caractere fără spații; se compară în timp constant; un token greșit primește `ERR` și conexiunea se închide.
Host-ul joacă el însuși ca Jucătorul 1 (sau 2 / aleatoriu cu `--side`)
și așteaptă un client. `join` se conectează și primește cealaltă latură. În terminal: o mutare, `?` (mutările legale),
`state`, `chat TEXT`, `q`. Fiecare parte vede doar informația ei privată (`set_viewer(Some(latură))`).
Atenție: jocurile care nu implementează `set_viewer` (vezi `HOTSEAT_SAFE`) pot arăta informație privată în STATE.

## Protocol `polytabletop/1`

Linii UTF-8 terminate cu `\n`; comenzile nu țin cont de majuscule; linie de la client maxim 1024 octeți.

Client → server: `HELLO polytabletop/1 [TOKEN]`, `MOVE text`, `LEGAL` (doar la rândul tău), `STATE` (retrimite starea), `chat TEXT`
(max 200 caractere, retransmis adversarului), `QUIT`.

Server → client:

| Mesaj | Sens |
|---|---|
| `HELLO polytabletop/1` | răspuns la handshake |
| `START id seed latură` | jocul începe; latură = 1 sau 2 |
| `STATE tură n` + `n` linii | randarea pentru acest jucător; tură = 1/2 (cine mută) sau 0 (terminat) |
| `OK mutare` / `ERR motiv` | rezultatul unui `MOVE` / orice eroare |
| `LEGAL m1<TAB>m2...` | mutările legale ale celui la rând |
| `CHAT latură text` | mesaj de la adversar |
| `END win1\|win2\|draw\|aborted motiv` | sfârșit; apoi conexiunea se închide |

Serverul este autoritar: singurul joc (`GameObj`) e la el, orice `MOVE` trece prin `GameObj::play`; mutarea adversarului
nu se retransmite (ar putea fi privată), clientul primește noul `STATE`. Handshake-ul are timeout (10 s); cine nu mută în
`--timeout` secunde (600 implicit) pierde; deconectarea sau excluderea (30 de linii greșite) dă `END aborted`; linii prea
lungi, UTF-8 invalid, comenzi necunoscute primesc `ERR`; conexiunile în plus primesc `ERR jocul este plin`.
Codul: `polytabletop/src/net.rs`, `polytabletop/src/proto.rs`; teste: `polytabletop/tests/net_loopback.rs`.

Protecții suplimentare (testate în `polytabletop/tests/adv_net.rs`): handshake-ul are termen absolut (un client care trimite
un octet pe rând nu ține conexiunea deschisă), cel mult 64 de handshake-uri simultane (8 per adresă IP), coada internă de
evenimente e mărginită, peste 20 de linii `chat` pe secundă se socotesc greșeli (excludere la 30, ca la liniile invalide), o conexiune
care nu mai citește (scriere blocată 5 s) abortează jocul, un panic în codul jocului respinge mutarea (poziția se restaurează)
în loc să oprească serverul, `--timeout` se limitează (fără depășiri de `Instant`). Clientul scoate caracterele de control
din textul primit (nicio secvență ESC de la un server rău intenționat), încearcă toate adresele rezolvate, nu așteaptă
HELLO la nesfârșit și trimite `QUIT` când stdin se închide.
