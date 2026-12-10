# Update-Log

Alle wichtigen Änderungen an Vertex. Neueste Version oben.

## [0.1.0] – 2026-12-10

Erste lauffähige Version: Bibliothek aus Steam, Epic und eigenen Spielen, Spielzeit-Tracking und ein komplett neues Design.

### Bibliothek
- **Steam:** installierte Spiele werden automatisch erkannt. Nicht installierte kommen aus lokalen Steam-Dateien oder, mit eigenem API-Key, vollständig über die Steam Web API.
- **Epic Games:** Erkennung über die Launcher-Manifeste, mit der Installationsliste des Launchers als Rückfall. Datenordner aus Registry und `%ProgramData%`.
- **Eigene Spiele:** über „Add game“ eine beliebige `.exe` hinzufügen (z. B. Minecraft), mit eigenem Namen und Cover-Bild.
- **Artwork:** Cover, Breitbild, Hintergrund, Logo und Icons für Steam- und Epic-Spiele, auch für neuere Steam-Spiele.
- **Filter und Sortierung:** Favoriten, Steam, Epic, „Other“, installiert oder nicht; sortieren nach Name, zuletzt gespielt, Spielzeit und Größe.
- **Favoriten:** eigener Filter, eigene Reihe oben in der Library und ein Stern auf dem Cover.
- **Reihen** („Last Played“, „Most Played“, „Favorites“) lassen sich horizontal scrollen: Pfeile am Rand, mit der Maus ziehen, Trackpad oder Shift + Mausrad.

### Spiele starten und beenden
- **Play** startet über Steam, Epic oder direkt die `.exe`; nicht installierte Steam-Spiele öffnen den Installationsdialog.
- **Stop:** solange ein Spiel läuft, wird aus Play „Stop“. Zuerst wird normal geschlossen (das Spiel kann speichern), reagiert es nicht, gibt es „Force quit“.
- **Info-Fenster** per Klick auf ein Spiel: Beschreibung, Genres, Entwickler, Release und Metacritic (aus dem Steam-Store), Spielzeit, Größe, Installationsordner, Store-Seite, Bearbeiten und Entfernen bei eigenen Spielen.
- Option: Vertex beim Spielstart minimieren.

### Spielzeit und Activity
- **Lokales Spielzeit-Tracking:** Vertex erkennt laufende Spiele an ihren Prozessen und speichert jede Sitzung auf dem PC. Abstürze oder Beenden während eines Spiels werden beim nächsten Start nachgetragen.
- **Activity-Seite:**
  - „Playing now“ mit Stop-Knopf
  - Kennzahlen: heute, 7 und 30 Tage, Spieltage, aktuelle und längste Serie
  - Kalender der letzten 12 Monate
  - Spielzeit pro Tag
  - Top-Spiele
  - Sitzungsprotokoll nach Tagen
- „Zuletzt gespielt“ für Spiele, bei denen der Store keine Angabe liefert (z. B. Epic), kommt aus den Vertex-Sitzungen.

### Design
- Monochromes Schwarz-Design mit eigener Titelleiste, schwebender Navigation und abgestimmten Animationen.
- **Home** als Vollbild-Hero mit dem Artwork des gewählten Spiels; nach unten scrollen gleitet in die Library, ganz oben nach oben scrollen zurück.
- Eigenes Vertex-Logo in Titelleiste, Favicon und App-Icon.
- Suche mit `Ctrl` + `K`.
- Option für reduzierte Animationen; folgt sonst der Windows-Einstellung.

### Settings
- Tabs **General**, **Steam**, **Hardware**, **Stats** und **About**.
- **General:** Startseite, Minimieren beim Spielstart, Animationen, Spielzeit-Tracking an/aus.
- **Steam:** Konto und optionaler API-Key (bleibt lokal).
- **Hardware:** CPU, GPU, Arbeitsspeicher und Laufwerke mit Live-Auslastung.
- **Stats:** Kennzahlen und Tabelle aller Spiele.
- **About:** Version, Ordner der Spielzeit-Daten, Datenschutz, Tastenkürzel und eine Diagnose der Epic-Erkennung zum Kopieren.

### Behoben
- Animationen liefen in der gebauten App praktisch nicht (Zeitangaben wurden als Millisekunden statt Sekunden gelesen).
- Spiel-Icons luden nicht (falscher Steam-CDN-Server).
- Neue App-Icons landeten erst nach einem kompletten Neubau im Programm.
- Fensterknöpfe waren auf hellen Spielhintergründen kaum zu sehen.
- Dauerhaft laufende Programme aus der Steam-Bibliothek (z. B. Wallpaper Engine) wurden als Spielzeit gezählt.

### Datenschutz
Spielzeit, Favoriten und Einstellungen bleiben auf dem PC. Ins Netz gehen nur Bilder von Steam und Epic, Store-Infos (es wird nur die App-ID gesendet) und, mit API-Key, die Abfrage der eigenen Steam-Bibliothek.
