# Screen Time Manager

[English](README.md) | [Русский](README_RU.md) | **Deutsch**

Eine einfache Windows-App, um die Computerzeit Ihres Kindes zu verwalten. Legen Sie tägliche Limits fest – ist die Zeit abgelaufen, wird der Bildschirm gesperrt, bis Sie den Code eingeben.

Keine komplizierte Einrichtung. Keine speziellen Konten nötig. Einfach starten und die Limits konfigurieren.

Es wurde bestätigt, dass Fortnite, Roblox und Minecraft wirksam blockiert werden.

---

## Was die App kann

- **Tägliche Zeitlimits** - Legen Sie für jeden Tag ein anderes Limit fest (z. B. 2 Stunden an Schultagen, 4 Stunden am Wochenende)
- **Timer-Anzeige** - Ein unauffälliger Timer sitzt in der unteren rechten Ecke, direkt über dem Windows-Hinweis „Windows aktivieren“. Er sieht wie einfacher Text aus; bei Mausberührung erhält er einen soliden Hintergrund
- **Warnungen** - Warnt das Kind, bevor die Zeit abläuft („Noch 10 Minuten!“)
- **Bildschirmsperre** - Ist die Zeit abgelaufen, wird der Bildschirm gesperrt, bis Sie den Code eingeben
- **Zusätzliche Zeit** - Gewähren Sie bei Bedarf +15, +30 oder +60 Minuten
- **Pausenfunktion** - Kinder können den Timer für Pausen anhalten (mit eingebauten Grenzen gegen Missbrauch)
- **Herunterfahren** - Den Computer direkt vom Sperrbildschirm aus herunterfahren
- **Funktioniert auf allen Monitoren** - Sperrt alle angeschlossenen Bildschirme
- **Nur ein Konto** - Kann an das Windows-Konto des Kindes gebunden werden, sodass die Eltern nie eingeschränkt werden (siehe unten)
- **Lern- und Freizeitmodus** - Die App startet im Lernmodus: Die Freizeit wird nicht verbraucht, stattdessen wird die Lernzeit mit einem optionalen Tageslimit erfasst. Das Kind kann ohne Code zwischen den Modi wechseln, und Sie erhalten eine Telegram-Benachrichtigung, wenn es in die Freizeit wechselt
- **Offline-Codes** - Einmalige 6-stellige Codes aus einer Authenticator-App entsperren den PC ohne Internet und Telegram

---

## Lern- und Freizeitmodus

Screen Time Manager hat zwei Modi. Die App startet immer im **Lernmodus**, und das Kind kann ohne Code zwischen den Modi wechseln.

- **Lernen** - Das tägliche Freizeitlimit wird nicht heruntergezählt; die verbleibende Freizeit bleibt eingefroren. Stattdessen erfasst die App „Heute gelernt“ und vergleicht es mit einem optionalen täglichen Lernlimit (in den Einstellungen festlegen; Standard sind 180 Minuten, `0` bedeutet kein Limit). Ist das Lernlimit erreicht, erscheint derselbe Sperrbildschirm wie bei abgelaufener Freizeit.
- **Freizeit** - Das normale Tageslimit wird wie bisher heruntergezählt.

**So wird gewechselt:**
- Beim Start erscheint unten rechts ein kleines Banner mit der Schaltfläche **Freizeit**; klicken Sie darauf, um zu wechseln. Das Banner blendet sich nach etwa 10 Sekunden aus.
- Wählen Sie im Taskleisten-Menü **Modus: Lernen** oder **Modus: Freizeit** (ein Häkchen zeigt den aktiven Modus).
- Senden Sie in Telegram `/mode`, um den aktuellen Modus zu sehen, oder `/mode learning` / `/mode personal`, um zu wechseln. Die Inline-Tastatur enthält außerdem die Schaltflächen **📚 Lernen** und **🎮 Freizeit**.

In der Freizeit ändern `/extend` und `/reduce` die verbleibende Freizeit; im Lernmodus erhöhen bzw. verringern sie stattdessen das heutige Lernlimit. Der Elternteil erhält eine Telegram-Benachrichtigung, sobald das Kind in die Freizeit wechselt (standardmäßig in den Einstellungen aktiviert). Die Zeit in jedem Modus wird in der Heutigen Statistik sowie in den Telegram-Befehlen `/today` und `/history` angezeigt.

Der Unterrichtsmodus (`/whitelist 90`, maximal 240 Minuten) ist eine separate Funktion: Solange er aktiv ist, werden beide Zähler eingefroren, und `/whitelist off` beendet ihn vorzeitig. Pause und Leerlaufpause funktionieren ebenfalls in beiden Modi und frieren beide Zähler ein.

---

## Erste Schritte

1. **App starten** - Doppelklicken zum Starten. Oben rechts erscheint ein kleiner Timer.

2. **Taskleisten-Symbol finden** - Suchen Sie das Uhrsymbol im Infobereich der Taskleiste (unten rechts auf dem Bildschirm, neben der Uhr).

   ![Symbol in der Taskleiste](docs/images/tray.png)

3. **Menü öffnen** - Rechtsklick auf das Taskleisten-Symbol zeigt alle Optionen.

   ![Taskleisten-Menü](docs/images/menu.png)

4. **Einstellungen öffnen** - Klicken Sie auf „Einstellungen...“ und geben Sie den Code ein (Standard: `0000`).

   ![Codeeingabe](docs/images/passcode-entry.png)

5. **Limits konfigurieren** - Legen Sie tägliche Zeitlimits und Warnungen fest und richten Sie optional die Telegram-Fernsteuerung ein.

   ![Einstellungsdialog](docs/images/settings.png)

6. **Code ändern** - Setzen Sie im Abschnitt „Code ändern“ etwas, das Ihr Kind nicht erraten kann!

---

## Wenn die Zeit abgelaufen ist

Ein Bildschirm „Zeit abgelaufen!“ erscheint und sperrt den gesamten Computer.

![Sperrbildschirm](docs/images/lock-screen.png)

- **Verlängern-Schaltflächen** (+15, +30, +60 Min) - Code eingeben, um mehr Zeit zu gewähren
- **Entsperren-Schaltfläche** - Code eingeben, um die Sperre vollständig aufzuheben
- **Herunterfahren-Schaltfläche** - Computer herunterfahren (mit Bestätigung)

---

## Die Pausenfunktion

Ihr Kind kann den Timer für Mahlzeiten, Hausaufgaben oder Pausen anhalten, ohne Ihren Code zu benötigen.

**Eingebaute Grenzen verhindern Missbrauch:**
- Insgesamt 45 Minuten Pausenzeit pro Tag
- Jede Pause wird nach 20 Minuten automatisch fortgesetzt
- Zwischen Pausen müssen 15 Minuten vergehen

Die Pausennutzung können Sie unter „Heutige Statistik...“ im Taskleisten-Menü sehen.

---

## Statistik ansehen

Rechtsklicken Sie auf das Taskleisten-Symbol und wählen Sie „Heutige Statistik...“, um zu sehen:
- Heute verbrauchte Zeit
- Verbleibende Zeit
- Pausennutzung
- Option zum Zurücksetzen des Timers

---

## Fernsteuerung über Telegram (optional)

Sie können die Bildschirmzeit per Telegram vom Handy aus überwachen und steuern. Das ist nützlich, wenn Sie nicht am Computer sind.

**Was Sie über Telegram tun können:**
- `/status` - Verbleibende Zeit und Pausenstatus prüfen
- `/time` - Schnelle Zeitabfrage
- `/extend 30` - Zusätzliche Zeit gewähren (z. B. 30 Minuten)
- `/pause` - Timer pausieren
- `/resume` - Timer fortsetzen
- `/history` - Heutige Pausenaktivität ansehen
- `/today` - Limit für heute, verbrauchte und verbleibende Zeit
- `/whitelist 90` - Unterrichtsmodus: Limit für 90 Minuten aufheben (max. 240), der Timer bleibt stehen. `/whitelist off` beendet ihn vorzeitig
- `/block` - Bildschirm sofort sperren (wie `/lock`)
- `/menu` - Schaltflächen für die häufigsten Aktionen anzeigen. Dieselben Schaltflächen erscheinen unter `/status`, `/time` und `/today`

**Einrichtung (einmalig):**

1. Telegram öffnen und nach **@BotFather** suchen
2. `/newbot` senden und den Anweisungen zum Erstellen eines Bots folgen
3. Das erhaltene **Bot-Token** kopieren
4. Einen Chat mit dem neuen Bot starten und `/start` senden
5. Ihre **Chat-ID** aus der Antwort notieren
6. In den Einstellungen von Screen Time Manager zum Abschnitt „Telegram Bot“ scrollen
7. Bot-Token und Chat-ID einfügen und den Bot aktivieren

Nach der Einrichtung können nur Sie den Bot steuern – Nachrichten von allen anderen werden ignoriert.

---

## Offline-Codes (kein Internet, kein Telegram)

Wenn der PC offline ist oder Telegram nicht erreichbar ist, können Sie trotzdem Zeit gewähren, ohne dem Kind den Code zu verraten:

1. **Einstellungen...** öffnen und neben dem Timeout für den Sperrbildschirm auf **Offline-Codes...** klicken. Ein geheimer Schlüssel wird angezeigt.
2. Den Schlüssel in eine Authenticator-App auf dem Handy (Google Authenticator, Aegis, 2FAS, ...) als **zeitbasierten Schlüssel** hinzufügen: 6 Ziffern, 30 Sekunden, SHA-1.
3. Wenn der PC gesperrt ist, den aktuellen 6-stelligen Code an das Kind weitergeben. Es gibt ihn statt des Codes in das Codefeld ein und drückt eine Verlängern-Schaltfläche.

Der Sperrbildschirm akzeptiert den aktuellen Code statt des Codes sowohl zum Verlängern der Zeit als auch zum Entsperren und funktioniert vollständig offline – weder Internet noch Telegram werden benötigt. Jeder Code gilt nur einmal. Achten Sie auf die korrekte Uhrzeit des Handys (automatische Zeit). **Erzeugen Sie einen neuen Schlüssel** im selben Dialog, wenn Sie vermuten, dass er bekannt geworden ist.

---

## Nur für das Windows-Konto des Kindes

Wenn der PC getrennte Konten für Sie und Ihr Kind hat, sollte die App nur im Konto des Kindes laufen. Teilen Sie mit, in welchem:

- **Mit dem Installer:** `install.ps1 -ChildUser kid` ausführen (oder den Namen eingeben, wenn danach gefragt wird). Die geplante Aufgabe wird dann nur für dieses Konto erstellt.
- **Manuell:** Den Kontonamen in `%ProgramData%\ScreenTimeManager\allowed_user.txt` eintragen oder die App mit `screen-time-manager.exe --user kid` starten.

In jedem anderen Konto beendet sich die App sofort und stillschweigend. Der Name ist der Windows-Benutzername (was `whoami` nach dem Backslash zeigt), nicht der Anzeigename oder die E-Mail. Ist nichts konfiguriert, verhält sich die App wie bisher und läuft für alle.

---

## Tipps

- **Standardcode ändern** - `0000` ist leicht zu erraten!
- **Vernünftige Limits setzen** - Zu strenge Limits frustrieren Kinder; zu lockere bringen ihnen keine Grenzen bei
- **Gelegentlich die Statistik prüfen** - um zu sehen, ob die Pausenfunktion angemessen genutzt wird
- **Der Timer übersteht Neustarts** - Ein Neustart des Computers setzt den Timer nicht zurück

---

## Windows-Installer (Inno Setup)

Für weniger technische Nutzer enthält das Release auch `ScreenTimeManager-Setup-<version>.exe`.

1. Den Installer **als Administrator** ausführen.
2. Auf der Kontoseite das **lokale Windows-Konto** des Kindes aus der Dropdown-Liste auswählen (Administrator, Guest, DefaultAccount und WDAGUtilityAccount sind ausgeschlossen).
3. Der Installer kopiert die App nach `C:\Program Files\ScreenTimeManager`, schreibt `%ProgramData%\ScreenTimeManager\allowed_user.txt` als UTF-8 ohne BOM und erstellt die geplante Aufgabe `ScreenTimeManager` für dieses Konto mit denselben Parametern wie `install.ps1`.
4. Die App wird während der Installation **nicht** gestartet. Melden Sie sich im ausgewählten Konto an; das Programm startet automatisch. Der Installer zeigt am Ende einen Hinweis mit dem gewählten Kontonamen.
5. Die App wird unter **Einstellungen → Apps → Installierte Apps** („Programme und Features“) registriert und kann dort entfernt werden. Der Deinstaller löscht die geplante Aufgabe, die Anwendungsdateien und `%ProgramData%\ScreenTimeManager` und fragt, ob auch Einstellungen und Verlauf für alle Benutzer entfernt werden sollen.

Der Installer ist auf Englisch, Deutsch und Russisch verfügbar. Er fragt **nicht** nach Codes, Bot-Tokens oder anderen sensiblen Informationen; konfigurieren Sie diese nach der Installation in der App.

> **Hinweis zu SmartScreen / Defender:** Installer und App sind nicht signiert, daher können Windows SmartScreen oder Ihr Virenschutz vor einem „unbekannten Herausgeber“ warnen. Das ist bei unsignierter Software erwartbar – siehe den Abschnitt weiter unten für Details und das eigene Bauen.

`install.ps1` / `uninstall.ps1` bleiben für manuelle Installation und Updates verfügbar.

---

## Automatischer Start

Damit Screen Time Manager beim Start von Windows automatisch läuft:

1. `Win + R` auf der Tastatur drücken
2. `shell:startup` eingeben und Enter drücken
3. Die Screen Time Manager App in diesen Ordner kopieren (oder eine Verknüpfung dazu erstellen)

Jetzt startet die App bei jedem Einschalten des Computers automatisch.

---

## Warnungen von Antivirus & Windows SmartScreen

Beim Herunterladen oder ersten Ausführen der App können Windows SmartScreen oder Ihr Virenschutz vor einem „unbekannten Herausgeber“ warnen oder sie als verdächtig markieren. **Das ist ein Fehlalarm.**

Der Grund: Die App verhält sich für einen Scanner, der nur auf *Verhalten* und nicht auf *Absicht* achtet, wie Malware. Sie sperrt den Bildschirm, blockiert Tastatur- und Mauseingaben, kann den Computer herunterfahren und nimmt Fernbefehle über Telegram an. Genau das muss eine Kindersicherungs-App tun – und genau darauf ist die generische „Das sieht aus wie ein Trojaner“-Heuristik von Scannern ausgelegt. Außerdem ist die App nicht signiert (ein Code-Signing-Zertifikat kostet Geld), wodurch das einzige Signal fehlt, das dem Scanner zeigen würde, wer sie gebaut hat.

Sie enthält keine Malware. Nichts ist versteckt, und nichts „funkt nach Hause“ außer dem Telegram-Bot, den *Sie* mit *Ihrem eigenen* Token konfiguriert haben.

**Wenn Sie das nicht einfach glauben möchten: Tun Sie es nicht. Bauen Sie die App selbst aus dem Quellcode – dann ist die EXE, die Sie ausführen, genau der Code, den Sie lesen können.**

### Selbst bauen

1. [Rust](https://rustup.rs/) installieren (der Installer fügt `cargo` zu Ihrem PATH hinzu).
2. Dieses Repository klonen oder herunterladen.
3. Im Projektordner ausführen:

   ```
   cargo build --release
   ```

4. Die kompilierte App liegt unter `target\release\screen-time-manager.exe`. Starten Sie sie direkt oder kopieren Sie sie neben die Installationsskripte.

Die Release-Binary auf GitHub wird genau so, aus genau diesem Quellcode, auf einem sauberen GitHub-Actions-Runner gebaut. Eine lokale Build ermöglicht es Ihnen lediglich, sich davon selbst zu überzeugen.

---

## Systemanforderungen

- Windows 10 oder Windows 11
- Das ist alles!
