<div align="center">

# 🗺️ Coevon v1.3

[English](README.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md) · **Français** · [Русский](README.ru.md) · [العربية](README.ar.md)

### La plateforme visuelle de gestion par IA qui permet à chacun de piloter un grand projet logiciel.

**Vous gardez la main, les ingénieurs voient tout et l’IA travaille dans des limites.** Coevon transforme n’importe quel code en une carte lisible et cliquable, vous aide à décider ce qui peut changer et explique en mots simples ce qu’un outil d’IA a fait. Les faits viennent d’une analyse statique sur votre ordinateur, pas des suppositions d’un modèle. Fonctionne avec **Claude Code, Codex, Cursor** et d’autres outils sous **Windows, macOS et Linux**.

[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-0078D6?style=flat-square)](https://github.com/rockpunkgod/coevon)
[![Core](https://img.shields.io/badge/Core-Rust%20%2B%20WinUI%203%20%2B%20AppKit%20%2B%20GTK%204-DEA584?style=flat-square&logo=rust)](https://github.com)
[![Protocol](https://img.shields.io/badge/MCP-Cursor%20%7C%20Claude%20Code%20%7C%20Codex-6E40C9?style=flat-square)](https://modelcontextprotocol.io)
[![Release](https://img.shields.io/badge/Release-v1.4.1-2EA44F?style=flat-square)](https://github.com/rockpunkgod/coevon/releases/tag/v1.4.1)
[![Local-First](https://img.shields.io/badge/Privacy-Local--First%20%26%20Zero%20Silent%20Git-1F6FEB?style=flat-square)](#3-%EF%B8%8F-garde-fous-dingénierie-réels-pas-des-voeux-de-prompt)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue?style=flat-square)](LICENSE)

[Points forts](#-points-forts) · [Flux de travail](#-dune-demande-en-langage-naturel-au-merge-sécurisé) · [Aperçu](#-captures-décran) · [Performances](#-performances-mesurées) · [Démarrage rapide](#-démarrage-rapide) · [MCP](#-intégration-mcp-native-cursor--claude-code--codex)

</div>

---

<a href="https://rockpunkgod.github.io/coevon/video/coevon-v1.3-en.mp4"><img src="docs/demo/video/coevon-v1.3-en.webp" alt="Voir le film Coevon v1.3 (96 s, avec le son)" width="100%"/></a>

<p align="center"><a href="https://rockpunkgod.github.io/coevon/video/coevon-v1.3-en.mp4">▶ Voir le film Coevon v1.3 (96 s, avec le son)</a></p>

> 🐧 Le **[commit `5a448d46a7cc` de la branche principale de Linux](https://github.com/torvalds/linux/commit/5a448d46a7ccedc553b3fc549eca75f12437d0a7)** explique comment Coevon a aidé à corriger la liste des sous-états C33 PSE dans la documentation d’`ethtool`. Avec l’aide de Codex, nous avons comparé cette liste aux énumérations de l’UAPI indexées par Coevon dans `include/uapi/linux/ethtool.h`. Deux énumérations citées n’existaient pas et une autre manquait. Köry Maincent a relu le correctif et Jakub Kicinski l’a intégré à `netdev/net.git`. Après correction, `kernel-doc` en affiche huit au lieu de sept. De plus, le correctif du pilote **[`iio: light: al3010`](https://lore.kernel.org/linux-iio/20270101141429.994-1-carsonwhite060@gmail.com/)** (`Reviewed-by: David Heidelberg`) a été appliqué par Jonathan Cameron sur la branche `fixes-togreg` de `iio.git` (*pas encore dans la branche principale de Linus*), tandis que [`iio: afe: rescale`](https://lore.kernel.org/linux-iio/20261231031421.614-1-carsonwhite060@gmail.com/) (`Tested-by: Yu-Ti Kuo` sur `x86_64` UML et `arm64` RK3588) ainsi que des correctifs pour [`fxos8700`](https://lore.kernel.org/linux-iio/20270101141356.66-1-carsonwhite060@gmail.com/), [`fxas21002c`](https://lore.kernel.org/linux-iio/20270101141439.1713-1-carsonwhite060@gmail.com/), [`max31856`](https://lore.kernel.org/linux-iio/20270101121413.826-1-carsonwhite060@gmail.com/) et [`twl6030-gpadc`](https://lore.kernel.org/linux-iio/20261231031457.56-1-carsonwhite060@gmail.com/) sont en cours de revue sur `linux-iio`. Cartes interactives sans installation : [Linux complet (96 080 fichiers)](https://rockpunkgod.github.io/coevon/linux/) · [`net/ipv4`](https://rockpunkgod.github.io/coevon/linux-ipv4/) · [`iio-rescale`](https://rockpunkgod.github.io/coevon/linux-iio/).

---

## Comprendre, limiter, vérifier

Quatre commandes couvrent le cycle. Elles fonctionnent sur toutes les plateformes, sans modèle d’IA.

```sh
# dessine le projet et ouvre la carte
coevon map .
# trouve le code derrière une erreur, une URL ou une pile
coevon trace "Commande 42 introuvable"
# n’affiche que ce que l’IA doit lire ensuite
coevon entry
# dit ce qui a changé, ce qui peut être touché et si la limite est respectée
coevon report --allow src/orders --test "npm test"
```

![coevon report](docs/demo/video/report-en.png)

| Votre besoin | Ce que fait Coevon | Où |
| --- | --- | --- |
| **Comprendre** | Chaque étape de la carte mène à du vrai code. `coevon trace` va d’une erreur ou d’une adresse aux lignes concernées. Dans l’application de bureau, un petit modèle de votre choix peut expliquer une fonctionnalité en langage courant. | Carte et recherche : toutes. Explications : application de bureau |
| **Modifier sans risque** | Le vert peut changer, le rouge reste verrouillé. Les modifications directes de Codex et Claude Code hors limite sont bloquées, et une vérification arrête au commit ce qui a été changé autrement. Essayez dans une copie séparée et annulez un changement fusionné en un clic. | Blocage des modifications et des commits : toutes. Copies d’essai et annulation : application de bureau |
| **Vérifier clairement** | `coevon report` marche après n’importe quel outil, et Claude Code et Codex peuvent l’afficher chaque fois qu’ils ont fini. Il dit ce qui a changé, ce qui l’utilise, si les fichiers autorisés ont été respectés, si votre test a réussi et quoi essayer à la main. | Toutes les plateformes |
| **Dépenser moins** | `entry`, `blast` et `slice` répondent en 500 octets par défaut : l’IA lit des lignes, pas des dossiers entiers. L’index ne relit que ce qui a changé. MCP est facultatif. | Toutes les plateformes |
| **Aller au fond des choses** | La première vue est simple. Un clic mène aux chaînes d’appels, au code, aux diffs et aux preuves de chaque affirmation. | Toutes ; code et diffs dans l’application de bureau |
| **Démarrer vite** | Installation en une ligne et une commande pour connecter un outil d’IA. Le web et Python sont les mieux pris en charge : routes, composants, requêtes et messages sont reliés. | Toutes |

**Laissez-le travailler seul.** Connectez votre outil d’IA une fois. Ensuite, Claude Code et Codex terminent chaque tâche par le rapport, et les fichiers hors limite n’entrent pas dans vos commits. `coevon guide` donne les identifiants à autoriser.

```sh
coevon init --agents --report --test "npm test"
coevon init --agents --allow file:src/orders.py --commits
```

**Examiner une modification bloquée.** Lancez `coevon blocked`. Si `src/tax.py` figure parmi les fichiers reliés, vérifiez-le avant de lancer `coevon blocked --allow src/tax.py --reason "Uniformiser les arrondis"`. Le motif est facultatif. La page des modifications et `coevon report` indiquent l’autorisation, le lien d’origine et le compte local si disponible. Effacer les blocages conserve l’autorisation jusqu’à la réinitialisation du périmètre.

**Limites connues.** Le blocage couvre les modifications directes. Ce qu’une IA change par une commande de terminal est repéré dans le rapport et au commit, pas avant, et une personne peut sauter volontairement cette vérification. Les appels décidés à l’exécution peuvent manquer, et aucun rapport ne sait si un changement correspond à votre intention.

**L’application de bureau.** Chaque système a sa propre fenêtre : WinUI sous Windows, AppKit sous macOS, GTK 4 sous Linux. Elles partagent le même moteur et ont les mêmes fonctions. L’installation en une ligne l’apporte sur tous les systèmes. Sous Linux, il faut GTK 4.14 et libadwaita 1.5 (Ubuntu 24.04, Debian 13, Fedora 40 ou plus récent).

**Éprouvé sur nous-mêmes et sur Linux.** Coevon est développé avec [sa propre carte](docs/arch-map.json). Le noyau Linux et ses 96 080 fichiers montrent jusqu’où il passe à l’échelle.

---

## 💡 Pourquoi Coevon ?

Les agents IA écrivent vite, mais dès qu'un projet grandit, les vrais problèmes surgissent :

| Codage IA traditionnel | Avec Coevon v1.3 |
| --- | --- |
| Les schémas d'architecture deviennent obsolètes dès le premier jour | **Ancres de code Schema 2** : chaque étape/interface est liée aux symboles réels et graphes d'appels ; toute dérive est détectée automatiquement |
| Modifier une fonction cache son rayon d'impact réel | **Analyse d'impact en direct (`impact`)** : met en évidence étapes amont/aval, périphériques, bases de données, APIs et responsables |
| Les agents modifient des fichiers hors périmètre ou s'auto-valident | **Propriété par rôle + Blocage hors périmètre + Revue indépendante en lecture seule** : contrôlé sur les diffs Git réels |
| Plusieurs agents se marchent dessus ; un quota atteint détruit le travail | **Git Worktree isolé par tâche + Reprise / Relais inter-modèles** : arrêtez sans perte et passez le relais à un autre modèle |
| Risque de `commit`, `stash` ou `rebase` silencieux | **Zéro mutation Git silencieuse** : jamais de commit ni de merge caché ; vous validez explicitement chaque merge fast-forward |

> **Auto-hébergé dès le départ** : Coevon se développe *lui-même* via son propre [`docs/arch-map.json`](docs/arch-map.json), en dispatchant, révisant et fusionnant ses fonctionnalités dans des worktrees isolés.

---

## 🚀 Points forts de la v1.3

- **🖥️ L’application de bureau sur macOS et Linux** : une fenêtre écrite pour chaque système, avec Swift et AppKit sous macOS et GTK 4 sous Linux, et les mêmes fonctions que sous Windows, y compris les tâches d’IA dans une copie séparée, les essais et l’annulation en un clic. Avant chaque exécution, Coevon vérifie l’isolation sur votre ordinateur ; en cas d’échec, rien n’est lancé.
- **🔎 `coevon trace`** (toutes les plateformes) : collez une erreur, une URL ou une pile, et la carte s’ouvre sur le code concerné, avec un court résumé pour tout outil d’IA. La recherche trouve aussi les adresses servies sous un préfixe comme `/api/v1`, les messages dont les noms et nombres sont remplis à l’exécution et ceux gardés dans des constantes.
- **✅ `coevon report`** (toutes les plateformes) : un rapport en mots simples sur n’importe quel changement, quel qu’en soit l’auteur. `--allow` fixe la limite, `--test` lance votre test et `--strict` fait échouer un script ou la CI en cas de problème.
- **📦 Installation en une ligne sur macOS, Linux et Windows** : vérifie le SHA-256 et installe pour l’utilisateur courant, sans sudo, Rust ni Python. Les trois systèmes reçoivent l’application de bureau, la CLI et le lecteur de code.
- **🗺️ `coevon map .`** : de n’importe quel dossier à une carte navigable dans le navigateur, jusqu’aux fonctions et aux appels, en six langues. Rien n’est écrit dans le dépôt.
- **🔌 `coevon mcp-config`** : connecte Claude Code, Codex et Cursor ; affiche les changements, demande confirmation et sauvegarde les réglages.
- **🧭 Carte des fonctionnalités, diagnostic et tests aux limites (application de bureau)** : déverrouillez seulement ce qui peut changer, remontez d’une erreur au code et testez les valeurs limites en Python, Node.js, C/C++ et Rust.

### Aussi dans Coevon

- **🪶 Mode léger par défaut + tout Agent** : copiez des fiches de modification cadrées pour Claude Code, Codex ou Cursor ; les modifications non commitées s'allument sur la carte et dans la page **Modifications** (dans/hors périmètre). Le flux strict avec worktrees devient une extension activable.
- **🌐 Carte système multi-dépôts & Bibliothèque de modules** : relie plusieurs dépôts via 6 types de liens inférés du code (HTTP, files/sujets, IPC, `.proto`/en-têtes, paquets, trames CAN/série), trace l'impact inter-dépôts et compare les modules côte à côte.
- **🧩 Assemblage & adaptation multi-dépôts** : composez un nouveau projet dans le **Plateau d'assemblage** (*tel quel*, *adapter* ou *référence*) avec suivi du commit d'origine.
- **🌍 Interface en six langues via Mozilla Fluent** : bascule instantanée entre chinois, anglais, français, espagnol, russe et arabe, sans redémarrage.

- **⚡ Première carte en quelques secondes sans LLM (`coevon first-map`)** : génère hors ligne une carte complète, explorable et validée par `coevon check` en **2,8–8,2 s** (mesuré sur 7 dépôts réels : `rustls` 2,8 s, `pip` 5,0 s, `tokio` 5,1 s, `libjpeg-turbo` 5,5 s, `networkx` 6,8 s, `mitmproxy` 8,2 s).
  - **Langue de la carte**. Par défaut, `coevon first-map` et l’outil MCP `first_map` créent la carte en anglais. Pour changer de langue, utilisez `--lang fr` ou le paramètre MCP `lang`. Les commandes `coevon map` et `coevon init --agents` utilisent la langue de l’interface ou du système. Pour choisir la langue d’une carte, lancez `coevon map . --lang fr`.
  - Dans l’application, **Plus → Langue de la carte** propose par défaut **Utiliser la langue de l’interface**. Vous pouvez aussi choisir l’une des six langues pour les nouvelles cartes. **Reconstruire la carte** applique ce choix et crée une ébauche distincte sans modifier la carte d’origine ni le dépôt.
- **🔬 Exploration infinie par couches (Carte → Étape / Interface → Fonction → Code)** : double-cliquez pour descendre jusqu'à n'importe quelle fonction et ses appelants/appelés avec fil d'Ariane (`Esc` / `Alt+←`), pliage intelligent des utilitaires courants et mise en évidence en direct des fonctions modifiées.
- **✍️ Affinage par Agent élément par élément (`arch-map.update.json`)** : acceptez ou refusez chaque renommage, description ou regroupement avec contrôle automatique.
- **🧭 Pilotage renforcé** : verdicts critère par critère, comparaison prévu vs. modifié, boîte « En attente de décision », annulation d'un merge en un clic et suivi d'usage/limites.

---

## ✨ Points forts

### 1. 🗺️ Une carte d'architecture vivante, pas des schémas figés
- **Disposition sémantique métier** : flux principaux de gauche à droite, étapes auxiliaires en dessous, voies d'exécution (threads, ISR, tâches RTOS, services, hôtes d'extensions) et modules d'interface (périphériques, DMA, NVIC, bases de données, APIs, outils MCP).
- **Fondée sur des faits de code réels** : intègre **CBM 0.9.0** et **clangd** (avec `compile_commands.json` réel et drivers ARM GCC) pour classer chaque ancre (`verified`, `relocated`, `changed`, `ambiguous`, `missing`).
- **Import automatique depuis vos configurations** : **STM32CubeMX `.ioc`**, **VS Code `package.json`**, **`manifest.json`** (navigateur/Obsidian/Figma), **plugins Claude Code**, **DeviceTree `.dts/.overlay`**, **`pyproject.toml`** et **Docker Compose**.
- **Triage des fonctions non cartographiées** : repère les nouvelles fonctions absentes de la carte pour les rattacher à une étape ou les exclure explicitement.

### 2. 🎯 Demande métier → Spécification figée → Orchestration multi-agents
- **Partez du langage naturel** : cliquez sur **« + Demande métier »**, examinez la proposition (objectifs, parcours, critères d'acceptation, découpage technique repliable) et itérez avec un historique versionné.
- **Panier unifié & Revue finale avant dispatch** : affiche rôles, globs de fichiers, modèles, niveau de raisonnement, périmètre d'envoi des données et contrôles préalables Git/moteur/Guard. **La confirmation fige tout** (ID, révision de carte, prompts, modèles, périmètre).
- **Rôles et modèles découplés** : **Codex**, **Claude Code** et **Gemini 4 Neon** (via Antigravity CLI) configurables par projet. L'humain garde toujours la main.
- **Reprise et relais inter-modèles** : en cas d'arrêt ou de quota atteint, les checkpoints et le worktree sont conservés pour reprendre ou confier la suite à un autre modèle.

### 3. 🛡️ Garde-fous d'ingénierie réels (pas des « vœux de prompt »)
- **Git Worktree isolé par tâche** : un seul écrivain par worktree et parallélisme sans conflit entre worktrees indépendants.
- **Détection des éditions hors périmètre** : compare les diffs Git réels aux règles de propriété de chaque rôle et signale en rouge tout débordement.
- **Revue indépendante en lecture seule & preuves liées** : un implémenteur ne s'auto-valide jamais. Associez vos rapports **JUnit XML** (`classname::name`) et captures **CAN / série / logs** aux étapes et modules.
- **Claude Proxy Guard & isolation stricte d'environnement** : sous Windows, vérifie le proxy local et le pare-feu ; sur tous les systèmes, nettoie les variables `ANTHROPIC_*` / `CLAUDE_CODE_USE_*`, résout les alias en modèles officiels exacts et vérifie l'envoi comme la réponse.
- **Découverte zéro-config de Gemini CLI (`agy.exe`) & contrôle SHA-256** (Windows uniquement pour l’instant) : détecte `agy.exe` (y compris via liens inter-disques), désactive sa mise à jour auto (`AGY_CLI_DISABLE_AUTO_UPDATE=true`) et vérifie son empreinte SHA-256 avant revue.
- **Commit explicite & merge fast-forward** : examinez chaque diff dans le Centre de tâches (ou ouvrez le worktree dans VS Code en un clic) puis validez explicitement le merge.

### 4. 🖥️ Trois fenêtres natives × un cœur Rust
Trois processus : la fenêtre **`coevon-desktop`**, **`coevon-host`** (règles, machine à états, SQLite et filtrage des secrets en Rust) et **`coevon`** (CLI + serveur MCP en Rust). La fenêtre est écrite pour chaque système : WinUI 3 + Win2D sous Windows, Swift et AppKit sous macOS, GTK 4 et libadwaita sous Linux. [Ce qui change selon le système](docs/coevon-native-desktop.md#what-differs).
- Matériaux Mica/Acrylic, thèmes clair/sombre, divulgation progressive **L0 / L1 / L2**, zone de lecture chat de **73 %**, respect de la réduction d'animations et du haut DPI.
- **Zéro prérequis** : le ZIP Windows embarque tous les runtimes (sans Python ni .NET SDK), avec `coevon-install.exe` pour installation isolée, contrôle SHA-256 et `rollback` en une commande.

### 5. 🔌 Serveur MCP natif & export HTML hors ligne
- Connectez **Cursor, Claude Code et Codex** via `coevon mcp-config` (`where`, `impact`, `owners`, `criteria`, `claim`, `progress`, `question`, `proposal` et `--read-only`).
- Exportez une carte HTML interactive autonome avec `coevon build --html`.

---

## 🔄 D'une demande en langage naturel au merge sécurisé

```mermaid
flowchart LR
    A["🗺️ Sélection carte / Demande métier"] --> B["📋 Revue de proposition & retours"]
    B --> C["🔒 Revue finale\nFige périmètre · Rôles · Modèles · Pré-vol"]
    C --> D["🌿 Git Worktree isolé\nCodex / Claude / Gemini par rôle"]
    D --> E["🔍 Audit + Revue lecture seule\nGit Diff · Propriété · JUnit/CAN · Ancres"]
    E -->|Renvoi avec fiche de correction| D
    E -->|Validation et reçu signé| F["✅ Revue humaine & FF-Merge explicite"]
```

---

## 📸 Captures d'écran

| Carte vivante et statut des tâches | Proposition métier et chat |
| :---: | :---: |
| ![Carte vivante](docs/assets/run-map-wide.png) | ![Proposition](docs/assets/plan.png) |
| **Revue finale avant dispatch** | **Centre de tâches (Mode sombre)** |
| ![Revue finale](docs/assets/review-checked.png) | ![Centre de tâches](docs/assets/accepted.png) |
| **Blocage hors périmètre & preuves** | **Triage & merge explicite** |
| ![Hors périmètre](docs/assets/violation.png) | ![Merge explicite](docs/assets/merge-ready.png) |

---

## ⚡ Performances mesurées

Mesures réelles sur la même machine Windows 11 x64 :

### Latence CLI (Rust Release vs Python historique)

| Jeu de données | Commande | Python historique (Médiane) | **Coevon v1.0 Rust (Médiane)** | Gain |
| --- | --- | ---: | ---: | ---: |
| Carte du dépôt (19 nœuds) | `where` | 2 356,7 ms | **29,4 ms** | **~80×** |
| Carte du dépôt (19 nœuds) | `impact` | 2 271,5 ms | **23,8 ms** | **~95×** |
| Grand graphe (100 nœuds) | `impact` | 270,1 ms | **38,1 ms** | **~7,1×** |
| Très grand graphe (1 000 nœuds) | `where` | 963,9 ms | **117,9 ms** | **~8,2×** |
| Très grand graphe (1 000 nœuds) | `impact` | 609,5 ms | **48,6 ms** | **~12,5×** |

### Temps de trame & ressources (Fenêtre réelle A/B)

| Scénario (Nœuds / Écran) | p95 (v1.0 / Origine) | p99 (v1.0 / Origine) | Pics >25 ms (v1.0 / Origine) |
| --- | ---: | ---: | ---: |
| 19 nœuds (240 Hz) | **8,33 ms** / 8,34 ms | **12,5 ms** / 16,7 ms | **0** / 0–2 |
| 100 nœuds (75 Hz) | **8,35 ms** / 8,35 ms | **8,4 ms** / 12,5 ms | **0–2** / 0 |
| 1 000 nœuds (240 Hz) | **8,33 ms** / 12,50 ms | **8,3 ms** / 20,8 ms | **0–2** / 14 |
| 1 000 nœuds (75 Hz) | **8,34 ms** / 8,40 ms | **8,4 ms** / 16,7 ms | **0–1** / 14–16 |

- Zoom fluide **15 %–250 %** (118 paliers vérifiés pixel par pixel), Git en arrière-plan sans vol de focus (**35,26 s → 2,40–2,49 s**, ~14× plus rapide), **0 Mcycles / 0 redessin** au repos sur 10 s et fermeture propre en ~**155 ms**.

---

## 🚀 Démarrage rapide

Installation en une seule ligne sous macOS, Linux ou Windows ; ensuite, `coevon map .` dessine le dépôt et `coevon mcp-config` connecte Claude Code, Codex et Cursor :

```sh
# macOS / Linux
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh

# Windows (PowerShell)
irm https://rockpunkgod.github.io/coevon/install.ps1 | iex

coevon map .
coevon mcp-config
```

[`Coevon-1.4.1-windows-x86_64.zip`](https://github.com/rockpunkgod/coevon/releases/download/v1.4.1/Coevon-1.4.1-windows-x86_64.zip) · [SHA-256](https://github.com/rockpunkgod/coevon/releases/download/v1.4.1/Coevon-1.4.1-windows-x86_64.zip.sha256) · [OFFLINE.md](packaging/windows/OFFLINE.md)

```powershell
# Installation dans un dossier isolé (aucun Python ni .NET SDK requis)
.\coevon-install.exe --root D:\Program\Coevon install
& 'D:\Program\Coevon\Coevon.exe' verify

# Retour arrière instantané
# & 'D:\Program\Coevon\Coevon.exe' rollback
```

```powershell
# Cartographier un nouveau projet
$project = 'D:/Projects/my-app'
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project first-map --out my-app.json
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project --map my-app.json build --html
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project --map my-app.json open
```

---

## 🔌 Intégration MCP native (Cursor / Claude Code / Codex)

```json
{
  "mcpServers": {
    "coevon": {
      "command": "D:/Program/Coevon/Coevon.exe",
      "args": ["launch", "--cli", "--","--map", "D:/Projects/my-app/docs/arch-map.json", "--repo", "D:/Projects/my-app", "mcp", "--agent", "Codex", "--read-only"]
    }
  }
}
```

---

## 🧪 Vérification et limites transparentes

- **14** portes de code et de parité validées (`cargo fmt`, `clippy -D warnings`, **79** tests Rust, **50** tests de contrat Python).
- **27 suites (240+ checks)** tests d'automatisation UI Windows réels validés + répétitions d'installation, mise à jour et retour arrière.
- **Limites connues** : privilégiez d'abord un essai dans un dossier isolé sur une copie de projet ; la planification en direct avec Codex est validée, tandis que le cycle complet en direct avec Claude reste en cours de validation. Les archives portables ne sont pas encore signées numériquement.

---

## 📄 Licence

Distribué sous [Licence Apache 2.0](LICENSE). Les composants tiers embarqués dans les paquets de distribution restent soumis à leurs licences respectives.

---

## ⭐ Star History

<a href="https://www.star-history.com/#rockpunkgod/coevon&Date">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date&theme=dark" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date" />
   <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=rockpunkgod/coevon&type=Date" />
 </picture>
</a>

---

<div align="center">

### ⭐ Coevon vous plaît ? Mettez une étoile !

Si vous en avez assez des agents IA qui perdent le fil de l'architecture ou modifient des fichiers hors périmètre, **ajoutez une étoile au dépôt** et partagez votre stack dans une Issue !

</div>
