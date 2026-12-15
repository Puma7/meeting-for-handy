<p align="center"><img src="assets/handymeeting.svg" width="76" alt="Meeting for Handy-Logo"></p>
<h1 align="center">Meeting for Handy</h1>
<p align="center"><strong>Dein Meeting. Dein Computer. Dein Transkript.</strong></p>
<p align="center">Lokale Aufnahme, Live-Transkript und Meeting-Notizen mit Originalzitaten.</p>

<p align="center">
<a href="https://github.com/Puma7/meeting-for-handy/releases/latest">Download</a> ·
<a href="README.md">English</a> ·
<a href="docs/USER-GUIDE.md">Benutzerhandbuch (englisch)</a> ·
<a href="https://github.com/Puma7/meeting-for-handy/releases">Änderungen</a> ·
<a href="https://github.com/Puma7/meeting-for-handy/issues">Feedback</a>
</p>

Meeting for Handy ist eine eigenständige **Rust-/Tauri-Companion-App für [Handy](https://github.com/cjpais/Handy)**. Sie nimmt den Computerton von Zoom, Teams oder anderen Meeting-Apps und auf Wunsch dein Mikrofon als getrennte Spur auf und transkribiert lokal, während das Meeting läuft. Eine Live-Zusammenfassung hält währenddessen mit; danach entstehen belegte Zusammenfassungen, Entscheidungen und To-dos – ohne Audio in die Cloud zu schicken.

## Welche App passt zu mir?

**Für einfache Meeting-Transkripte empfehlen wir [Yogurt](https://github.com/FrigadeHQ/yogurt#readme).** Die App transkribiert Meetings und erstellt Zusammenfassungen lokal unter Windows, Linux und auf Macs mit Apple Silicon ab macOS 14.4. Wenn du einem unterstützten Anruf in Zoom, Teams oder Google Meet beitrittst, kann Yogurt dich an die Aufnahme erinnern.

Yogurt wählt die Modelle passend zu deinem Rechner aus. Mit **Meeting for Handy** kannst du selbst ein kompatibles Sprachmodell aus Handy auswählen und ein eigenes Textmodell für Zusammenfassungen einrichten. Die App läuft auch auf Intel-Macs ab macOS 15.

Wir pflegen Meeting for Handy in geringerem Umfang weiter. Der Schwerpunkt liegt auf zuverlässiger Aufnahme und Fehlerbehebungen.

**In Entwicklung für macOS** · Mit der [Anruferkennung](docs/USER-GUIDE.md#macos-call-detection-unreleased) kannst du für die Desktop-Apps Zoom und Teams eine Rückfrage oder eine ausdrücklich freigegebene automatische Aufnahme wählen. Standard bleibt der manuelle Start. Die Prüfung auf echten Macs steht noch aus.

## Download

**[Aktueller Release](https://github.com/Puma7/meeting-for-handy/releases/latest)** – unter *Assets* das passende Paket wählen. Was sich in jeder Version geändert hat, steht auf der [Release-Seite](https://github.com/Puma7/meeting-for-handy/releases).

| System | Paket | Voraussetzung |
| --- | --- | --- |
| Windows 10/11 · x64 | Setup-EXE oder ZIP ohne Installation | WebView2 und Microsoft Visual C++ x64 |
| Ubuntu 22.04+ / Debian 12–13 · x64 | DEB | PulseAudio oder PipeWire-Pulse |
| Mac · Apple Silicon | `osx-arm64`-DMG | macOS 15+, Aufnahmeberechtigungen |
| Mac · Intel | `osx-x64`-DMG | macOS 15+, Aufnahmeberechtigungen |

Unter Windows installiert das Setup nach `%LOCALAPPDATA%\Programs\Meeting for Handy` und legt einen Startmenü-Eintrag an. Ein neueres Setup aktualisiert die App an derselben Stelle; Aufnahmen und Einstellungen bleiben erhalten. Die App kann auch selbst nach Updates suchen.

Die Pakete sind nicht codesigniert (macOS: ad hoc signiert, nicht notarisiert), daher kann das Betriebssystem vor dem ersten Start warnen. Schutzfunktionen dafür nicht abschalten. Echte Mac-/Linux-Geräteaufnahmen und ein vollständiger Zweistundentest der Rust-App stehen noch aus; zuerst mit einem unkritischen Meeting testen. [Messungen und offene Grenzen](TEST_REPORT.md).

## Was die App kann

| Aufnehmen | Verstehen | Kontrolle behalten |
| --- | --- | --- |
| Getrennte Spuren für Computerton und optional Mikrofon, mit Live-Pegeln | Lokale Streaming-Spracherkennung mit kompatiblen Handy-Modellen | Die Audiosicherung läuft weiter, auch wenn die Erkennung ausfällt |
| Live-Transkript mit Suche, Pause und Mikrofon stummschalten | **Live-Zusammenfassung** im Meeting: Verlauf, Entscheidungen, Aufgaben, Fragen | Lokale Historie mit Suche, Namen, VIP-Markierung, Archiv und Audiokopien |
| Export als TXT, Markdown oder JSON und Sitzungsordner per Klick | Nachbearbeitung mit eigenen Vorlagen und Tabs | Originaltranskripte und jede Auswertungsfassung bleiben erhalten |

Jede Aussage einer Zusammenfassung verweist auf einen vorhandenen Transkriptabschnitt und ein wörtliches Zitat; unbekannte Zuständige und Termine bleiben unbekannt. Ergebnisse bleiben KI-Entwürfe zum Prüfen.

Unter **Historie** kannst du Meetingnamen und gespeicherte Transkripte lokal durchsuchen. Zeitraum, VIP-Markierung und „Nur Treffer im Transkript“ grenzen die Suche ein. Ein Transkripttreffer öffnet den Originalabschnitt. Bei der Rückkehr zur Historie bleiben Suchbegriff und Filter erhalten.

Unter **Meetings befragen** kannst du mit dem eingerichteten lokalen Textmodell eine freie Frage über mehrere Meetings stellen. Die App sucht anhand von Begriffen aus der Frage und übergibt höchstens acht passende Transkriptstellen. Zeitraum und VIP-Filter gelten auch hier. Die Antwort besteht aus geprüften wörtlichen Zitaten. **Originalstelle öffnen** springt zur jeweiligen Textstelle. Nach der Rückkehr zur Historie kannst du weitere Belege derselben Antwort öffnen.

Du kannst die Frage auf bis zu zwölf ausgewählte Meetings begrenzen oder sie in den Sitzungsdetails an genau dieses Meeting richten. Bei Transkripttreffern in der Historie kannst du den gespeicherten Originalton als kurze Vorschau laden. Die Vorschau läuft bei direkt anschließenden, verifizierten Abschnitten auf derselben Spur weiter. In der erweiterten Ansicht kannst du belegte Einträge einzeln bestätigen und den Auswertungsstand mit dem Bearbeitungsstatus als JSON speichern.

Die Aufnahme-Einrichtung bietet eine synthetische Funktionsprobe für Audiospeicherung, Transkriptionssoftware und das gewählte lokale Textmodell. Über eine lokale Kalenderdatei kannst du einen Termin zur Vorbereitung wählen und Titel und Vorlage übernehmen. Der Aufnahmestart bleibt eine eigene Handlung.

Über **Einstellungen → Daten und Wartung → Sitzungsspeicher verschlüsseln** erstellst du eine geprüfte Kopie deines nativen Profils. Windows braucht dafür ein lokales NTFS-Laufwerk mit EFS. macOS verwendet ein verschlüsseltes Laufwerksabbild. Linux braucht das systemweit installierte `gocryptfs` und funktionierendes FUSE. Unter macOS und Linux legst du beim Erstellen eine Passphrase fest und gibst sie zum Öffnen erneut ein. Neue Sitzungen und der neu aufgebaute Suchindex liegen im geschützten Speicher. Die vorhandenen Dateien und privaten Arbeitsbereichsentwürfe bleiben im Originalprofil erhalten. [Geschützte Profile und Wiederherstellung](docs/RUST_STORAGE.md#encrypted-session-storage)

Eine **verschlüsselte Kopie** einer einzelnen gespeicherten nativen Sitzung erstellst du in den Sitzungsdetails. Unter **Einstellungen → Daten und Wartung** stellst du sie mit der Passphrase oder dem separat angezeigten Wiederherstellungsschlüssel in einem separaten Profil wieder her. Bewahre beide Zugangsdaten getrennt von der Sicherung auf.

![Transkript und lokale Dateien in Meeting for Handy](assets/screenshots/transcript-light.png)
*Echte App-Komponenten mit künstlichen Demo-Inhalten. Deutsch und Englisch sind enthalten.*

![Nachbearbeitung mit Originalbelegen](assets/screenshots/analysis-light.png)

## Das erste Meeting

1. **Handy** installieren und dort ein kompatibles **Streaming-Sprachmodell** herunterladen. Meeting for Handy liest Handys Modellliste; Modellgewichte sind nicht im Download enthalten.
2. Das passende Paket installieren (Windows-Setup oder ZIP, Linux-DEB über den Paketmanager, Mac-App aus der DMG in „Programme“).
3. **Meeting → Aufnahme einrichten:** Namen, Sprachmodell und die Tonausgabe der Meeting-App wählen. Für eine eigene Spur das Mikrofon einschalten.
4. Kurz testen und beide Pegel prüfen. Die Tonausgabe kann auch andere Programme enthalten.
5. Meeting beenden, Transkript lesen und **Dieses Meeting auswerten** wählen. **Sitzungsordner öffnen** zeigt Audio, Journale, Exporte und Auswertungen.

Für Zusammenfassungen braucht es zusätzlich ein lokales Textmodell: **Ollama** oder **LM Studio**. Die App findet beide auf diesem Computer, schlägt passend zum Arbeitsspeicher Gemma 4 E2B/E4B vor und kann den Vorschlag über Ollama laden. Ein Sprachmodell allein schreibt keine Notizen.

Live-Zusammenfassungen halten das gewählte lokale Modell bis zum gespeicherten Abschluss reserviert; bei fehlgeschlagenem Abschluss bleibt es für die Wiederaufnahme verfügbar. LM Studio benötigt native REST-v1-Unterstützung und eine bestätigte eigene Modellinstanz.
Für die erste eigene Ladung bei der Vorbereitung einer Auswertung oder Live-Zusammenfassung darf der ausgewählte LM-Studio-Modellschlüssel keine geladene Instanz haben. Eine bereits geladene fremde Instanz wird weder übernommen noch entladen; die App lädt dann keine zweite Kopie. Eine bereits bestätigte eigene Reservierung wird wiederverwendet.
Ollama verwendet eine gemeinsame serverseitige Lebensdauer statt eigener Instanzen je Client. Beim letzten eigenen Abschluss endet die Erneuerung ohne Entladeanfrage oder Zurücksetzen einer alten Lebensdauer. Das Modell kann daher bis zum Ablauf der bestehenden endlichen Frist warm bleiben (normalerweise bis zu 300 Sekunden nach der letzten Anfrage); andere Clients können sie verlängern. LM Studio gibt weiterhin nur die exakt bestätigte eigene Instanz frei.
Native Modellreservierungen verwenden von Bestandsabfrage bis Ladung, Auswertung und Freigabe dieselbe konkrete Loopback-Adresse. Dabei bedeutet localhost 127.0.0.1; für einen ausschließlich über IPv6 erreichbaren Dienst muss [::1] ausdrücklich eingerichtet werden. Ist die Ablaufzeit eines bereits geladenen Ollama-Modells unlesbar, stoppt die Vorbereitung vor jeder Modelländerung; seine Aufbewahrung wird nicht geraten.
Siehe [Anbietervoraussetzungen, Referenzprüfung und Grenzen](docs/validation/local-model-residency-20261030.md).

## Datenschutz und Grenzen

- **Audio bleibt lokal.** Die Spracherkennung läuft in eigenen lokalen Prozessen und nutzt Handys Modelldateien.
- **Lokale Textmodelle sind Standard.** Ein Cloud-Anbieter ist optional und braucht für jeden Lauf deine ausdrückliche Freigabe; er erhält Text, Quellenkennungen und Arbeitsaufträge, nie Audio oder Dateipfade. Es gibt keinen automatischen Cloud-Ersatz und keinen System-Proxy.
- **Schlüssel gelten nur für die App-Sitzung**, außer du legst sie in Credential Manager, Keychain oder Secret Service ab.
- **Wiederherstellung:** Gesicherte Schreibpunkte überstehen getestete Prozessabbrüche; die letzten unbestätigten Sekunden können fehlen. Das ist kein Schutz bei Stromausfall. Aufnahmen, Transkripte und Auswertungen werden nie automatisch gelöscht.
- **Zwei Spuren sind keine Personenerkennung.** Namen werden nur nach deiner Bestätigung zugeordnet; optionale Sprecherexperimente liefern neutrale Kennungen je Abschnitt.
- **Keine versteckte Aufnahme.** Lokale Agenten brauchen für jede Aufnahme eine sichtbare Freigabe und eine eigene Mikrofonfreigabe ([Agentenprotokoll](docs/RUST_AGENT_PROTOCOL.md)).

Das Standardprofil speichert lesbare Dateien im lokalen Anwendungsdatenordner `HandyMeeting/RustBeta` (Name aus Kompatibilitätsgründen beibehalten). Ein Synchronisierungsdienst mit Zugriff auf diesen Ordner kann sie hochladen.

## Im Handy-Ökosystem

Die Companion-Richtung entstand aus [Handy Discussion #1923](https://github.com/cjpais/Handy/discussions/1923). Meeting for Handy liest installierte Modelle und nutzt die transcribe.cpp-Bindings mit festgelegter nativer Laufzeit; Handy-Einstellungen, Schlüssel und Modelle werden nie verändert. Meeting for Handy ist **kein offizielles Handy-Produkt**. [Vorschlag für eine Companion-Schnittstelle](docs/HANDY_UPSTREAM_PROPOSAL.md).

## Entwicklung

[Build und Prüfungen](docs/RUST_BUILD.md) · [Veröffentlichen](docs/RELEASING.md) · [CI](docs/CI.md) · [Lokale Dateien](docs/MEETING_FILES.md) · [Geräteprüfplan](docs/NATIVE_VALIDATION.md) · [Roadmap](docs/OPTIONAL_FEATURE_ROADMAP.md) · [Mitwirken](CONTRIBUTING.md) · [Sicherheit](SECURITY.md)

| Ordner | Inhalt |
| --- | --- |
| `crates/` | Rust-Bibliotheken: Aufnahme und Sitzungen (`meeting-core`), Notizen und Live-Zusammenfassung (`meeting-notes`), Handy-Erkennung (`handy-bridge`) |
| `apps/desktop/` | Tauri-App: Rust-Backend (`src-tauri/`) und React-Oberfläche (`src/`) |
| `scripts/` | Build-, Paket-, Installer- und Release-Skripte mit ihren Tests |
| `docs/` | Dokumentation; `docs/evidence/` enthält Messprotokolle, `docs/legacy/` die Unterlagen des C#-Prototyps |
| `licenses/` | Original-Lizenztexte aller mitgelieferten Abhängigkeiten |

**Releases:** Auf GitHub einen Release mit neuem Tag (`v1.2.3`) erstellen – Version, Pakete und Release-Notizen entstehen automatisch ([Ablauf](docs/RELEASING.md)).

**Alter C#-Prototyp:** `src/`, `verify.ps1`, `build.ps1`, `setup-native.ps1`, `global.json`, `NuGet.config`, `System.Numerics.Tensors.*`, `licenses/nuget/`, `licenses/nuget-packages.json`, `licenses/Avalonia-MIT.txt` und `licenses/Inter-OFL.txt` gehören zu den früheren C#-Prototypen (0.4/0.5). Die CI prüft sie noch mit, sie werden aber nicht mehr ausgeliefert. **Mit Version 2.0 werden sie entfernt**; danach enthält das Repository nur noch das Rust-Projekt.

MIT-Lizenz. Dank an Handy, transcribe.cpp, Tauri und die verwendeten Bibliotheken; ihre Hinweise stehen in [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) und `licenses/`.

## Ein Meeting dauerhaft entfernen

Wähle in der **Historie** die Papierkorb-Aktion eines nativen Meetings oder **Meeting löschen** in seiner Detailansicht. Beende zuerst laufende Arbeiten. Prüfe das benannte Meeting und tippe das angezeigte Bestätigungswort ein. Die App entfernt dann dessen appverwaltete Audiodateien, Transkripte einschließlich appverwalteter Sicherungskopien, Auswertungen und zugeordnete Kopien ohne Papierkorbkopie. Nach einer unterbrochenen Löschung sind eine neue Vorschau und Bestätigung in der Historie erforderlich. Externe Exporte, zusätzliche Dateiverknüpfungen (Hardlink-Kopien), die Zwischenablage, externe Backups, importierte externe Originale und Anbieterhistorien bleiben außerhalb dieser Aktion. Modellspeicher sowie Betriebssystem- und Gerätespuren werden damit nicht bereinigt; eine physische oder forensische Restlosigkeit wird nicht garantiert. Die Koordination schützt kooperierende App-Prozesse; ältere Programme ohne diese Sperren und feindliche Dateisystemschreiber bleiben außerhalb dieser Zusage. Siehe [Umfang und Prüfnachweise](docs/validation/permanent-meeting-deletion-20261030.md).
