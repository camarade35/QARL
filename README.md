<div align="center">
  <img src="docs/screenshots/logo.png" alt="QARL Logo" width="200" />
  <h1>QARL - Quick Assetto Race Launcher</h1>
  <p><i>Un launcher moderne, rapide et simple. Fait par passion, pour la communauté.</i></p>

  [![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
  [![Release](https://img.shields.io/github/v/release/camarade35/QARL)](https://github.com/camarade35/QARL/releases)
</div>

---

## 🇫🇷 L'histoire derrière QARL

Comme beaucoup d'entre vous, j'ai passé des milliers d'heures sur Assetto Corsa. J'ai vu ce jeu grandir grâce à des gens formidables. **Sans Content Manager, QARL n'existerait pas.** C'est la base de tout. Je voulais juste rendre hommage à ce travail et proposer quelque chose de nouveau, quelque chose de moderne.

Je ne suis pas là pour réinventer la roue. J'ai fait QARL pour me faciliter la vie, et j'espère qu'il facilitera la vôtre. 

**Pourquoi QARL ?**
Parce que je voulais une interface qui ressemble à ce qu'on fait aujourd'hui, ultra rapide grâce à Rust, et qui ne me demande pas de configurer 15 choses avant de pouvoir rouler. 

Le point de départ, c'est **l'Assistant de premier démarrage**. Il détecte votre jeu, vérifie vos périphériques, votre Steam ID, et vous permet d'installer **CSP, Sol ou Pure directement depuis l'application**. Pas de prérequis complexes, on vous guide pas à pas.

C'est un outil pour la communauté, pour qu'on puisse tous continuer à profiter de ce jeu incroyable.

### Ce qu'il contient
*   **Un assistant de configuration** pour tout installer en 2 minutes (CSP/Pure inclus).
    Pour les archives `.7z`, un espace temporaire suffisant pour les fichiers décompressés est nécessaire.
*   **Un cache Rust** pour un chargement instantané.
*   **Un gestionnaire de mods** simple (glisser-déposer).
*   **Un catalogue d'applications Assetto Corsa** pour découvrir CrashFX, CMRT et Map Display.
*   **Une interface traduite en 5 langues**, claire et moderne.
*   **Un navigateur de serveurs** utilisant le lobby Kunos : l'ouverture de l'onglet envoie le Steam ID configuré au lobby en HTTPS.
    À l'ouverture d'un serveur, les places inoccupées et le total sont vérifiés par voiture, sans transmettre le Steam ID au serveur pour cette vérification. Certaines places inoccupées peuvent être réservées ; si la vérification échoue, leur nombre reste inconnu.
    La liste Kunos est récupérée en une fois, puis affichée progressivement au défilement ; les filtres portent sur tous les serveurs reçus.

---

### 📸 Aperçu de QARL

| **L'interface principale** | **Le guide visuel intégré** |
| :---: | :---: |
| <img src="docs/screenshots/interface.png" width="400" alt="Interface" /> | <img src="static/assets/help/settings/settings_8_help.png" width="400" alt="Onglet Aide" /> |
| *Sélectionnez vos voitures et circuits en un éclair.* | *Un onglet Aide complet pour tout comprendre.* |

| **Gestion des Mods (Drag & Drop)** | **Météo Dynamique (Pure/Sol)** |
| :---: | :---: |
| <img src="docs/screenshots/mods.png" width="400" alt="Mods" /> | <img src="docs/screenshots/weather.png" width="400" alt="Météo" /> |
| *Glissez, déposez, QARL s'occupe du reste.* | *Créez des plans météo complexes en quelques clics.* |

<br>

<div align="center">
  <img src="static/assets/help/setup/setup.png" width="600" alt="Assistant de configuration" />
  <p><i>L'Assistant de premier démarrage : la clé de voûte de QARL.</i></p>
</div>

---

### 🚀 Installation
1. Téléchargez la dernière version sur la page **[Releases](https://github.com/camarade35/QARL/releases)**.
2. Lancez QARL.
3. Suivez l'assistant pour configurer votre jeu et installer vos modules (CSP/Pure).
4. C'est prêt. Bonne course.

**Remerciements :**
Un immense merci à la communauté dans son ensemble. Merci à **[Kunos Simulazioni](http://www.kunos-simulazioni.com/)** pour Assetto Corsa, à **[Ilja Jusupov (x4fab)](https://github.com/gro-ove)** pour Content Manager et **[CSP](https://www.patreon.com/x4fab)**, à **[Peter Boese](https://www.patreon.com/peterboese)** pour Pure, et à toute l'équipe derrière **Sol**. Et une pensée spéciale à la communauté d'**[Overtake.gg](https://www.overtake.gg/)** sans qui rien de tout cela ne serait possible.

*Licence : GPLv3*

---

<details>
<summary>🇬🇧 <b>Click here for the English version</b></summary>
<br>

## 🇬🇧 The story behind QARL

Like many of you, I've spent thousands of hours in Assetto Corsa. I've seen this game grow thanks to amazing people. **Without Content Manager, QARL wouldn't exist.** It is the foundation. I just wanted to pay tribute to that work and offer something new, something modern.

I'm not trying to reinvent the wheel. I built QARL to make my life easier, and I hope it makes yours easier too.

**Why QARL?**
Because I wanted an interface that looks like what we make today, blazing fast thanks to Rust, and one that doesn't ask me to configure 15 things before I can drive.

The starting point is the **First-Start Wizard**. It detects your game, checks your controllers, your Steam ID, and allows you to install **CSP, Sol, or Pure directly from the app**. No complex prerequisites, just step-by-step guidance.

It's a tool for the community, so we can all keep enjoying this incredible game.

### What's inside
*   **A setup wizard** to install everything in 2 minutes (CSP/Pure included).
    For `.7z` archives, enough temporary disk space is required for the extracted files.
*   **A Rust cache** for instant loading.
*   **A simple mod manager** (drag & drop).
*   **An Assetto Corsa app catalog** featuring CrashFX, CMRT, and Map Display.
*   **An interface translated into 5 languages**, clean and modern.
*   **A server browser** using the Kunos lobby: opening the tab sends the configured Steam ID to the lobby over HTTPS.
    Opening a server checks unoccupied and total slots per car without sending the Steam ID to that server for this check. Some unoccupied slots may be reserved; counts remain unknown if the check fails.
    The Kunos list is fetched in one request, then displayed progressively while scrolling; filters apply to all received servers.
    The three featured servers show the fastest stored lap of disconnected drivers in the current Emperor Server event and link to their live timing pages. QARL requests their public live timing data when the online tab is open and refreshes it every 90 seconds; these are not permanent historical records.

### 📸 Screenshots
| **Main Interface** | **Built-in Visual Guide** |
| :---: | :---: |
| <img src="docs/screenshots/interface.png" width="400" /> | <img src="static/assets/help/settings/settings_8_help.png" width="400" /> |

| **Mod Manager (Drag & Drop)** | **Dynamic Weather (Pure/Sol)** |
| :---: | :---: |
| <img src="docs/screenshots/mods.png" width="400" /> | <img src="docs/screenshots/weather.png" width="400" /> |

<br>
<div align="center">
  <img src="static/assets/help/setup/setup.png" width="600" alt="Setup Wizard" />
</div>

**Credits & Thanks:**
A huge thank you to the entire community. Thanks to **[Kunos Simulazioni](http://www.kunos-simulazioni.com/)** for Assetto Corsa, to **[Ilja Jusupov (x4fab)](https://github.com/gro-ove)** for Content Manager and **[CSP](https://www.patreon.com/x4fab)**, to **[Peter Boese](https://www.patreon.com/peterboese)** for Pure, and the entire team behind **Sol**. And a special thought to the **[Overtake.gg](https://www.overtake.gg/)** community, without whom none of this would be possible.

*License: GPLv3*
</details>

<details>
<summary>🇪🇸 <b>Haz clic aquí para la versión en Español</b></summary>
<br>

## 🇪🇸 La historia detrás de QARL

Como muchos de ustedes, he pasado miles de horas en Assetto Corsa. He visto crecer este juego gracias a personas increíbles. **Sin Content Manager, QARL no existiría.** Es la base de todo. Solo quería rendir homenaje a ese trabajo y ofrecer algo nuevo, algo moderno.

No estoy tratando de reinventar la rueda. Hice QARL para facilitarme la vida, y espero que también te la facilite a ti.

**¿Por qué QARL?**
Porque quería una interfaz que se viera como lo que hacemos hoy, rapidísima gracias a Rust, y que no me pidiera configurar 15 cosas antes de poder conducir.

El punto de partida es el **Asistente de Primer Inicio**. Detecta tu juego, verifica tus periféricos, tu Steam ID, y te permite instalar **CSP, Sol o Pure directamente desde la aplicación**. Sin requisitos previos complejos, solo una guía paso a paso.

Es una herramienta para la comunidad, para que todos podamos seguir disfrutando de este juego increíble.

### 📸 Capturas de pantalla
| **Interfaz principal** | **Guía visual integrada** |
| :---: | :---: |
| <img src="docs/screenshots/interface.png" width="400" /> | <img src="static/assets/help/settings/settings_8_help.png" width="400" /> |

| **Gestor de Mods** | **Clima Dinámico** |
| :---: | :---: |
| <img src="docs/screenshots/mods.png" width="400" /> | <img src="docs/screenshots/weather.png" width="400" /> |

**Créditos y Agradecimientos:**
Un enorme agradecimiento a toda la comunidad. Gracias a **[Kunos Simulazioni](http://www.kunos-simulazioni.com/)** por Assetto Corsa, a **[Ilja Jusupov (x4fab)](https://github.com/gro-ove)** por Content Manager y **[CSP](https://www.patreon.com/x4fab)**, a **[Peter Boese](https://www.patreon.com/peterboese)** por Pure y a todo el equipo detrás de **Sol**. Y un pensamiento especial a la comunidad de **[Overtake.gg](https://www.overtake.gg/)**, sin quienes nada de esto sería posible.

*Licencia: GPLv3*
</details>

<details>
<summary>🇩🇪 <b>Klicke hier für die deutsche Version</b></summary>
<br>

## 🇩🇪 Die Geschichte hinter QARL

Wie viele von euch habe ich Tausende von Stunden in Assetto Corsa verbracht. Ich habe gesehen, wie dieses Spiel dank großartiger Menschen gewachsen ist. **Ohne Content Manager würde QARL nicht existieren.** Es ist die Grundlage für alles. Ich wollte diese Arbeit nur würdigen und etwas Neues, etwas Modernes anbieten.

Ich versuche nicht, das Rad neu zu erfinden. Ich habe QARL gebaut, um mir das Leben einfacher zu machen, und ich hoffe, dass es auch deins einfacher macht.

**Warum QARL?**
Weil ich eine Benutzeroberfläche wollte, die so aussieht wie das, was wir heute machen, blitzschnell dank Rust, und die mich nicht auffordert, 15 Dinge zu konfigurieren, bevor ich fahren kann.

Der Ausgangspunkt ist der **Erste-Schritte-Assistent**. Er erkennt dein Spiel, prüft deine Controller, deine Steam-ID und ermöglicht es dir, **CSP, Sol oder Pure direkt aus der App zu installieren**. Keine komplexen Voraussetzungen, nur eine Schritt-für-Schritt-Anleitung.

Es ist ein Werkzeug für die Community, damit wir alle weiterhin dieses unglaubliche Spiel genießen können.

### 📸 Screenshots
| **Hauptoberfläche** | **Integrierter visueller Leitfaden** |
| :---: | :---: |
| <img src="docs/screenshots/interface.png" width="400" /> | <img src="static/assets/help/settings/settings_8_help.png" width="400" /> |

| **Mod-Manager** | **Dynamisches Wetter** |
| :---: | :---: |
| <img src="docs/screenshots/mods.png" width="400" /> | <img src="docs/screenshots/weather.png" width="400" /> |

**Credits & Dank:**
Ein riesiges Dankeschön an die gesamte Community. Danke an **[Kunos Simulazioni](http://www.kunos-simulazioni.com/)** für Assetto Corsa, an **[Ilja Jusupov (x4fab)](https://github.com/gro-ove)** für Content Manager und **[CSP](https://www.patreon.com/x4fab)**, an **[Peter Boese](https://www.patreon.com/peterboese)** für Pure und das gesamte Team hinter **Sol**. Und ein besonderer Gedanke an die **[Overtake.gg](https://www.overtake.gg/)**-Community, ohne die all dies nicht möglich wäre.

*Lizenz: GPLv3*
</details>

<details>
<summary>🇮🇹 <b>Clicca qui per la versione Italiana</b></summary>
<br>

## 🇮🇹 La storia dietro QARL

Come molti di voi, ho passato migliaia di ore su Assetto Corsa. Ho visto questo gioco crescere grazie a persone fantastiche. **Senza Content Manager, QARL non esisterebbe.** È la base di tutto. Volevo solo rendere omaggio a quel lavoro e offrire qualcosa di nuovo, qualcosa di moderno.

Non sto cercando di reinventare la ruota. Ho creato QARL per semplificarmi la vita, e spero che la semplifichi anche alla tua.

**Perché QARL?**
Perché volevo un'interfaccia che assomigliasse a ciò che facciamo oggi, velocissima grazie a Rust, e che non mi chiedesse di configurare 15 cose prima di poter guidare.

Il punto di partenza è la **Procedura Guidata di Primo Avvio**. Rileva il tuo gioco, controlla i tuoi controller, il tuo Steam ID e ti permette di installare **CSP, Sol o Pure direttamente dall'app**. Nessun prerequisito complesso, solo una guida passo passo.

È uno strumento per la comunità, così possiamo continuare tutti a goderci questo gioco incredibile.

### 📸 Screenshot
| **Interfaccia principale** | **Guida visiva integrata** |
| :---: | :---: |
| <img src="docs/screenshots/interface.png" width="400" /> | <img src="static/assets/help/settings/settings_8_help.png" width="400" /> |

| **Gestore Mod** | **Meteo Dinamico** |
| :---: | :---: |
| <img src="docs/screenshots/mods.png" width="400" /> | <img src="docs/screenshots/weather.png" width="400" /> |

**Crediti e Ringraziamenti:**
Un enorme ringraziamento a tutta la community. Grazie a **[Kunos Simulazioni](http://www.kunos-simulazioni.com/)** per Assetto Corsa, a **[Ilja Jusupov (x4fab)](https://github.com/gro-ove)** per Content Manager e **[CSP](https://www.patreon.com/x4fab)**, a **[Peter Boese](https://www.patreon.com/peterboese)** per Pure e a tutto il team dietro **Sol**. E un pensiero speciale alla community di **[Overtake.gg](https://www.overtake.gg/)**, senza i quali nulla di tutto ciò sarebbe possibile.

*Licenza: GPLv3*
</details>
