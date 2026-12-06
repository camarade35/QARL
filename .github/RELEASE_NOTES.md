# English

## QARL {{VERSION}} — CSP driving modes and Traffic

This update brings installed Custom Shaders Patch driving modes into QARL and makes it easier to discover, configure and launch them. It also introduces tools for preparing and managing your Traffic Planner cars.

### Discover CSP modes

- Installed CSP modes appear alongside the usual session types. Depending on your installation, these can include:
  - **Drift Challenge**: drift zones and scoring, with a guide to the mode.
  - **Driver Interview**: the parking challenge, with links to compatible tracks and the recommended car.
  - **Frozen Drive**: the track becomes icy — expect a slippery ride!
  - **Overtake**: drive fast, pass traffic and avoid crashing.
    - Designed for a large track with opponents and the AI Flood of CSP's New Behaviour module.
    - Choose your opponents in Race & AI: QARL checks the layout's reported pit slots, keeps one for you and stops the launch if there are too many opponents. If the count is unknown or inaccurate, QARL warns you.
    - Traffic Planner works differently: its traffic is not necessarily counted by this mode.
    - On Free Roam tracks, some pit slots or AI routes may be missing or unsuitable: check the start and traffic in game.
    - A built-in guide summarizes all of this.
  - **Rally Stage**: a rally-style timed stage, works on every track (rally/hillclimb tracks recommended); accept the Rally Copilot install on first launch.
  - **Revenant**: drive with a ghost car, with a guide to recording and playback.
  - **Traffic**: dedicated help, installation and Traffic car management.
  - **Walking Out**: leave the car and walk around, with a guide to its use.
  - Other installed modes, such as **SFP Test**, can also appear.
- Available mode settings can be adjusted directly in QARL. The list depends on the modes installed with your CSP version; splitscreen is not included.
- Built-in help explains Drift Challenge, Overtake, Revenant, Driver Interview, Traffic and Walking Out, including their requirements and useful links where applicable.
- QARL checks certain requirements before launch: compatible tracks for Driver Interview, pit-slot limits for Overtake and Revenant, and the number of Revenant opponents. If a track's pit-slot count is unknown, QARL warns rather than guessing.

### Traffic Planner made easier

- Traffic help checks the tool and offers to install the CSP Traffic Tool together with its base cars, preserving existing files. When appropriate, QARL can copy the tool from CSP's `disabled` folder without replacing an existing installation.
- QARL checks whether the selected track layout contains `traffic.json` and warns if it is missing. This check does not guarantee that the track or traffic will work.
- Manage Traffic cars from the session: search the list, open the data folder, select a car to add independently of your own session car, or remove its Traffic files after confirmation. The original car is not modified.

### Important information

- Added cars are copies of the original models; their KN5 files are not automatically adapted for Traffic. Lights, animations, ride height and performance may vary: **test each car in game**.
- Original skins are not imported. CSP Traffic Tool assigns a random body color to compatible materials.
- QARL warns when it finds a known CSP protection marker in a model. It does not decrypt protected models; you can choose whether to continue, but the result may look severely distorted. Other protection methods may not be detected.
- Some modes require specific cars, tracks or CSP tools. Availability and compatibility depend on your installation and CSP version.

### Other improvements

- Improved reading of track metadata encoded in UTF-8, UTF-16 with BOM or Windows-1252. The old track cache is rebuilt on the first launch after updating.
- The new help and interface texts are available in English, French, German, Spanish and Italian.

### Screenshots

![CSP modes in the session type list](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/01-modes.png)

![Drift Challenge help](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/02-drift.png)

![Driver Interview help](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/03-driver.png)

![Frozen Drive](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/04-frozen.jpg)

![Overtake help](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/05-overtake.png)

![Revenant help](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/06-revenant.png)

![Rally Stage help](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/07-rally.png)

![Rally Copilot installation prompt in game](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/08-rally-copilot.png)

![Walking Out help](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/09-walking.png)

![Traffic help and installation](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/10-traffic-install.png)

![Manage Traffic cars (collapsed)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/11-traffic-manage-closed.png)

![Manage Traffic cars (expanded)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/12-traffic-manage-open.png)

![Add a car to Traffic](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/13-traffic-add.png)

![Protected model warning](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/14-traffic-protected.png)

![Traffic in game](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/15-traffic-ingame.jpg)

# Français

## QARL {{VERSION}} — Modes de conduite CSP et Traffic

Cette mise à jour intègre les modes de conduite Custom Shaders Patch installés dans QARL pour les découvrir, les régler et les lancer plus facilement. Elle apporte aussi des outils pour préparer et gérer vos voitures Traffic Planner.

### Découvrez les modes CSP

- Les modes CSP installés apparaissent à côté des types de session habituels. Selon votre installation, vous pourrez retrouver :
  - **Drift Challenge** : zones de drift et score, avec une aide pour comprendre le mode.
  - **Driver Interview** : le défi du parking, avec les liens vers les circuits compatibles et la voiture recommandée.
  - **Frozen Drive** : le circuit se transforme en patinoire, attention ça glisse !
  - **Overtake** : roulez vite, dépassez le trafic et évitez l'accident.
    - Pensé pour un grand circuit avec des adversaires et l'AI Flood du module New Behaviour de CSP.
    - Choisissez vos adversaires dans Course & IA : QARL vérifie les emplacements de stands annoncés par la configuration, en garde un pour vous et bloque le lancement s'il y a trop d'adversaires. Si le nombre est inconnu ou inexact, QARL vous prévient.
    - Traffic Planner fonctionne différemment : son trafic n'est pas forcément compté par ce mode.
    - Sur les pistes Free Roam, certains emplacements de stands ou parcours IA peuvent manquer ou ne pas convenir : vérifiez le départ et le trafic en jeu.
    - Une aide intégrée résume tout cela.
  - **Rally Stage** : une spéciale chronométrée, utilisable sur tous les circuits (pistes rallye/course de côte conseillées) ; accepte l'installation de Rally Copilot au premier lancement.
  - **Revenant** : roulez avec une voiture fantôme, avec une aide à l'enregistrement et à la lecture.
  - **Traffic** : aide dédiée, installation et gestion des voitures du trafic.
  - **Walking Out** : sortez de la voiture et déplacez-vous à pied, avec une aide pour l'utiliser.
  - D'autres modes installés, comme **SFP Test**, peuvent également apparaître.
- Leurs réglages disponibles sont accessibles directement dans QARL. La liste dépend des modes installés avec votre version de CSP ; le mode écran partagé n'est pas proposé.
- Des aides intégrées présentent Drift Challenge, Overtake, Revenant, Driver Interview, Traffic et Walking Out, avec leurs prérequis et des liens utiles lorsque nécessaire.
- Avant le lancement, QARL vérifie certains prérequis : circuits compatibles pour Driver Interview, limites des places aux stands pour Overtake et Revenant, et nombre d'adversaires Revenant. Si le nombre de places est inconnu, QARL avertit sans le deviner.

### Traffic Planner plus simple

- L'aide Traffic vérifie l'outil et propose d'installer CSP Traffic Tool avec ses voitures de base, en conservant les fichiers existants. Si nécessaire, QARL peut copier l'outil depuis le dossier `disabled` de CSP sans remplacer une installation existante.
- QARL vérifie la présence de `traffic.json` pour le tracé sélectionné et avertit s'il manque. Ce contrôle ne garantit pas le fonctionnement du circuit ou du trafic.
- Gérez les voitures Traffic depuis la session : recherchez dans la liste, ouvrez le dossier data, choisissez une voiture à ajouter indépendamment de votre voiture de session, ou supprimez ses fichiers Traffic après confirmation. La voiture d'origine reste intacte.

### À savoir avant de prendre la route

- Les voitures ajoutées sont des copies des modèles d'origine ; leurs fichiers KN5 ne sont pas automatiquement adaptés à Traffic. Les feux, les animations, la hauteur et les performances peuvent varier : **testez chaque voiture en jeu**.
- Les skins d'origine ne sont pas importées. CSP Traffic Tool choisit une couleur de carrosserie aléatoire pour les matériaux compatibles.
- QARL avertit lorsqu'il détecte un marqueur connu de protection CSP dans un modèle. Il ne déchiffre pas les modèles protégés ; vous pouvez choisir de continuer, mais le rendu peut être très dégradé. D'autres protections peuvent ne pas être détectées.
- Certains modes nécessitent des voitures, des circuits ou des outils CSP spécifiques. Leur disponibilité et leur compatibilité dépendent de votre installation et de votre version de CSP.

### Autres améliorations

- Amélioration de la lecture des métadonnées de circuits encodées en UTF-8, UTF-16 avec BOM ou Windows-1252. L'ancien cache des circuits est reconstruit au premier lancement après la mise à jour.
- Les nouveaux textes et aides sont disponibles en français, anglais, allemand, espagnol et italien.

### Captures d'écran

![Modes CSP dans la liste des types de session](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/01-modes.png)

![Aide Drift Challenge](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/02-drift.png)

![Aide Driver Interview](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/03-driver.png)

![Frozen Drive](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/04-frozen.jpg)

![Aide Overtake](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/05-overtake.png)

![Aide Revenant](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/06-revenant.png)

![Aide Rally Stage](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/07-rally.png)

![Demande d'installation de Rally Copilot en jeu](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/08-rally-copilot.png)

![Aide Walking Out](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/09-walking.png)

![Aide et installation de Traffic](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/10-traffic-install.png)

![Gérer les voitures du trafic (replié)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/11-traffic-manage-closed.png)

![Gérer les voitures du trafic (déplié)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/12-traffic-manage-open.png)

![Ajouter une voiture au trafic](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/13-traffic-add.png)

![Avertissement sur un modèle protégé](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/14-traffic-protected.png)

![Trafic en jeu](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/15-traffic-ingame.jpg)

# Deutsch

## QARL {{VERSION}} — CSP-Fahrmodi und Traffic

Dieses Update integriert installierte Fahrmodi des Custom Shaders Patch in QARL, damit ihr sie einfacher entdecken, konfigurieren und starten könnt. Außerdem gibt es neue Werkzeuge zum Vorbereiten und Verwalten eurer Traffic-Planner-Fahrzeuge.

### CSP-Modi entdecken

- Installierte CSP-Modi erscheinen neben den üblichen Sessiontypen. Je nach Installation können dazu gehören:
  - **Drift Challenge**: Driftzonen und Punktewertung mit einer Anleitung zum Modus.
  - **Driver Interview**: die Parkplatz-Challenge mit Links zu kompatiblen Strecken und dem empfohlenen Fahrzeug.
  - **Frozen Drive**: Die Strecke wird zur Eisbahn — Vorsicht, es wird rutschig!
  - **Overtake**: schnell fahren, Verkehr überholen und Unfälle vermeiden.
    - Gedacht für eine große Strecke mit Gegnern und dem AI Flood des New-Behaviour-Moduls von CSP.
    - Wähle deine Gegner unter Rennen & KI: QARL prüft die gemeldeten Boxenplätze des Layouts, reserviert einen für dich und stoppt den Start, wenn es zu viele Gegner gibt. Ist die Anzahl unbekannt oder ungenau, warnt QARL dich.
    - Traffic Planner funktioniert anders: Dessen Verkehr wird von diesem Modus nicht unbedingt mitgezählt.
    - Auf Free-Roam-Strecken können Boxenplätze oder KI-Routen fehlen oder ungeeignet sein: Prüfe Start und Verkehr im Spiel.
    - Eine integrierte Anleitung fasst all das zusammen.
  - **Rally Stage**: eine Rallye-Zeitprüfung für alle Strecken (Rallye-/Bergrennstrecken empfohlen); beim ersten Start die Installation von Rally Copilot bestätigen.
  - **Revenant**: mit einem Geisterfahrzeug fahren, mit Hilfe zu Aufnahme und Wiedergabe.
  - **Traffic**: eigene Hilfe, Installation und Verwaltung der Verkehrsfahrzeuge.
  - **Walking Out**: aussteigen und zu Fuß unterwegs sein, mit einer Anleitung zur Nutzung.
  - Weitere installierte Modi wie **SFP Test** können ebenfalls erscheinen.
- Verfügbare Einstellungen lassen sich direkt in QARL ändern. Die Liste hängt von den installierten Modi und der CSP-Version ab; ein Splitscreen-Modus wird nicht angeboten.
- Integrierte Hilfen erklären Drift Challenge, Overtake, Revenant, Driver Interview, Traffic und Walking Out mit Voraussetzungen und gegebenenfalls hilfreichen Links.
- Vor dem Start prüft QARL bestimmte Voraussetzungen: kompatible Strecken für Driver Interview, Boxenplatzgrenzen für Overtake und Revenant sowie die Anzahl der Revenant-Gegner. Ist die Anzahl der Boxenplätze unbekannt, warnt QARL, statt sie zu erraten.

### Traffic Planner einfacher nutzen

- Die Traffic-Hilfe prüft das Werkzeug und bietet an, das CSP Traffic Tool samt Basisfahrzeugen zu installieren, wobei vorhandene Dateien erhalten bleiben. Bei Bedarf kann QARL das Werkzeug aus dem CSP-Ordner `disabled` kopieren, ohne eine bestehende Installation zu ersetzen.
- QARL prüft, ob das gewählte Streckenlayout `traffic.json` enthält, und warnt bei fehlender Datei. Diese Prüfung garantiert nicht, dass Strecke oder Verkehr funktionieren.
- Verwaltet Traffic-Fahrzeuge direkt in der Session: Liste durchsuchen, data-Ordner öffnen, unabhängig vom eigenen Sessionfahrzeug ein Modell hinzufügen oder dessen Traffic-Dateien nach Bestätigung löschen. Das Originalfahrzeug bleibt unverändert.

### Wichtig vor der Fahrt

- Hinzugefügte Fahrzeuge sind Kopien der Originalmodelle; ihre KN5-Dateien werden nicht automatisch für Traffic angepasst. Beleuchtung, Animationen, Fahrzeughöhe und Leistung können abweichen: **Testet jedes Fahrzeug im Spiel**.
- Original-Skins werden nicht importiert. Das CSP Traffic Tool wählt für kompatible Materialien eine zufällige Karosseriefarbe.
- QARL warnt, wenn es einen bekannten CSP-Schutzmarker in einem Modell erkennt. Geschützte Modelle werden nicht entschlüsselt; ihr könnt trotzdem fortfahren, das Ergebnis kann aber stark verzerrt aussehen. Andere Schutzarten werden möglicherweise nicht erkannt.
- Manche Modi benötigen bestimmte Fahrzeuge, Strecken oder CSP-Werkzeuge. Verfügbarkeit und Kompatibilität hängen von eurer Installation und CSP-Version ab.

### Weitere Verbesserungen

- Verbesserte Verarbeitung von Streckenmetadaten in UTF-8, UTF-16 mit BOM oder Windows-1252. Der alte Streckencache wird beim ersten Start nach dem Update neu aufgebaut.
- Die neuen Hilfen und Oberflächentexte sind auf Deutsch, Englisch, Französisch, Spanisch und Italienisch verfügbar.

### Screenshots

![CSP-Modi in der Sitzungstyp-Liste](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/01-modes.png)

![Hilfe zu Drift Challenge](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/02-drift.png)

![Hilfe zu Driver Interview](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/03-driver.png)

![Frozen Drive](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/04-frozen.jpg)

![Hilfe zu Overtake](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/05-overtake.png)

![Hilfe zu Revenant](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/06-revenant.png)

![Hilfe zu Rally Stage](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/07-rally.png)

![Installationsabfrage für Rally Copilot im Spiel](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/08-rally-copilot.png)

![Hilfe zu Walking Out](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/09-walking.png)

![Traffic-Hilfe und Installation](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/10-traffic-install.png)

![Traffic-Fahrzeuge verwalten (eingeklappt)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/11-traffic-manage-closed.png)

![Traffic-Fahrzeuge verwalten (ausgeklappt)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/12-traffic-manage-open.png)

![Fahrzeug zum Traffic hinzufügen](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/13-traffic-add.png)

![Warnung bei geschütztem Modell](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/14-traffic-protected.png)

![Traffic im Spiel](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/15-traffic-ingame.jpg)

# Español

## QARL {{VERSION}} — Modos de conducción CSP y Traffic

Esta actualización integra en QARL los modos de conducción instalados de Custom Shaders Patch para descubrirlos, configurarlos e iniciarlos más fácilmente. También incorpora herramientas para preparar y gestionar tus coches de Traffic Planner.

### Descubre los modos CSP

- Los modos CSP instalados aparecen junto a los tipos de sesión habituales. Según tu instalación, pueden incluir:
  - **Drift Challenge**: zonas de derrape y puntuación, con una guía del modo.
  - **Driver Interview**: el desafío del aparcamiento, con enlaces a los circuitos compatibles y al coche recomendado.
  - **Frozen Drive**: el circuito se convierte en una pista de hielo; ¡cuidado, resbala!
  - **Overtake**: conduce rápido, adelanta al tráfico y evita los choques.
    - Pensado para un circuito grande con rivales y el AI Flood del módulo New Behaviour de CSP.
    - Elige tus rivales en Carrera e IA: QARL comprueba los puestos de boxes que indica el trazado, reserva uno para ti y bloquea el lanzamiento si hay demasiados rivales. Si la cifra es desconocida o inexacta, QARL te avisa.
    - Traffic Planner funciona de otra forma: su tráfico no se cuenta necesariamente en este modo.
    - En pistas Free Roam pueden faltar puestos de boxes o rutas de IA, o no ser adecuados: revisa la salida y el tráfico en el juego.
    - Una guía integrada lo resume todo.
  - **Rally Stage**: un tramo cronometrado para todos los circuitos (se recomiendan pistas de rally/subida); acepta la instalación de Rally Copilot en el primer lanzamiento.
  - **Revenant**: conduce con un coche fantasma, con ayuda para grabar y reproducir.
  - **Traffic**: ayuda específica, instalación y gestión de los coches de tráfico.
  - **Walking Out**: sal del coche y camina, con una guía de uso.
  - También pueden aparecer otros modos instalados, como **SFP Test**.
- Los ajustes disponibles se pueden modificar directamente en QARL. La lista depende de los modos instalados con tu versión de CSP; la pantalla dividida no está incluida.
- Las ayudas integradas explican Drift Challenge, Overtake, Revenant, Driver Interview, Traffic y Walking Out, con sus requisitos y enlaces útiles cuando corresponda.
- Antes de iniciar, QARL comprueba algunos requisitos: circuitos compatibles para Driver Interview, límites de plazas de boxes para Overtake y Revenant, y número de rivales en Revenant. Si se desconoce el número de plazas, QARL avisa sin adivinarlo.

### Traffic Planner más sencillo

- La ayuda de Traffic comprueba la herramienta y ofrece instalar CSP Traffic Tool junto con sus coches básicos, conservando los archivos existentes. Cuando sea necesario, QARL puede copiar la herramienta desde la carpeta `disabled` de CSP sin reemplazar una instalación existente.
- QARL comprueba si el trazado seleccionado contiene `traffic.json` y avisa si falta. Esta comprobación no garantiza el funcionamiento del circuito ni del tráfico.
- Gestiona los coches Traffic desde la sesión: busca en la lista, abre la carpeta data, elige un coche para añadir independientemente del tuyo o elimina sus archivos Traffic tras confirmarlo. El coche original no se modifica.

### Antes de salir a pista

- Los coches añadidos son copias de los modelos originales; sus archivos KN5 no se adaptan automáticamente a Traffic. Las luces, animaciones, altura y rendimiento pueden variar: **prueba cada coche en el juego**.
- Las skins originales no se importan. CSP Traffic Tool elige un color de carrocería aleatorio para los materiales compatibles.
- QARL avisa cuando detecta un marcador conocido de protección CSP en un modelo. No descifra modelos protegidos; puedes continuar, pero el resultado puede verse muy deformado. Es posible que no se detecten otras protecciones.
- Algunos modos requieren coches, circuitos o herramientas CSP específicos. La disponibilidad y compatibilidad dependen de tu instalación y versión de CSP.

### Otras mejoras

- Mejor lectura de metadatos de circuitos en UTF-8, UTF-16 con BOM o Windows-1252. La caché anterior de circuitos se reconstruye en el primer inicio tras la actualización.
- Los nuevos textos y ayudas están disponibles en español, inglés, francés, alemán e italiano.

### Capturas de pantalla

![Modos CSP en la lista de tipos de sesión](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/01-modes.png)

![Ayuda de Drift Challenge](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/02-drift.png)

![Ayuda de Driver Interview](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/03-driver.png)

![Frozen Drive](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/04-frozen.jpg)

![Ayuda de Overtake](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/05-overtake.png)

![Ayuda de Revenant](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/06-revenant.png)

![Ayuda de Rally Stage](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/07-rally.png)

![Solicitud de instalación de Rally Copilot en el juego](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/08-rally-copilot.png)

![Ayuda de Walking Out](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/09-walking.png)

![Ayuda e instalación de Traffic](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/10-traffic-install.png)

![Gestionar coches de tráfico (plegado)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/11-traffic-manage-closed.png)

![Gestionar coches de tráfico (desplegado)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/12-traffic-manage-open.png)

![Añadir un coche al tráfico](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/13-traffic-add.png)

![Aviso de modelo protegido](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/14-traffic-protected.png)

![Tráfico en el juego](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/15-traffic-ingame.jpg)

# Italiano

## QARL {{VERSION}} — Modalità di guida CSP e Traffic

Questo aggiornamento integra in QARL le modalità di guida installate di Custom Shaders Patch, rendendo più semplice scoprirle, configurarle e avviarle. Introduce anche strumenti per preparare e gestire le auto di Traffic Planner.

### Scopri le modalità CSP

- Le modalità CSP installate compaiono accanto ai normali tipi di sessione. A seconda dell'installazione, possono includere:
  - **Drift Challenge**: zone di drift e punteggio, con una guida alla modalità.
  - **Driver Interview**: la sfida del parcheggio, con i link ai circuiti compatibili e all'auto consigliata.
  - **Frozen Drive**: il circuito diventa una pista di ghiaccio, attenzione si scivola!
  - **Overtake**: guida veloce, supera il traffico ed evita gli incidenti.
    - Pensata per un circuito grande con avversari e l'AI Flood del modulo New Behaviour di CSP.
    - Scegli gli avversari in Gara e IA: QARL controlla i posti ai box indicati dal tracciato, ne riserva uno per te e blocca l'avvio se gli avversari sono troppi. Se il numero è sconosciuto o impreciso, QARL ti avvisa.
    - Traffic Planner funziona in modo diverso: il suo traffico non è necessariamente conteggiato da questa modalità.
    - Sulle piste Free Roam potrebbero mancare posti ai box o percorsi IA, oppure non essere adatti: controlla partenza e traffico in gioco.
    - Una guida integrata riassume tutto questo.
  - **Rally Stage**: una prova speciale a tempo per tutti i circuiti (consigliate piste rally/hillclimb); accetta l'installazione di Rally Copilot al primo avvio.
  - **Revenant**: guida con un'auto fantasma, con una guida alla registrazione e alla riproduzione.
  - **Traffic**: guida dedicata, installazione e gestione delle auto del traffico.
  - **Walking Out**: esci dall'auto e cammina, con una guida all'uso.
  - Possono comparire anche altre modalità installate, come **SFP Test**.
- Le impostazioni disponibili si possono modificare direttamente in QARL. L'elenco dipende dalle modalità installate con la propria versione di CSP; lo schermo condiviso non è incluso.
- Le guide integrate spiegano Drift Challenge, Overtake, Revenant, Driver Interview, Traffic e Walking Out, con requisiti e link utili dove necessario.
- Prima dell'avvio, QARL verifica alcuni requisiti: circuiti compatibili per Driver Interview, limiti dei posti ai box per Overtake e Revenant e numero di avversari in Revenant. Se il numero di posti è sconosciuto, QARL avvisa senza indovinarlo.

### Traffic Planner più semplice

- La guida Traffic controlla lo strumento e propone di installare CSP Traffic Tool insieme alle auto di base, conservando i file esistenti. Quando necessario, QARL può copiare lo strumento dalla cartella CSP `disabled` senza sostituire un'installazione esistente.
- QARL verifica la presenza di `traffic.json` per il tracciato selezionato e avvisa se manca. Questo controllo non garantisce il funzionamento del circuito o del traffico.
- Gestisci le auto Traffic dalla sessione: cerca nell'elenco, apri la cartella data, scegli un'auto da aggiungere indipendentemente da quella della sessione o elimina i relativi file Traffic dopo conferma. L'auto originale non viene modificata.

### Da sapere prima di partire

- Le auto aggiunte sono copie dei modelli originali; i file KN5 non vengono adattati automaticamente a Traffic. Luci, animazioni, altezza e prestazioni possono variare: **prova ogni auto nel gioco**.
- Le skin originali non vengono importate. CSP Traffic Tool sceglie un colore casuale della carrozzeria per i materiali compatibili.
- QARL avvisa quando rileva un indicatore noto di protezione CSP in un modello. Non decifra i modelli protetti; puoi continuare, ma il risultato potrebbe apparire molto deformato. Altre protezioni potrebbero non essere rilevate.
- Alcune modalità richiedono auto, circuiti o strumenti CSP specifici. Disponibilità e compatibilità dipendono dall'installazione e dalla versione di CSP.

### Altri miglioramenti

- Migliorata la lettura dei metadati dei circuiti in UTF-8, UTF-16 con BOM o Windows-1252. La vecchia cache dei circuiti viene ricostruita al primo avvio dopo l'aggiornamento.
- I nuovi testi e le guide sono disponibili in italiano, inglese, francese, tedesco e spagnolo.

### Schermate

![Modalità CSP nell'elenco dei tipi di sessione](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/01-modes.png)

![Aiuto Drift Challenge](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/02-drift.png)

![Aiuto Driver Interview](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/03-driver.png)

![Frozen Drive](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/04-frozen.jpg)

![Aiuto Overtake](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/05-overtake.png)

![Aiuto Revenant](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/06-revenant.png)

![Aiuto Rally Stage](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/07-rally.png)

![Richiesta di installazione di Rally Copilot nel gioco](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/08-rally-copilot.png)

![Aiuto Walking Out](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/09-walking.png)

![Aiuto e installazione di Traffic](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/10-traffic-install.png)

![Gestire le auto del traffico (chiuso)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/11-traffic-manage-closed.png)

![Gestire le auto del traffico (aperto)](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/12-traffic-manage-open.png)

![Aggiungere un'auto al traffico](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/13-traffic-add.png)

![Avviso modello protetto](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/14-traffic-protected.png)

![Traffico nel gioco](https://raw.githubusercontent.com/camarade35/QARL/v{{VERSION}}/.github/release-assets/15-traffic-ingame.jpg)
