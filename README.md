# LokalaAppar för Mac

*Version 0.1.0, 2026-12-07*

LokalaAppar som ett eget Mac-program med ikon i Dock och i Program-mappen. Programmet är ett skal runt lokalaappar.se. Allt innehåll hämtas från servern hos Loopia, precis som i webbläsaren. När du laddar upp nya filer till Loopia får alla som har programmet den nya versionen direkt. Själva programmet behöver bara byggas om när skalet ändras.

## Så fungerar det

| Gör så här | Det händer |
|---|---|
| Klicka på en lapp | Appen öppnas i samma fönster |
| **⌘-klick**, **⇧-klick** eller **mittenklick** på en lapp | Appen öppnas i ett **eget fönster** |
| En länk som sidan öppnar i ny flik | Öppnas i ett eget fönster |
| **⌘N** | Nytt fönster med startsidan |
| **⇧⌘N** | Sidan du står på öppnas i ett nytt fönster |
| **⇧⌘O** | Sidan du står på öppnas i den vanliga webbläsaren |
| **⌘[** och **⌘]** | Bakåt och framåt |
| **⌘R** | Ladda om |
| **⇧⌘H** | Tillbaka till startsidan |
| **⌘+**, **⌘−**, **⌘0** | Större text, mindre text, normal storlek |
| Länk till en annan webbplats | Öppnas i den vanliga webbläsaren |

- Alla fönster delar inloggning. Loggar du in via KONTO i ett fönster är du inloggad i de andra också.
- Fönstrets namn följer sidans titel, så det syns i menyn *Fönster* och i Mission Control vilken app som är vilken.
- Programmet kommer ihåg storlek och plats på fönstren till nästa gång.
- Stänger du sista fönstret fortsätter programmet att köra, som andra Mac-program. Klicka på ikonen i Dock för att öppna ett nytt fönster. **⌘Q** avslutar.
- Utan internet visas en sida som säger det. Startsidan öppnas av sig själv när datorn är uppkopplad igen.

Sidorna på lokalaappar.se behöver inte ändras för att det här ska fungera.

## Bygga programmet i GitHub

1. Lägg alla filer i den här mappen i ett repo på GitHub (till exempel *lokalaappar-mac*), i grenen **main**.
2. GitHub bygger programmet av sig själv. Följ bygget under fliken **Actions**. Det tar 10–15 minuter första gången.
3. När bygget är klart: öppna bygget i Actions och ladda ned **LokalaAppar-mac** längst ned under *Artifacts*. Där finns `LokalaAppar_0.1.0_universal.dmg`.
4. **En version att dela med andra:** skapa en tagg som börjar med v, till exempel `v0.1.0`. Då lägger GitHub .dmg-filen under **Releases** med en egen länk.

Programmet fungerar på alla Mac-datorer med macOS 11 eller senare, både Apple Silicon (M1–M4) och äldre Intel-datorer.

## Installera

1. Öppna .dmg-filen och dra **LokalaAppar** till **Program**.
2. Programmet är inte signerat av Apple än. Första gången säger macOS därför att programmet inte kan kontrolleras.
   - Öppna **Systeminställningar → Integritet och säkerhet**. Längst ned står att LokalaAppar blockerades. Klicka på **Öppna ändå**.
   - Det behövs bara en gång per dator.

## Senare: signera med Apple

För att slippa varningen hos medlemmarna behövs ett **Apple Developer-konto** (99 USD per år). Lägg sedan in de här under **Settings → Secrets and variables → Actions** i GitHub, så signerar och notariserar bygget programmet av sig själv:

| Namn | Vad |
|---|---|
| `APPLE_CERTIFICATE` | Certifikatet *Developer ID Application* som .p12, kodat i base64 |
| `APPLE_CERTIFICATE_PASSWORD` | Lösenordet till .p12-filen |
| `APPLE_SIGNING_IDENTITY` | Till exempel `Developer ID Application: Namn (TEAMID)` |
| `APPLE_ID` | Apple-id:t som äger kontot |
| `APPLE_PASSWORD` | Ett appspecifikt lösenord från appleid.apple.com |
| `APPLE_TEAM_ID` | Teamets id, tio tecken |

## Ändra i skalet

| Fil | Vad |
|---|---|
| `src-tauri/src/main.rs` | Allt skalet gör: fönster, meny, vilka adresser som öppnas i programmet |
| `src-tauri/tauri.conf.json` | Namn, version och Mac-inställningar |
| `dist/index.html` | Sidan som visas medan startsidan laddas och när internet saknas |
| `ikon/rita-ikon.py` | Ritar ikonen (tre lappar på en grön tavla). GitHub-bygget gör ikonerna av den. Vill du ha en egen ikon: lägg en egen `app-ikon.png` (1024 × 1024) i repots översta mapp, så används den i stället |

- **Ny version:** ändra `version` i både `tauri.conf.json` och `src-tauri/Cargo.toml`, och skapa en ny tagg (till exempel `v0.2.0`).
- **Startadressen** är `https://lokalaappar.se/`. Den står i `main.rs` och i `dist/index.html`.
- **Bygga på en egen Mac:** installera Rust (rustup.rs) och Node. Kör `npm install`, `python3 ikon/rita-ikon.py` (kräver `pip3 install pillow`), `npm run ikoner` och sedan `npm run bygg`.

## Kontrollerat

- Skalet är byggt och provkört på Linux mot en testsida: vanliga klick, ⇧-klick, mittenklick, länkar som öppnas i ny flik, externa länkar och ⌘N gjorde det de ska.
- **Inte provat än:** själva Mac-bygget i GitHub, och programmet mot den riktiga lokalaappar.se med inloggning via KONTO. Det görs när repot finns.
