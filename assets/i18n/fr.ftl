# Coevon's interface in French. The same ids as zh-CN.ftl, which is the original; the window and the
# background service read the same file. Translated from the English, with the original beside it.

app-name = Coevon

## Feature map
nav-guide = Carte des fonctionnalités
nav-guide-tip = Explorer le projet et choisir ce que l’IA peut modifier
guide-intro = Déverrouillez les fonctions à modifier. Ouvrez Détails pour voir le code.
guide-count = { $count } fonctions
guide-search = Rechercher une fonction, une page ou un fichier
guide-plan = Modifications prévues
guide-locked = Tout est verrouillé. Choisissez une fonction.
guide-green = Modifiable
guide-red = Verrouillée
guide-diagnose = Vérifier le projet
guide-diag-search = Chercher une requête, un champ ou un fichier
guide-diag-issues = Écarts · { $errors }   À vérifier · { $review }
guide-diag-count = Correspondances · { $messages } requêtes de bureau et { $web } requêtes web
guide-diag-note = Dépliez pour voir le code. Les noms, champs, certains types, chemins et traductions sont vérifiés. Testez aussi à l’exécution.
guide-diag-limited = Certains contrôles ou résultats sont limités.
guide-diag-changed = Les fonctionnalités ont changé. Sélectionnez à nouveau celles à autoriser.
guide-diag-none = Aucune requête compatible trouvée. Ce résultat ne valide pas le projet.
guide-diag-empty = Aucun résultat pour cette recherche.
guide-diag-refresh = Revérifier
guide-diag-source = Requête ou référence
guide-diag-receiver = Définition de la requête
guide-diag-schema = Champs attendus
guide-diag-handler = Traitement
guide-diag-candidate = Correspondance possible
guide-diag-missing = Champs manquants · { $keys }
guide-diag-extra = Champs supplémentaires · { $keys }
guide-diag-matched = La requête correspond
guide-diag-unknownmethod = Le destinataire ne reconnaît pas cette requête. Vérifiez le nom.
guide-diag-missingfields = Des champs obligatoires manquent.
guide-diag-rejectedfields = Le destinataire refuse ces champs supplémentaires.
guide-diag-extrafields = Le destinataire peut ignorer ces champs non déclarés.
guide-diag-conditionalfields = Seules certaines branches envoient les champs attendus.
guide-diag-unverified = Le code ne permet pas de vérifier le nom ou les champs.
guide-diag-ambiguousserver = Plusieurs destinataires sont possibles.
guide-diag-ambiguoussender = Plusieurs émetteurs sont possibles.
guide-diag-noserver = Aucun destinataire correspondant.
guide-diag-nosender = Un destinataire a été trouvé, mais le code d’envoi de l’application reste introuvable.
guide-diag-requestenvelope = Un champ principal de la requête semble manquer. Vérifiez la méthode et les paramètres.
guide-diag-replyid = La fenêtre attend une réponse par identifiant. Vérifiez que le champ id correspond bien à cette requête.
guide-diag-reply = Lecture de l’identifiant de réponse
guide-trace-open = Localiser l’erreur
guide-trace-paste = Collez les lignes indiquant les fichiers et les numéros de ligne
guide-trace-local = Recherche locale. Retirez d’abord les données privées.
guide-trace-find = Rechercher
guide-trace-back = Retour
guide-trace-note = Dans l’ordre de la trace. Vérifiez la version du code, car les lignes peuvent avoir changé.
guide-trace-empty = Aucun emplacement trouvé dans le projet. Vérifiez les chemins et incluez les noms de fichiers et les numéros de ligne.
guide-trace-range = Cette ligne n’existe pas dans le fichier. Vérifiez la version.
guide-trace-unavailable = Fichier illisible ou trop volumineux.
guide-trace-steps = Étapes utilisant ce fichier
guide-trace-limited = Seuls les 64 premiers emplacements sont indiqués.
guide-trace-long = Limite de 256 Kio dépassée. Collez uniquement la trace.
guide-diag-unmatchedrequest = Aucun point d’accès ne correspond à la méthode et au chemin.
guide-diag-ambiguousrequest = Plusieurs points d’accès correspondent. Vérifiez celui qui est utilisé.
guide-diag-unresolvedimport = Composant ou fonction locale introuvable.
guide-diag-skippedfile = Impossible de lire ou d’analyser ce fichier.
guide-diag-dynamicrequest = La méthode ou le chemin dépend de l’exécution.
guide-diag-methodmismatch = Ce chemin n’a été trouvé que pour { $methods }.
guide-diag-unobserved = Sans appel de bureau détecté · { $count }
guide-diag-nodesktopcall = Aucun appel trouvé dans le code de bureau analysé. Des tests ou d’autres clients peuvent l’utiliser.
guide-diag-draft = Hors du plan initial · { $count }
guide-diag-withoutfunctions = Aucune fonction reconnue lors de la création du plan.
guide-diag-unreached = Aucune étape du plan initial ne menait à ce fichier.
guide-diag-notindexed = Ce fichier était illisible lors de la création du plan.
guide-diag-translationcount = { $count } messages lus dans { $files } fichiers de langue
guide-diag-invalidtranslation = Traduction illisible. Vérifiez les accolades, les retraits et les pluriels.
guide-diag-duplicatetranslation = Ce message est défini deux fois dans le même fichier.
guide-diag-missingtranslation = Ce message existe dans une autre langue. Vérifiez s’il faut le traduire.
guide-diag-translationvariables = Les paramètres de substitution diffèrent selon la langue.
guide-diag-varmissing = Paramètres manquants · { $keys }
guide-diag-varextra = Paramètres en trop · { $keys }
guide-diag-translation = Fichier de langue
guide-diag-reference = Comparaison
guide-diag-typemismatch = Le type de la valeur ne correspond pas au type attendu.
guide-diag-types = { $field } attend { $expected } et reçoit { $actual }.
guide-type-text = du texte
guide-type-number = un nombre
guide-type-boolean = un booléen
guide-type-list = une liste
guide-type-object = un objet
guide-type-null = une valeur nulle
guide-pending = Choisi, verrouillé
guide-unpick = Retirer de la sélection
guide-picked = Sélection · { $names }
guide-lock = Verrouiller cette fonction
guide-unlock = Autoriser l’IA à modifier cette fonction dans la copie
guide-readonly = Lecture seule
guide-allowed = Modifications permises pour { $names }
guide-affects = Impact possible sur { $names }
guide-handles = Traite les demandes de { $names }
guide-shows = Affiche { $names }
guide-requests = Envoie des demandes à { $names }
guide-page-name = Page { $name }
guide-api-name = API { $name }
guide-check = Vérifiez aussi { $names } après la modification
guide-affected-all = Voir l’impact · { $count } fonctions
guide-impact-limited = La liste est partielle. Vérifiez le code et les tests.
guide-filter-all = Tout
guide-filter-pages = Pages
guide-filter-api = API
guide-filter-selected = Sélection
guide-filter-impact = Sélection et impact
guide-allowed-count = { $count } fonctions choisies. Vérifiez-les dans Sélection.

guide-goal = Quel résultat souhaitez-vous ?
guide-original = Objectif de départ
guide-placeholder = Par exemple, envoyer un seul reçu après le paiement
guide-trial = Essayer
guide-undo = Annuler la modification
guide-undo-tip = Les conflits sont vérifiés avant de vous demander de confirmer l’annulation.
guide-undo-pick = Quelle modification annuler ?
guide-undo-preview = Vérifier si l’annulation est possible
guide-nothing = Aucune modification intégrée à annuler
guide-preview-note = Les essais se font sur une copie. Confirmez la fusion pour modifier le projet.
guide-details = Détails
guide-raw = Exporter le diff Git complet
guide-raw-saved = Diff enregistré dans le dossier de la tâche
guide-evidence = Voir les sources
guide-inspect-map = Carte du code
guide-rebuild-map = Reconstruire la carte
guide-rebuild-map-tip = Crée et ouvre un brouillon à partir du code actuel en conservant la carte d’origine.
guide-clear = Tout verrouiller
guide-reading = Recherche des fonctions et pages…
guide-empty = Aucun résultat. Essayez la carte du code.
guide-more = Voir la suite (reste { $count })
guide-file-count = Fichiers modifiables · { $count }
guide-locked-files = Fichiers partagés verrouillés
guide-stays-locked = Les fichiers partagés avec { $names } restent verrouillés.
guide-shared-only = Une fonction n’a aucun fichier accessible. Vérifiez les partages ou désélectionnez-la.
guide-shared-file = { $file } reste verrouillé par une autre fonction. Vérifiez votre sélection.
guide-no-links = Aucun autre lien détecté. Vérifiez dans l’application.
guide-incomplete = Fichiers ignorés · { $skipped }. Références non résolues · { $unmatched }. L’impact peut être incomplet.
guide-limited = Seule une partie des liens est affichée. Consultez la carte du code.
guide-not-mapped = Détectée dans le code sans étape sur la carte. Consultation possible, sans autorisation de modification.
guide-pin = Ajouter à la carte
guide-pin-info = Seule la carte ci-dessous sera modifiée. Le code reste intact. L’enregistrement verrouille toutes les fonctionnalités et conserve votre objectif.
guide-pin-inside = La carte fait partie du projet. Sa modification restera en attente de commit.
guide-pin-added = Ajouté à la carte. Choisissez Verrouillé pour essayer une modification.
guide-stale = La carte a changé. Rouvrez le projet.
guide-unavailable = Fonctions indisponibles. Vous pouvez ouvrir la carte du code.
guide-retry = Recharger
guide-enable = Activer les essais
guide-enable-note = Coevon utilisera une copie et vérifiera les limites et les avis avant la fusion.
guide-confirm = Vérifier cet essai
guide-confirm-copy = Créer une copie d’essai
guide-copy = Votre projet reste intact
guide-confirm-note = Après la copie, lancez l’IA dans Tâches. Toute modification hors périmètre bloque la validation.
guide-role-details = Modèles, validation et fichiers
guide-review-pending = Terminez d’abord la vérification en attente.
guide-note-required = Décrivez le changement en 1 à 2 000 caractères.

guide-explain = Explication par IA
guide-explain-tip = Vérifiez le contexte et choisissez un modèle. L’envoi peut être payant.
guide-explain-which = Quelle fonction souhaitez-vous comprendre ? Elle peut rester verrouillée.
guide-draft = Voir la question
guide-keep-draft = Discussion conservée. Terminez d’abord la réponse ou le brouillon.
guide-prompt = Expliquez { $names } simplement. Donnez des noms courts, les usages, les pages ou actions concernées et une vérification manuelle. Citez les sources fournies, signalez les incertitudes et ne modifiez aucun fichier.

guide-report = Bilan des modifications
guide-clean = Toutes les modifications sont dans le périmètre autorisé.
guide-unknown = Le périmètre reste à vérifier.
guide-scope-error = Échec de la vérification du périmètre. Ouvrez Détails.
guide-stop = Fusion bloquée
guide-resolve = Restaurez d’abord les fichiers verrouillés
guide-preflight-failed = Copie d’essai non créée
guide-preflight-help = La vérification locale des outils ou des droits a échoué. Consultez les détails puis vérifiez les réglages ci-dessous.
guide-switch-help = L’outil actuel ne peut pas isoler les modifications ici. Passer à Codex relance les vérifications sans appeler de modèle ni modifier les réglages par défaut.
guide-switch = Utiliser Codex pour { $role } cette fois
guide-preflight-ok = Vérifications locales réussies. Créer la copie ne lance pas l’IA.
guide-outside = L’essai a modifié { $names } sans autorisation. Consultez les détails.
guide-changed = { $names } · fichiers modifiés { $count }
guide-file-change = Fichiers modifiés · { $count }
guide-said = Selon l’auteur · { $note }
guide-no-tests = Aucun test défini. Vérifiez manuellement.
guide-failed = Tests en échec · { $names }
guide-test-count = Contrôles validés · { $passed } / { $total }
guide-manual = Essayez « { $names } » en test. Comparez au résultat voulu et refaites une action qui fonctionnait déjà.
guide-page-check = En test, ouvrez { $page }, essayez « { $names } », rechargez et vérifiez le résultat.

guide-connect = Connecter une IA
guide-editor-pick = Choisir un outil local
guide-global = Les réglages personnels seront mis à jour. Toutes les fenêtres pourront consulter ce projet en lecture seule. Le fichier existant sera sauvegardé.
guide-local = Configurer Claude Code pour vous dans ce projet uniquement. Accès en lecture seule.
guide-editor-none = Aucun outil détecté. Installez et lancez Cursor, Windsurf ou Claude Code, puis réessayez.
guide-editor-save = Configurer la lecture seule
guide-editor-saved = Réglages enregistrés. Rechargez l’outil et vérifiez que Coevon est activé.
guide-editor-same = Projet déjà configuré. Aucun changement.
guide-backup = Anciens réglages enregistrés dans { $file }
guide-editor-missing = Outil introuvable. Vérifiez son installation.
guide-editor-home = Dossier personnel introuvable.
guide-editor-invalid = Réglages conservés. Vérifiez le chemin et le format JSON.
guide-editor-conflict = Une autre connexion existe ou les réglages ont changé. Rien n’a été écrasé.
guide-editor-rollback-incomplete = Certaines modifications n’ont pas pu être annulées. Vérifiez ces fichiers avant de réessayer.
guide-editor-claude = Coevon ne lance pas Claude Code pour la configuration. Utilisez mcp-config pour afficher la configuration en lecture seule de ce projet, puis ajoutez-la par votre méthode habituelle et sûre.
guide-agent-intro = Ajoutez au projet un guide pour trouver le point de départ, vérifier les effets et lire les lignes utiles. Les consignes existantes sont conservées.
guide-agent-fallback = Aucun outil détecté. Vous pouvez ajouter un fichier AGENTS.md commun.
guide-agent-protect = Limiter les modifications directes à cette sélection
guide-agent-select = Sélectionnez les fonctions à modifier sur la carte. Pour un fichier partagé, sélectionnez toutes ses fonctions.
guide-agent-limit = Sélection appliquée aux modifications directes dans { $tools }. Fichiers autorisés · { $count }. Activez les hooks dans l’outil. Les commandes et autres écritures ne sont pas contrôlées.
guide-agent-saved-scope = Sélection enregistrée pour { $tools } · { $count } fichiers. Laissez la case vide pour la conserver.
guide-agent-current = Fichiers de la sélection précédente
guide-agent-local-paths = Ces fichiers du projet définissent les limites de modification. Vérifiez les chemins locaux avant tout commit.
guide-agent-mcp = Connecter aussi deux outils MCP en lecture seule
guide-agent-project-mcp = Ajoute une configuration MCP en lecture seule au projet. Vérifiez les chemins locaux avant tout commit.
guide-agent-apply = Configurer le projet
guide-agent-off = Retirer les limites
guide-agent-off-note = Retirer les limites de modification directe de Coevon et garder le guide et les connexions en lecture seule.
guide-agent-remove = Retirer le guide
guide-agent-remove-note = Supprimer les consignes et chemins locaux de Coevon. Conserver la carte, vos consignes et les connexions MCP.
guide-agent-removed = Paramètres mis à jour. Rechargez votre outil IA.
guide-agent-ready = Requête locale réussie. Rouvrez l’outil IA et vérifiez les paramètres du projet.
guide-agent-probe = Échec du contrôle local. Vérifiez Coevon et la carte.
guide-agent-stale = La carte ou la sélection a changé. Vérifiez les fonctions modifiables.
guide-agent-no-hook = Les limites de modification directe sont disponibles pour Codex et Claude Code.

guide-topic-refund = Remboursements
guide-topic-checkout = Validation de commande
guide-topic-login = Connexion
guide-topic-payment = Paiements
guide-topic-email = Courriel
guide-topic-order = Commandes
guide-topic-cart = Panier
guide-topic-search = Recherche
guide-topic-profile = Profil
guide-topic-settings = Réglages
guide-topic-database = Base de données

## Navigation
nav-explore = Explorer
nav-work = Travailler avec des agents
nav-graph = Carte
nav-flow = Flux
nav-modules = Interfaces
nav-todo = À faire
nav-changes = Modifications
nav-tasks = Tâches

## Title bar
title-decisions = En attente de vous
title-decisions-count = { $count ->
    [0] En attente de vous : rien
    [one] En attente de vous : 1 élément
   *[other] En attente de vous : { $count } éléments
}
title-business = Nouveau besoin
title-open-project = Ouvrir un projet
title-switch-project = Changer de projet : { $name }

## More
menu-more = Plus
menu-open-project = Ouvrir un projet…
menu-open-map = Ouvrir un fichier de carte…
menu-reload = Actualiser
menu-choose-repo = Choisir le dépôt de code…
menu-reveal = Afficher dans l'Explorateur de fichiers
menu-roles = Rôles et modèles
menu-agents = Agents de l'espace de travail
menu-activity = Questions, propositions de carte et classement des fonctions
menu-extensions = Extensions
menu-strict = Processus strict : besoins, répartition, validation point par point
menu-appearance = Apparence
menu-theme-system = Utiliser le réglage du système
menu-theme-light = Clair
menu-theme-dark = Sombre
menu-motion = Animations
menu-motion-system = Utiliser le réglage d'animation du système
menu-motion-on = Animations activées
menu-motion-reduced = Réduire les animations
menu-language = Langue · Language
menu-map-language = Langue de la carte
menu-map-language-auto = Utiliser la langue de l’interface
menu-language-system = Utiliser le réglage du système
menu-keys = Raccourcis clavier

## Changes
changes-files = { $count ->
    [one] { $count } fichier modifié
   *[other] { $count } fichiers modifiés
}

## Background service
host-strict-off = Le processus strict est désactivé. Activez-le dans Plus › Extensions, puis réessayez.
host-language-unknown = Cette langue n'est pas disponible ; l'interface reste telle quelle.

## Tips
nav-graph-tip = Carte (Ctrl+1)
nav-flow-tip = Flux (Ctrl+2)
nav-modules-tip = Interfaces (Ctrl+3)
nav-todo-tip = À faire (Ctrl+4)
nav-changes-tip = Modifications non commitées, quel qu'en soit l'auteur (Ctrl+5)
nav-tasks-tip = Tâches (Ctrl+6)
title-decisions-tip = Ce qui vous attend ; choisissez-en un pour aller là où il se traite (Ctrl+J)
title-business-tip = Dites ce dont vous avez besoin en termes métier et obtenez d'abord un plan à relire (Ctrl+N)
title-open-project-tip = Ouvrir un projet
title-project-tip = { $name } : passer à un autre projet ou en ouvrir un
title-pane = Panneau latéral : détails et discussion
title-pane-tip = Panneau latéral : détails et discussion (Ctrl+I)
title-search = Rechercher des étapes, interfaces, fichiers ou fonctions
menu-open-project-tip = Choisissez le dossier du code : sa carte s'ouvre, ou une carte est ébauchée à partir du code, sans modèle
menu-open-map-tip = Quand la carte est gardée à part du code
menu-choose-repo-tip = Quand la carte n'est pas dans le dépôt de code, choisissez le dépôt auquel elle appartient
menu-strict-tip = Ajoute Tâches et Nouveau besoin ; la carte, la liste à faire et les modifications restent inchangées
menu-language-tip = La langue de l'interface ; les mots d'une carte appartiennent au projet et restent tels qu'écrits

## Changes page
list-sep = ,{" "}
changes-title = Modifications
changes-reading = Lecture du code
changes-reading-said = Une fois le dépôt lu, ses modifications non commitées s'affichent ici, par étape. Pour un grand dépôt, comptez quelques dizaines de secondes.
changes-unseen = Les modifications ne peuvent pas être affichées pour l'instant
drill-changes-incomplete = Certaines modifications peuvent manquer. Coevon réessaiera automatiquement.
changes-none = Aucune modification pour l'instant
changes-none-said = Quand vous ou un agent (Claude Code, Codex, Cursor…) modifiez du code dans ce dépôt sans créer de commit, cela s'affiche ici en quelques secondes et l'étape est marquée comme modifiée sur la carte.
changes-sub = { $files ->
    [one] { $files } fichier modifié
   *[other] { $files } fichiers modifiés
} · dans { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}
changes-sub-outside = {" "}· { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
} hors de la carte
changes-pulled-said = { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
} · dans { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}
changes-pulled-outside = {" "}· { $count } hors de la carte
changes-pulled = Tout juste récupéré
changes-seen = Compris
changes-seen-tip = Retire les marques de la carte
changes-on-map = Afficher sur la carte
changes-on-map-tip = Sélectionner cette étape sur la carte
changes-last-order = Dernier ordre : { $label }
changes-order-scope = Il couvre { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}. Copier l'ordre suivant le remplace.
changes-out-of-scope = { $count ->
    [one] { $count } fichier hors de l'ordre a été modifié
   *[other] { $count } fichiers hors de l'ordre ont été modifiés
}
changes-out-of-scope-tip = Un ordre ne permet à l'agent de modifier que les fichiers qu'il liste ; regardez à part les modifications en dehors.
changes-in-scope = Toutes les modifications sont dans le périmètre de l'ordre
changes-no-function = Une modification hors de toute fonction
changes-lines = { $file } · lignes { $from }–{ $to }
changes-outside-order = Hors de l'ordre
changes-see-code = Voir le code
changes-see-code-tip = Entrer dans cette fonction pour voir son code et ce qui l'appelle
changes-open-file = Ouvrir le fichier
changes-off-map = Modifications hors de la carte
changes-off-map-said = Ces fichiers ont changé mais n'appartiennent à aucune étape de la carte.
changes-check-problems = { $count ->
    [one] La vérification de la carte a trouvé 1 problème
   *[other] La vérification de la carte a trouvé { $count } problèmes
}
changes-check-said = En général, une fonction a été renommée ou déplacée, et sa place sur la carte est introuvable. Donnez cet ordre à un agent ; les mises à jour de la carte qu'il rend s'affichent une à une au-dessus de la carte, à vous de choisir.
changes-copy-follow = Copier l'ordre de mise à jour de la carte
changes-copy-follow-tip = Copier pour un agent : remettre la carte à jour avec le code

## To-do
todo-tab = À faire
todo-history-tab = Journal des modifications
todo-copy-selected = Copier la sélection
todo-copy-selected-tip = Copier les éléments cochés (Ctrl+Maj+C)
todo-clear = Vider
todo-clear-tip = Retirer tous les éléments de la liste
todo-strict-on = Activer le processus strict
todo-strict-on-tip = S'active ou se désactive aussi dans Plus › Extensions
todo-title = À faire
todo-strict-tasks = { $count ->
    [one] Ce projet a 1 enregistrement de tâche, issu du processus strict.
   *[other] Ce projet a { $count } enregistrements de tâche, issus du processus strict.
}
todo-selected = { $selected } sur { $total } sélectionnés
todo-empty = La liste à faire est vide
todo-empty-said = Sélectionnez des étapes sur la carte et choisissez « Ajouter à la liste à faire », ou créez un plan dans la discussion et transférez-le ici.
todo-go-graph = Choisir des étapes sur la carte
todo-check-dispatch = Répartir { $item }
todo-check-select = Sélectionner { $item }
todo-place = Trouver { $item } sur la carte
todo-place-tip = Trouver sur la carte
todo-not-on-map = Cet élément n'est encore lié à aucune étape de la carte.
todo-approved-change = Modification de carte approuvée
todo-plan-item = Élément du plan
todo-up = Monter { $item }
todo-down = Descendre { $item }
todo-remove = Retirer { $item } de la liste
todo-role-tip = Le rôle responsable ici
todo-no-role = Aucun rôle
todo-no-role-tip = Décidez qui est responsable avant de répartir
todo-places = { $count ->
    [one] { $count } endroit
   *[other] { $count } endroits
}
todo-writes-map = Met à jour la carte
todo-keeps-map = Carte inchangée
todo-fix-map = Corriger la carte
todo-draw-map = Dessiner la carte
todo-map-only-tip = Ne modifie que le fichier de la carte. Une fois fini, cela revient comme une mise à jour de la carte à relire ; elle prend effet après relecture
todo-steps = { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
}
todo-note-placeholder = Ce qui ne va pas maintenant, et ce que cela doit devenir
todo-note-name = Note de modification pour { $item }
todo-approved-fixed = Ceci a été approuvé et ne peut pas être réécrit ici. Pour le changer, soumettez une nouvelle proposition.
todo-raw = Afficher les données brutes
todo-files = Fichiers qu'il peut modifier ({ $count } ajoutés)
todo-files-placeholder = D'autres fichiers, relatifs au dépôt, un par ligne
todo-files-name = Fichiers que { $item } peut modifier
todo-give = Copier pour un agent
todo-give-tip = Copier les éléments cochés en un seul ordre avec son périmètre (Ctrl+Maj+C)
todo-hand-over = Confier à un agent
todo-hand-over-said = Les éléments cochés deviennent un seul ordre avec son périmètre : ne modifier que les fichiers qu'il liste. Collez-le à votre agent : Claude Code, Codex et Cursor conviennent tous.
todo-pick-one = Cochez d'abord au moins un élément.
todo-changes-show = Pendant que l'agent travaille, les étapes qu'il modifie s'affichent sur la page Modifications.
todo-dispatch = Cette répartition
todo-dispatch-empty = Cochez les éléments à répartir ; la part de chaque rôle s'affiche ici.
todo-review = Relire et répartir
todo-preparing = Vérification du périmètre de la tâche…
todo-review-next = Vous verrez ensuite les fichiers de chaque rôle et ce qui sera envoyé. Les worktrees ne sont créés qu'après votre confirmation.
todo-give-own-tip = Ne pas répartir : copier un seul ordre avec son périmètre pour votre propre agent (Ctrl+Maj+C)
todo-pick-first = Cochez d'abord ce qu'il faut copier dans la liste à faire.
todo-order-label = À faire, { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
todo-copied = { $count ->
    [one] { $count } élément copié.
   *[other] { $count } éléments copiés.
}
todo-copied-paste = { $count ->
    [one] { $count } élément copié ; collez-le à votre agent.
   *[other] { $count } éléments copiés ; collez-les à votre agent.
}
todo-remove-ask = Retirer { $item } ?
todo-remove-said = Sa note et son périmètre partent aussi. C'est irréversible.
todo-remove-do = Retirer
todo-clear-ask = Vider la liste à faire ?
todo-clear-said = { $count ->
    [one] L'élément sera retiré. C'est irréversible.
   *[other] Les { $count } éléments seront retirés. C'est irréversible.
}
todo-history-empty = Pas encore de journal des modifications
todo-history-empty-said = Les tâches fusionnées et les modifications notées à la main s'affichent ici par date.
todo-more = Plus
todo-qa =
    Q : { $question }
    R : { $answer }
todo-no-note = Pas de note
todo-locate = Trouver { $id }

## Page header
header-stages-steps = { $stages ->
    [one] { $stages } section
   *[other] { $stages } sections
} · { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}
header-modules = { $modules ->
    [one] { $modules } interface
   *[other] { $modules } interfaces
} · { $links ->
    [one] { $links } connexion
   *[other] { $links } connexions
}
header-graph-tip = Le chemin principal va de gauche à droite ; chaque interface se place sous la section qui l'utilise le plus
header-flow-tip = Dans l'ordre d'exécution
header-all-edges = Toutes les connexions
header-all-edges-tip = Dessiner chaque connexion entre étapes et interfaces
header-requirements = État des besoins
header-requirements-tip = Marquer chaque étape avec l'état de son besoin : en cours, en attente de vous, échoué, terminé
header-add-module = Ajouter une interface
header-add-module-name = Ajouter un module d'interface

## Assembly tray
tray-empty = Pas encore d'étapes : choisissez Ajouter à un nouveau projet… sur une étape d'un autre dépôt
tray-count = { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
} · { $landed } arrivées
tray-project = Nouveau projet « { $name } »
tray-open = Ouvrir
tray-open-tip = Ouvrir la carte du nouveau projet
tray-next = Suivante non arrivée : { $id }
tray-next-tip = L'étape dont le code n'est pas encore dans le nouveau projet
tray-undo = Annuler
tray-undo-tip = Annuler la dernière modification d'assemblage (Ctrl+Z)
tray-redo = Rétablir
tray-redo-tip = Rétablir (Ctrl+Y)
tray-copy = Copier l'ordre d'assemblage
tray-copy-tip = Liste seulement les fichiers et fonctions que chaque module emporte, pour votre agent
tray-name = Plateau d'assemblage
tray-undone = Annulé : { $what }
tray-redone = Rétabli : { $what }

## Find in the repo group
library-empty-group = Le groupe de dépôts est vide. Ajoutez d'abord des dépôts dans Groupe de dépôts, dans le menu du projet.
library-placeholder = Noms, descriptions ou noms de fonctions, dans n'importe quelle langue
library-title = Chercher dans le groupe de dépôts
library-compare = Comparer
library-compare-tip = Choisissez de deux à quatre étapes pour comparer taille, interfaces, tests, appelants et dernière modification
library-close = Fermer
library-picked = { $count ->
    [one] { $count } étape choisie
   *[other] { $count } étapes choisies
}
library-picked-max = ; quatre au plus
library-picked-more = ; choisissez-en une de plus pour comparer
library-none = Rien trouvé. Essayez d'autres mots, ou un nom de fonction.
library-found = { $count ->
    [one] { $count } trouvé
   *[other] { $count } trouvés
}
library-kind-stage = Section
library-kind-step = Étape
library-kind-module = Interface
library-tick = Comparer { $repo } { $id } { $title }
library-row-name = { $title }, { $where }
compare-size = Taille
compare-size-said = { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
} · { $functions ->
    [one] { $functions } fonction
   *[other] { $functions } fonctions
} · { $lines } lignes
compare-interfaces = Interfaces
compare-takes-from = Prend dans
compare-tests = Tests
compare-tests-said = { $count ->
    [one] { $count } fichier de test la nomme
   *[other] { $count } fichiers de test la nomment
}
compare-no-tests = Aucun test trouvé
compare-callers = Appelée depuis
compare-callers-said = environ { $count } endroits
compare-changed = Dernière modification
compare-license = Licence
compare-no-license = Aucun fichier de licence trouvé
compare-share-alike = {" "}(demande que les œuvres dérivées soient partagées à l'identique)
compare-unknown-license = A un fichier de licence, mais il n'est pas reconnu
compare-open = Ouvrir
compare-open-tip = Ouvrir la carte de ce dépôt avec cette étape sélectionnée
compare-open-name = Ouvrir { $repo } { $id }
compare-title = Côte à côte
compare-approximate = Les tests et les appelants sont trouvés par nom de fonction, donc les nombres sont approximatifs ; les lignes comptent les fichiers où se trouve le code de l'étape.

## Repo group
group-drop = Ajouter au groupe de dépôts
group-cloning = Clonage…
group-checking = Recherche de mises à jour…
group-pulling = Récupération…
group-not-here = Pas sur cet ordinateur
group-dirty = A des modifications non commitées
group-diverged = Les deux côtés ont de nouveaux commits
group-behind = { $count ->
    [one] { $count } commit de retard
   *[other] { $count } commits de retard
}
group-pulled = Nouveaux commits tout juste récupérés
group-no-map = Pas encore de carte
group-latest = À jour
group-system = Carte du système : les dépôts du groupe ensemble
group-system-tip = Chaque dépôt forme un groupe ; les connexions entre eux sont déduites du code (interfaces réseau, messages) ; celles marquées « peut-être » sont incertaines
group-current = Actuel : { $name }
group-find = Chercher dans le groupe de dépôts…
group-find-tip = Bibliothèque de modules : les sections, étapes et interfaces de chaque dépôt, par nom, description ou nom de fonction
group-manage = Gérer le groupe de dépôts…
group-start = Groupe de dépôts : voir plusieurs dépôts ensemble…
group-missing-here = Ce dépôt n'est pas sur cet ordinateur. Clonez-le depuis son adresse Git dans le groupe de dépôts.
group-added = Ajoutés au groupe de dépôts : { $names }.
group-no-git = { $names } : pas de dépôt Git à cet endroit.
group-already = Ces dépôts sont déjà dans le groupe.
group-add-folder = Ajouter un dossier…
group-add-folder-tip = Un dépôt, ou un dossier qui en contient plusieurs ; vous pouvez aussi glisser des dossiers dans la fenêtre
group-clone = Cloner depuis une adresse Git…
group-clone-tip = Cloné avec votre propre Git ; aucun compte ni jeton n'est conservé
group-check = Chercher des mises à jour
group-check-tip = Demander au dépôt distant de chaque dépôt s'il y a de nouveaux commits ; votre code n'est pas modifié
group-pull-all = Tout récupérer
group-pull-all-tip = Avance rapide seulement ; les dépôts avec des modifications non commitées ou de nouveaux commits des deux côtés sont laissés tels quels, avec la raison
group-hourly = Vérifier toutes les heures
group-hourly-tip = Demander en arrière-plan à chaque dépôt distant s'il y a de nouveaux commits ; votre code n'est pas modifié ; toute nouveauté s'affiche à côté du dépôt
group-save = Enregistrer comme fichier…
group-save-tip = Seulement les noms et adresses Git, aucun chemin de cet ordinateur ; mettez-le dans le dépôt de votre équipe et les autres ouvriront le même groupe
group-load = Ouvrir un fichier de groupe de dépôts…
group-load-tip = Un groupe enregistré par quelqu'un ; les dépôts absents ici sont listés, à cloner en un clic
group-title = Groupe de dépôts
group-close = Fermer
group-said = Plusieurs dépôts ensemble : chacun avec sa propre carte, qu'on change depuis le menu du projet (Ctrl+Maj+1 à 9). Retirer un dépôt du groupe ne supprime pas son dossier.
group-empty = Le groupe de dépôts est vide. Ajoutez un dossier, ou clonez depuis une adresse Git.
group-row = { $name } ({ $short })
group-row-current = { $name } ({ $short }) · actuel
group-open = Ouvrir
group-open-tip = Ouvrir la carte de ce dépôt
group-pull = Récupérer
group-pull-tip = Avance rapide seulement
group-fetch = Cloner
group-fetch-tip = Cloner depuis son adresse Git dans un dossier de votre choix
group-fetch-name = Cloner { $name }
group-remove = Retirer
group-remove-ask = Retirer { $name } du groupe de dépôts ?
group-remove-said = Il est seulement retiré du groupe ; le dossier et son code restent tels quels.
group-remove-tip = Le retirer du groupe ; le dossier reste
group-open-name = Ouvrir { $name }
group-pull-name = Récupérer { $name }
group-remove-name = Retirer { $name }
group-map-only = Carte seulement
group-map-only-name = { $name } carte seulement
group-map-only-tip = Pour les très grands dépôts : afficher la carte sans lire le code, pour économiser la mémoire ; la page Modifications, l'entrée sous la carte et les connexions sur la carte du système sont désactivées pour lui
group-url-placeholder = https://… ou git@…
group-url = Adresse Git
group-branch-placeholder = Branche (facultatif)
group-branch = Branche
group-clone-title = Cloner depuis une adresse Git
group-clone-where = Choisir l'emplacement…
group-cancel = Annuler
group-clone-said = Cloné avec votre propre Git. Aucun compte ni jeton n'est conservé ; Git vous demande de vous connecter quand il le faut.
group-cloning-said = Clonage de { $name } ; il apparaîtra dans le groupe de dépôts une fois terminé.
group-file-name = groupe-de-depots
group-saved = Enregistré. Mettez-le dans le dépôt de votre équipe et les autres ouvriront le même groupe.
group-still-missing = Pas encore sur cet ordinateur : { $names }. Choisissez Cloner dans la liste.
group-all-here = Tous les dépôts du groupe sont sur cet ordinateur.
group-drawing = Dessin de la carte du système : lecture de la carte et du code de chaque dépôt pour trouver leurs connexions…
group-not-drawn = La carte du système n'a pas été dessinée.
group-drawn = Carte du système : { $repos ->
    [one] { $repos } dépôt
   *[other] { $repos } dépôts
}, { $links ->
    [one] { $links } connexion
   *[other] { $links } connexions
}
group-drawn-maybe = , dont { $count } seulement peut-être
group-drawn-lost = ; { $count } n'ont pas pu être placées sur une étape
group-drawn-unread = ; { $names } en carte seulement, donc ses connexions n'ont pas été déduites
group-drawn-end = .

## Putting a new project together
how-as-is = Utiliser tel quel
how-rework = Retravailler
how-reference = Référence seulement
assembly-need-group = Ajoutez d'abord ce dépôt au groupe de dépôts (menu du projet › Groupe de dépôts) ; ses étapes pourront ensuite entrer dans un nouveau projet.
assembly-to-last = Ajouter au dernier nouveau projet : { $name }
assembly-to-new = Créer un nouveau projet…
assembly-name-placeholder = Nom du nouveau projet (facultatif ; sinon le nom du dossier)
assembly-name = Nom du nouveau projet
assembly-add-title = Ajouter { $steps } à un nouveau projet
assembly-add-do = Ajouter
assembly-cancel = Annuler
assembly-add-said = La carte du nouveau projet est le plan d'assemblage : chaque étape note le dépôt et le commit d'où elle vient ; dites ensuite comment elle est utilisée et ce qu'il faut ajouter ou retirer.
assembly-same-file = { $id } et { $with } apportent tous deux { $file } : avant l'ordre, choisissez de renommer, fusionner ou n'en garder qu'un
assembly-step-warning = { $id } : { $said }
assembly-added-warn = Ajouté à { $project } : { $steps }. Attention : { $warnings }.
assembly-added = Ajouté à { $project } : { $steps }. Ouvrez-le pour dire comment chacun est utilisé et copier l'ordre d'assemblage.
assembly-warning-sep = {" "};{" "}
assembly-how = Utilisation
assembly-add = À ajouter
assembly-remove = À retirer
assembly-reading = Lecture du code du dépôt source pour trouver les fonctions emportées…
assembly-plan-title = Utilisation de { $id } { $title }
assembly-save = Enregistrer
assembly-from = Depuis { $step } de { $source }, commit { $commit }.
assembly-functions = Fonctions emportées
assembly-cannot = Impossible à déterminer pour l'instant ; l'ordre d'assemblage les liste comme d'habitude.
assembly-took = { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}, environ { $lines } lignes
assembly-took-needs = {" "}; elle appelle aussi des fonctions de { $steps } dans la source
assembly-took-end = . Décochez ce qu'il faut laisser.
assembly-function = { $file }  { $name } (lignes { $from }–{ $to })
assembly-keep = Emporter { $name }
assembly-writing = Rédaction de l'ordre d'assemblage : lecture du code de chaque dépôt source pour trouver ce que chaque module emporte…
assembly-source-files = { $name } : { $files }
assembly-source-more = { $name } : { $files } et d'autres ({ $count } fichiers)
assembly-source-changed = Un dépôt source a changé : { $said }. Les dépôts sources ne devraient pas changer pendant l'assemblage d'un projet ; vérifiez qui l'a modifié.
assembly-copied = Ordre d'assemblage copié ; collez-le à votre agent. Il ne doit lire que les fichiers que l'ordre liste.
assembly-order-label = Ordre d'assemblage
assembly-not-written = L'ordre d'assemblage n'a pas été rédigé.
assembly-copy = Copier l'ordre d'assemblage
assembly-copy-tip = Liste seulement les fichiers et fonctions que chaque module emporte, pour votre agent

## Details pane
details-what-s-wrong-now = Ce qui ne va pas maintenant et ce que cela doit devenir (peut rester vide ; à remplir après la copie)
details-notes = Notes
details-how-change = Comment le changer
details-copy-change-order = Copier l'ordre de modification
details-copy-change-order-paste = Copier l'ordre de modification pour le coller à un agent (Ctrl+C)
details-add-do = Ajouter à la liste à faire
details-add-do-list-hand = Ajouter à la liste à faire, pour la confier plus tard à un agent (Ctrl+Entrée)
details-preview-change-order = Aperçu de l'ordre de modification
details-goals-pick-any = Objectifs (au choix)
details-write-change-order = Rédiger un ordre de modification
details-properties = Propriétés
details-click-step-or-interface = Cliquez sur une étape ou une interface pour voir son code et ce que sa modification atteindrait.
details-how-do-i-select = Comment en sélectionner plusieurs ?
details-shift-click-select-run = Maj+clic pour sélectionner une suite ; Ctrl+clic pour en ajouter une à la fois.
details-text = {" "}: { $note }
details-interface-module = Module d'interface · { $group } · { $kind }
details-from = {" "}· depuis { $source }
details-enter-step = Entrer dans cette étape
details-enter-interface = Entrer dans cette interface
details-see-functions-in-step = Voir les fonctions de cette étape et leurs appels (ou double-cliquez dessus, ou appuyez sur Entrée)
details-see-functions-use-or = Voir les fonctions qui l'utilisent (ou double-cliquez dessus, ou appuyez sur Entrée)
details-stage-reviewed = Section { $id } relue
details-you-ve-looked-at = Vous avez vu le découpage de cette section et ses étapes ; elle n'est plus marquée comme ébauche
details-draft-worked-out-from = { $id } { $name } est une ébauche déduite du code ; personne ne l'a encore relue.
details-functions = Fonctions
details-lines = { $file } · lignes { $line }–{ $end }
details-line = { $file } · ligne { $line }
details-back-map-with-selected = Retour à la carte, avec { $id } sélectionné
details-belongs = Appartient à
details-function-isn-t-in = Cette fonction n'est dans aucune étape de la carte.
details-agent-changing-function = Un agent modifie cette fonction.
details-function-has-changes-not = Cette fonction a des modifications non commitées.
details-ask = Demander
details-ask-about-function-step = Poser une question sur cette fonction et l'étape où elle se trouve
details-copy-change-order-for = Copier un ordre de modification pour cette fonction, à coller à votre agent
details-add-do-list-under = Ajouter à la liste à faire, sous l'étape à laquelle elle appartient
details-open-in-vs-code = Ouvrir dans VS Code
details-code = Code de { $str }
details-code-2 = Code
details-only-first-200-lines = Seulement les 200 premières lignes ; voir la suite dans VS Code.
details-none = Aucun
details-no = Pas de { $label }
details-previous-step = Étape précédente
details-next-step = Étape suivante
details-waiting-for-you = En attente de vous
details-text-2 = { $asks }
details-count = { $count ->
    [one] { $count } endroit à vérifier
   *[other] { $count } endroits à vérifier
}
details-no-code-marked = Aucun code indiqué
details-text-3 = { $count }
details-found-automatically = Trouvé automatiquement : { $at }
details-written-in-map = Écrit dans la carte
details-conditions = Conditions
details-facts = { $facts ->
    [one] { $facts } élément
   *[other] { $facts } éléments
}
details-agent-work = Travail des agents
details-working = { $working ->
    [one] { $working } tâche
   *[other] { $working } tâches
}
details-none-2 = Aucun
details-acceptance-criteria = Critères de validation
details-not-written-yet = Pas encore écrits
details-total = { $total ->
    [one] Écrit
   *[other] Les { $total } écrits
}
details-written = { $written } sur { $total } écrits
details-history = Historique
details-count-2 = { $count ->
    [one] { $count } entrée
   *[other] { $count } entrées
}
details-used-by = Utilisée par
details-no-steps = Aucune étape
details-settings = Paramètres
details-run-evidence = Preuves d'exécution
details-evidence = { $evidence ->
    [one] { $evidence } enregistrement
   *[other] { $evidence } enregistrements
}
details-taking-brings = L'emporter entraîne
details-files = { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
} · environ { $lines ->
    [one] { $lines } ligne
   *[other] { $lines } lignes
}
details-open-see = Ouvrir pour voir
details-reach = Portée
details-reaches-nothing-else = N'atteint rien d'autre
details-reach-2 = { $reach ->
    [one] { $reach } endroit
   *[other] { $reach } endroits
}
details-no-code-location-recorded = Aucun emplacement de code enregistré pour l'instant.
details-working-out = Calcul en cours…
details-can-be-worked-out = Le calcul sera possible une fois le code lu ; rouvrez dans un instant.
details-files-2 = { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}, environ { $lines ->
    [one] { $lines } ligne
   *[other] { $lines } lignes
}, { $t ->
    [one] { $t } fonction
   *[other] { $t } fonctions
}
details-uses-outside = {" "}; utilise { $outside ->
    [one] { $outside } fonction de bibliothèque
   *[other] { $outside } fonctions de bibliothèque
}
details-also-needs-these-steps = {" "}; a aussi besoin de ces étapes :{" "}
details-depends-on-no-other = {" "}; ne dépend d'aucune autre étape.
details-can-t-be-worked = Impossible à calculer pour l'instant.
details-timing = Synchronisation
details-state = État
details-settings-2 = Paramètres
details-records = Enregistrements
details-pins = Broches
details-interrupts = Interruptions
details-priority = { $get }  priorité { $get2 }
details-no-step-uses-yet = Aucune étape ne l'utilise encore.
details-via = Via
details-attached = Rattachés
details-requirements = Besoins ({ $count })
details-version = Version { $version }
details-item-by-item-review = Validation point par point { $passed }/{ $total }
details-n-r = 
    {""}{ $r ->
    [one] { $r } de plus
   *[other] { $r } de plus
}
details-acceptance-conditions = Conditions de validation
details-not-dispatched-yet = Pas encore réparti.
details-version-2 = Version { $version } · { $titled }
details-task-dispatched-from-version = Tâche répartie depuis la version { $version }
details-view-task = Voir la tâche
details-view-task-2 = Voir la tâche : { $name }, { $state }
details-open-questions = Questions ouvertes ({ $count })
details-answer-sent = Réponse envoyée
details-related-map-proposals-waiting = Propositions de carte liées en attente d'approbation ({ $count })
details-proposal-handled = Proposition traitée
details-code-changed-so-old = Le code a changé, donc l'ancien résultat a expiré et ne compte pas comme réussi ; relancez les tests et importez-les pour retrouver rouge ou vert.
details-some-bound-tests-failed = Des tests liés ont échoué ou ont fini en erreur, donc ce n'est pas réussi.
details-all-bound-tests-pass = Tous les tests liés passent sur le code actuel.
details-state-no-results-imported = État : aucun résultat importé pour l'instant pour les tests liés.
details-review = Validation { $result } : { $checkLabel } · { $reason }
details-claimed-agent-says = Pris en charge (selon l'agent) :{" "}
details-latest-progress-agent-says = Dernier avancement (selon l'agent) :{" "}
details-code-changed-so-old-2 = Le code a changé, donc l'ancien résultat ne compte pas comme réussi ; relancez les tests et importez-les pour retrouver rouge ou vert.
details-no-results-imported-yet = Aucun résultat importé pour l'instant pour les tests liés.
details-latest-review = Dernière validation
details-no-agent-says-s = Aucun agent ne dit travailler sur cette étape.
details-past-decisions = Décisions passées ({ $count })
details-q = Q :{" "}
details-options = Options :{" "}
details-text-4 = R :{" "}
details-your-note = Votre note
details-question = Question
details-asked = { $provider } a demandé
details-asked-in-task = Demandé dans la tâche « { $named } »
details-asked-in-task-2 = Demandé dans une tâche
details-also-on = Aussi sur { $join }
details-how-are-these-criteria = À quoi servent ces critères ?
details-they-re-written-on = Ils sont écrits sur cette étape et enregistrés avec la carte. À la validation, chacun est jugé réussi, non réussi ou indéterminable ; une étape sans critères est validée selon la norme de livraison générale.
details-save-acceptance-criteria = Enregistrer les critères de validation
details-there-are-changes-not = Des modifications ne sont pas encore écrites dans la carte.
details-map-changed-or-step = La carte a changé, ou cette étape n'y est plus, donc rien n'a été enregistré. Ce que vous avez rempli est toujours là.
details-writing-map = Écriture dans la carte…
details-written-map-stays-after = Écrit dans la carte ; cela reste après réouverture.
details-not-saved-what-you = Non enregistré ; ce que vous avez rempli est toujours là :{" "}
details-reload-press-save =
    {""}
    Actualisez la carte (F5), puis enregistrez de nouveau.
details-no-tests-bound-yet = Aucun test lié pour l'instant. Liez des cas de test d'un rapport JUnit, et les résultats importés s'affichent sur chaque étape en rouge, vert ou expiré.
details-count-3 = { $count ->
    [one] { $count } cas de test lié
   *[other] { $count } cas de test liés
} : rouge si l'un échoue, vert si tous passent ; après une modification du code, les anciens résultats sont marqués expirés et ne comptent pas comme réussis.
details-bound-tests-one-per = Tests liés (un par ligne, sous la forme classname::name de JUnit)
details-save-bindings = Enregistrer les liens
details-import-test-results = Importer les résultats des tests
details-junit-xml-file-in = Un fichier JUnit XML de l'espace de travail, comme build/test-results.xml
details-import = Importer
details-written-map = Écrit dans la carte.
details-importing = Importation…
details-imported-refreshing-red-green = Importé ; actualisation du rouge et du vert sur la carte.
details-not-imported = Non importé :{" "}
details-saved-with-time-was = Enregistré avec l'heure où il a été rattaché, affiché tel quel.
details-open-code = Ouvrir le code { $a }
details-open = Ouvrir { $fullPath }
details-copy-code-location = Copier l'emplacement du code { $a }
details-code-location-copied = Emplacement du code copié
details-copy-code-location-2 = Copier l'emplacement du code
details-anchors = { $anchors ->
    [one] { $anchors } de plus
   *[other] { $anchors } de plus
}
details-count-4 = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
} · { $join }
details-one-continuous-run = {" "}· une suite continue
details-code-count = Code ({ $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
})
details-trace-along-data-control = Suivre les flux de données et de contrôle
details-text-5 = { $text } { $n }
details-trace-n = Suivre { $text }, { $n ->
    [one] { $n } endroit
   *[other] { $n } endroits
}
details-what-changing-would-reach = Ce que modifier ceci atteindrait (D)
details-what-depends-on-u = Ce dont ceci dépend (U)
details-downstream = Aval
details-upstream = Amont
details-level = Niveau { $key } : { $join }{ $ids }
details-in-all = , { $count } en tout

## Map data
mapdata-model = , modèle { $modelText }.
mapdata-claude-code-sends-list = Claude Code envoie la liste et le contenu du projet nécessaire à Anthropic, via Proxy Guard
mapdata-claude-code-sends-list-unix = Claude Code envoie la liste et le contenu du projet nécessaire à Anthropic
mapdata-gemini-agy-sends-list = Gemini (agy) envoie la liste et le contenu du projet nécessaire à Google (sans passer par Claude Proxy Guard)
mapdata-gemini-agy-sends-list-unix = Gemini (agy) envoie la liste et le contenu du projet nécessaire à Google
mapdata-codex-sends-list-project = Codex envoie la liste et le contenu du projet nécessaire à OpenAI
mapdata-runs-list = { $displayName } exécute la liste
mapdata-claude-code-sends-plan = Claude Code envoie le plan et le contenu du projet nécessaire à Anthropic, via Proxy Guard
mapdata-claude-code-sends-plan-unix = Claude Code envoie le plan et le contenu du projet nécessaire à Anthropic
mapdata-gemini-agy-sends-plan = Gemini (agy) envoie le plan et le contenu du projet nécessaire à Google (sans passer par Claude Proxy Guard)
mapdata-gemini-agy-sends-plan-unix = Gemini (agy) envoie le plan et le contenu du projet nécessaire à Google
mapdata-codex-sends-plan-project = Codex envoie le plan et le contenu du projet nécessaire à OpenAI
mapdata-carries-out-plan = { $displayName } réalise le plan
mapdata-text = { $label } ({ $agentName })
mapdata-map-empty = La carte est vide

## Change orders: how to change, and what for
action-optimize = Améliorer cette partie
action-change = Changer son fonctionnement
action-before = Ajouter une étape avant
action-after = Ajouter une étape après
action-config = Changer les paramètres de l'interface
action-remove = Retirer
action-ask = Demander d'abord
goal-accurate = Plus précis
goal-faster = Plus rapide
goal-cheaper = Moins cher
goal-steadier = Plus stable
goal-lighter = Plus économe en ressources
goal-maintainable = Plus facile à maintenir

## Tasks
tasks-read-tasks-again = Actualiser les tâches
tasks-phases = Phases
tasks-you = Vous
tasks-pick-task = Choisissez une tâche
tasks-task-s-progress-its = L'avancement de la tâche, ses preuves et ce que vous devez décider s'affichent ici.
tasks-no-tasks-yet = Pas encore de tâches
tasks-in-do-list-tick = Dans la liste à faire, cochez des éléments et choisissez Relire et répartir. Une fois confirmée, la tâche s'affiche ici.
tasks-open-do-list = Ouvrir la liste à faire
tasks-couldn-t-read-tasks = Impossible de lire les tâches : { $error }
tasks-project-has-no-tasks = Ce projet n'a pas encore de tâches.
tasks-text = { $count ->
    [one] { $count } tâche
   *[other] { $count } tâches
}
tasks-waiting-for-you = En attente de vous ({ $count })
tasks-in-progress = En cours
tasks-waiting-for-you-2 = En attente de vous
tasks-finished = Terminées
tasks-older-task = Ancienne tâche
tasks-record-only = Consultation seulement
tasks-requirement = Besoin : { $goal }{ $wanted }
tasks-round = Tour { $n }
tasks-text-2 = { $title } ({ $more ->
    [one] { $more } de plus
   *[other] { $more } de plus
})
tasks-text-3 = { $id } { $card }{ $origin }
tasks-waiting-for-you-3 = , en attente de vous : { $title }
tasks-text-4 = , { $more ->
    [one] { $more } de plus
   *[other] { $more } de plus
}
tasks-back-task-list = Retour à la liste des tâches
tasks-round-2 = Tour { $attempt }
tasks-open-task-worktree-in = Ouvrir le worktree de la tâche dans VS Code
tasks-open-in-file-explorer = Ouvrir dans l'Explorateur de fichiers
tasks-worktree-folder-no-longer = Le dossier du worktree n'existe plus.
tasks-copy-worktree-path = Copier le chemin du worktree
tasks-worktree-path-copied = Chemin du worktree copié
tasks-task-questions-map-proposals = Questions de la tâche, propositions de carte et classement des fonctions
tasks-hand-over-phase = Passer le relais de la phase…
tasks-send-back-start-new = Renvoyer et commencer un nouveau tour…
tasks-copy-task-summary = Copier le résumé de la tâche
tasks-external-tracker-reference = Référence de suivi externe…
tasks-past-task-records = Enregistrements des tâches passées
tasks-more-task-actions = Autres actions sur la tâche
tasks-from-requirement-version = Issu d'un besoin · version { $version }
tasks-task-does = Cette tâche fait :{" "}
tasks-older-task-2 = C'est une ancienne tâche
tasks-you-can-see-its = Vous pouvez voir son enregistrement et ses modifications actuelles, mais elle ne peut pas continuer d'ici.
tasks-now = Maintenant
tasks-no-new-action-yet = Pas encore de nouvelle action
tasks-step-quick-runs-end = Cette étape est rapide et va jusqu'au bout ; elle ne peut pas être arrêtée en cours.
tasks-what-do-now = Ce qu'il faut faire maintenant
tasks-who-s-next-which = Qui est le suivant et quel bouton appuyer sont écrits ici. Chaque étape attend votre feu vert.
tasks-stopping = Arrêt…
tasks-stop-keep-worktree = Arrêter et garder le worktree
tasks-check-unfinished-runs = Vérifier les exécutions inachevées
tasks-start-new-round = Commencer un nouveau tour…
tasks-review-what-will-be = Relire ce qui sera fusionné
tasks-revert-merge = Annuler cette fusion…
tasks-first-prepares-revert-commit = Prépare d'abord un commit d'annulation à relire ; la branche cible ne change qu'après votre confirmation
tasks-go = Aller à { $next }
tasks-start = Démarrer { $provider }
tasks-start-independent-review = Démarrer la validation indépendante
tasks-review-by-hand = Valider à la main
tasks-review-by-hand-2 = La valider à la main
tasks-phase-s-usage = Consommation de cette phase : { $text }
tasks-review-you = Validation : vous
tasks-review = Validation : { $job } ({ $checker })
tasks-review-2 = Validation : { $checker }
tasks-phase = Phase { $role } { $state }, { $duty }
tasks-text-5 = { $role } : { $duty }
tasks-changed-files = Fichiers modifiés
tasks-no-changes = Aucune modification
tasks-text-6 = { $n ->
    [one] { $n } fichier
   *[other] { $n } fichiers
}
tasks-none-out-bounds = { $files }, aucun hors périmètre
tasks-some-out-bounds = { $files }, certains hors périmètre
tasks-running = En cours
tasks-not-yet = Pas encore
tasks-passed = Réussi
tasks-sent-back = Renvoyé
tasks-waiting-for-your-review = En attente de votre validation
tasks-not-reviewed-yet = Pas encore validé
tasks-progress = Avancement
tasks-check = Vérification
tasks-setup = Configuration
tasks-activity = Activité
tasks-no-records-yet = Pas encore d'enregistrements
tasks-pages = { $pages } pages
tasks-text-7 = { $log ->
    [one] { $log } entrée
   *[other] { $log } entrées
}
tasks-delivery-note = Note de livraison
tasks-delivered = Livré
tasks-not-delivered-yet = Pas encore livré
tasks-review-evidence = Preuves de validation
tasks-red-lines = Lignes rouges
tasks-text-8 = { $total ->
    [one] Réussi
   *[other] Les { $total } réussis
}
tasks-passed-2 = { $passed } sur { $total } réussis
tasks-check-failed = Échec de la vérification
tasks-checking = Vérification
tasks-not-checked-yet = Pas encore vérifié
tasks-required-tests = Tests obligatoires
tasks-text-9 = { $count ->
    [one] { $count } test
   *[other] { $count } tests
}
tasks-item-by-item-review = Validation point par point
tasks-steps-compared = Étapes comparées
tasks-not-compared-yet = Pas encore comparé
tasks-comparing = Comparaison
tasks-outside-plan = { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
} hors du plan
tasks-all-within-plan = Tout dans le plan
tasks-frozen-settings = Paramètres figés
tasks-set-at-dispatch-they = Fixés à la répartition ; ils ne changent pas
tasks-not-passed = Non réussi
tasks-not-relevant-phase = Sans rapport avec cette phase
tasks-can-t-be-verified = Impossible à vérifier
tasks-no-verdict-yet = Pas encore de verdict
tasks-needs-reason-at-sign = Demande une raison à l'approbation finale
tasks-reason-written = Raison écrite
tasks-verdict-missing = Verdict manquant
tasks-text-10 = { $count ->
    [one] Vérifié
   *[other] Les { $count } vérifiés
}
tasks-checked = { $done } sur { $count } vérifiés
tasks-task-has-no-item = Cette tâche n'a pas de validation point par point : elle vient d'un élément à faire écrit à la main, d'un plan technique ou d'une version d'avant la mise à jour. L'approbation finale ne regarde que le verdict de validation de chaque phase.
tasks-when-does-item-pass = Quand un point est-il réussi ?
tasks-item-passes-when-at = Un point est réussi quand au moins une phase le juge réussi et qu'aucune ne le juge non réussi. Si toutes les phases le jugent sans rapport ou ne peuvent pas le vérifier, l'approbation finale demande une raison écrite.
tasks-item = Point { $key }
tasks-no-phase-has-given = Aucune phase n'a encore donné de verdict.
tasks-text-11 = { $role } : { $verdictLabel }{ $v }
tasks-after-delivery-compares-steps = Après la livraison, ceci compare les étapes que le plan devait modifier aux étapes réellement modifiées.
tasks-comparing-steps-actually-changed = Comparaison des étapes réellement modifiées…
tasks-find-step-on-map = Trouver cette étape sur la carte
tasks-none = Aucune.
tasks-clear-marks-on-map = Effacer les marques sur la carte
tasks-see-these-steps-on = Voir ces étapes sur la carte
tasks-what-if-steps-outside = Et si des étapes hors du plan ont changé ?
tasks-steps-changed-outside-plan = Les étapes modifiées hors du plan ne sont qu'une indication et n'empêchent pas l'approbation finale ; modifier des fichiers qui ne devaient pas l'être compte toujours dans les lignes rouges.
tasks-item-2 = Point { $key } : { $text }
tasks-why-item-can-be = Pourquoi ce point peut être approuvé sans vérification
tasks-these-items-weren-t = Ces points n'ont pas été vérifiés ; l'approbation finale demande une raison
tasks-write-reason-sign-off = Écrire la raison et approuver
tasks-every-phase-judged-not = Toutes les phases l'ont jugé sans rapport ou n'ont pas pu le vérifier. L'approbation finale demande une raison écrite, qui va dans l'enregistrement de la tâche.
tasks-latest = Plus récent
tasks-newer = Plus récents
tasks-older = Plus anciens
tasks-earliest = Le plus ancien
tasks-page = Page { $page } sur { $pages }
tasks-waiting-for-first-action = En attente du premier enregistrement d'action
tasks-text-12 = 
    {""}{ $moreFiles ->
    [one] { $moreFiles } fichier de plus
   *[other] { $moreFiles } fichiers de plus
}
tasks-see-raw-data = Voir les données brutes { $facts }
tasks-only-first-2-000 = Seuls les 2 000 premiers caractères sont affichés.
tasks-read-worktree-changes = Lire les modifications du worktree
tasks-see-phase-s-changes = Voir les modifications de la phase
tasks-files-phase-delivered = Les fichiers livrés par cette phase
tasks-changes-are-read-once = Les modifications sont lues une fois l'exécution terminée.
tasks-reading-actual-changes-since = Lecture des modifications réelles depuis la répartition…
tasks-no-changes-2 = Aucune modification.
tasks-text-13 = { $changes ->
    [one] { $changes } fichier de plus
   *[other] { $changes } fichiers de plus
}
tasks-phase-hasn-t-delivered = Cette phase n'a pas encore livré.
tasks-text-14 = { $count ->
    [one] { $count } fichier modifié
   *[other] { $count } fichiers modifiés
}
tasks-passed-3 = Réussi
tasks-sent-back-2 = Renvoyé
tasks-round-3 = { $who } · tour { $attempt }
tasks-phase-hasn-t-been = Cette phase n'a pas encore été validée.
tasks-reason-for-passing-or = Raison de la réussite ou du renvoi
tasks-say-what-you-checked = Dites ce que vous avez vérifié, ou ce qui doit changer
tasks-i-ve-checked-under = J'ai vérifié { $t ->
    [one] { $t } fichier
   *[other] les { $t } fichiers
} dans « Fichiers modifiés »
tasks-choose-verdict = Choisir un verdict
tasks-verdict-for-item = Verdict du point { $key }
tasks-basis-what-you-looked = Fondement : ce que vous avez regardé et comment vous avez jugé
tasks-basis-for-item = Fondement du point { $key }
tasks-mark-rest-as-passed = Marquer les autres comme réussis, sur la raison ci-dessus
tasks-pass-by-hand = Valider à la main
tasks-send-back-by-hand = Renvoyer à la main
tasks-read-worktree-changes-first = Lisez d'abord les modifications du worktree. Une validation à la main ne vaut que pour ce que vous avez vu.
tasks-check-changes-first-then = Vérifiez d'abord les modifications, puis cochez la case ci-dessus.
tasks-every-acceptance-condition-needs = Chaque condition de validation a besoin d'un verdict et d'un fondement.
tasks-fill-in-reason-first = Remplissez d'abord la raison.
tasks-one-item-was-judged = Un point a été jugé non réussi, donc cette phase ne peut qu'être renvoyée.
tasks-checking-task-s-evidence = Vérification des preuves de la tâche…
tasks-red-lines-are-checked = Les lignes rouges sont vérifiées une fois cette étape terminée.
tasks-no-required-tests-were = Aucun test obligatoire n'a été défini à la répartition.
tasks-tests-can-be-seen = Les tests pourront être vus et lancés une fois cette étape terminée.
tasks-couldn-t-read-test = Impossible de lire les résultats des tests.
tasks-reading-test-results = Lecture des résultats des tests…
tasks-exit-code = Code de sortie { $code }
tasks-report = Rapport { $getFileName }
tasks-archmap-s-own-map = C'est la vérification de carte propre à Coevon ; elle s'exécute d'elle-même à la validation, sans commande à remplir.
tasks-saved-command-contains-credentials = La commande enregistrée contient des identifiants, elle n'est donc pas affichée ici. Vous pouvez exécuter la commande d'origine, ou en saisir une nouvelle complète pour la remplacer.
tasks-program = Programme
tasks-for-example-python = Par exemple, python
tasks-arguments = Arguments
tasks-for-example-m-pytest = Par exemple, -m pytest -q
tasks-time-limit-in-seconds = Durée maximale en secondes
tasks-program-2 = Programme ({ $name })
tasks-arguments-2 = Arguments ({ $name })
tasks-time-limit-in-seconds-2 = Durée maximale en secondes ({ $name })
tasks-save-run = Enregistrer et exécuter
tasks-enter-program-s-name = Saisissez le nom du programme ou son chemin complet.
tasks-can-t-find-program = Programme « { $name } » introuvable. Donnez son chemin complet, ou installez-le d'abord.
tasks-arguments-have-unmatched-quote = Les arguments ont un guillemet non fermé ; vérifiez-les.
tasks-at-most-512-arguments = 512 arguments au plus, aucun trop long et aucun avec un caractère nul.
tasks-run-again = Exécuter à nouveau
tasks-tests-can-only-run = Les tests ne peuvent lancer directement que des programmes .exe. Pour un script .cmd comme npm, indiquez node comme programme et le script qu'il lance comme argument.
tasks-program-must-be-inside = Le programme doit être dans le dossier du projet, ou indiqué par son chemin complet.
tasks-text-15 = { $provider } · { $reviewModel } · { $s }
tasks-role = Rôle
tasks-implementation = Implémentation
tasks-text-16 = { $provider } · { $model } · { $s }
tasks-review-3 = Validation
tasks-delivered-first = Livré d'abord
tasks-allowed-files = Fichiers autorisés
tasks-frozen-at-dispatch-they = Figés à la répartition ; ils ne changent pas pendant l'exécution.
tasks-see-frozen-prompt-settings = Voir le prompt et les paramètres figés
tasks-update-note = Note de mise à jour
tasks-commit-message = Message de commit
tasks-apply-map-update = Appliquer la mise à jour de la carte
tasks-apply-confirmed-map-update = Appliquer la mise à jour de la carte confirmée
tasks-commit-merge-update-external = Créer le commit, fusionner et mettre à jour la carte externe
tasks-commit-fast-forward-merge = Créer le commit et fusionner en avance rapide
tasks-confirm-commit-fast-forward = Confirmer le commit et la fusion en avance rapide
tasks-fill-in-message-first = Remplissez d'abord le message.
tasks-target-branch = Branche cible { $target }
tasks-merges-only-what-was = Ne fusionne que ce qui a été validé
tasks-applies-only-confirmed-map = N'applique que la mise à jour de carte confirmée
tasks-text-17 = { $count ->
    [one] { $count } fichier modifié
   *[other] { $count } fichiers modifiés
}
tasks-external-map-updated-too = La carte externe est aussi mise à jour
tasks-external-map = Carte externe
tasks-original-backed-up-task = L'original est d'abord sauvegardé dans le dossier de la tâche.
tasks-see-map-changes = Voir les modifications de la carte
tasks-cancel-merge = Annuler la fusion
tasks-revert-merge-2 = Annuler cette fusion
tasks-can-t-revert-now = Impossible d'annuler maintenant
tasks-text-18 = { $when }  { $subject }
tasks-these-files-were-changed = Ces fichiers ont été modifiés de nouveau après la fusion. Traitez d'abord ces modifications, puis annulez.
tasks-changes-target-branch = Modifie la branche cible
tasks-revert-commit-added-on = Un commit d'annulation est ajouté sur la branche cible, remettant les fichiers ci-dessous dans leur état d'avant la fusion. Les modifications non commitées de l'espace de travail ne sont pas touchées.
tasks-merge-put-back-before = Cette fusion est annulée et la branche cible revient à son état d'avant la fusion. Les modifications non commitées de l'espace de travail ne sont pas touchées.
tasks-put-back = { $count ->
    [one] { $count } fichier est remis en état
   *[other] { $count } fichiers sont remis en état
}
tasks-external-map-also-goes = La carte externe revient aussi à sa version d'avant la fusion ; le fichier actuel est d'abord mis de côté.
tasks-revert-commit-will-say = Le commit d'annulation dira :{" "}
tasks-revert-commit-ordinary-commit = Le commit d'annulation est un commit ordinaire. Si besoin plus tard, Git peut l'annuler à son tour.
tasks-why-you-re-reverting = Pourquoi vous annulez (va dans le journal de la tâche)
tasks-for-example-after-release = Par exemple : après la mise en ligne, la page de remboursement affichait la mauvaise chose
tasks-why-you-re-reverting-2 = Pourquoi vous annulez
tasks-confirm-reverting-merge = Confirmer l'annulation de cette fusion
tasks-merge-was-reverted = Cette fusion a été annulée
tasks-write-why-you-re = Écrivez d'abord pourquoi vous annulez.
tasks-usage = Consommation : { $line }
tasks-why-start-new-round = Pourquoi commencer un nouveau tour
tasks-say-what-needs-change = Dites ce qui doit changer. Cela va à l'agent du prochain tour.
tasks-send-back-start-new-2 = Renvoyer et commencer un nouveau tour
tasks-new-round = Nouveau tour
tasks-worktree-its-changes-are = Le worktree et ses modifications sont conservés. La livraison et la validation du dernier tour ne restent que comme enregistrements ; il faut livrer et valider à nouveau.
tasks-limits-for-new-round = Limites du nouveau tour : laissez-les pour les garder, changez-les pour en fixer de nouvelles, videz-les pour aucune limite.
tasks-no-limit = Sans limite
tasks-leave-empty-for-no = Laisser vide pour aucune limite
tasks-most-actions = Actions max.
tasks-most-minutes = Minutes max.
tasks-agent-hand-over = Agent qui prend le relais
tasks-model-hand-over = Modèle qui prend le relais
tasks-reasoning-effort = Effort de raisonnement
tasks-model-default = Valeur par défaut du modèle
tasks-why-hand-over = Pourquoi passer le relais
tasks-hand-over-phase-2 = Passer le relais de la phase · { $role }
tasks-confirm-hand-over = Confirmer le passage de relais
tasks-pass-phase-another-agent = Confier cette phase à un autre agent pour continuer. La raison et ce qui est transmis vont dans l'enregistrement de la tâche ; la validation reste la même.
tasks-tracker-name = Nom du suivi
tasks-task-number-or-link = Numéro ou lien de la tâche
tasks-or-paste-reference-json = Ou collez le JSON de référence
tasks-external-tracker-reference-2 = Référence de suivi externe
tasks-save-reference = Enregistrer la référence
tasks-import-json = Importer du JSON
tasks-reference-kept-only-on = La référence n'est gardée que sur cet ordinateur et n'est pas synchronisée en ligne. Ce sont toujours les enregistrements d'Coevon qui décident du verdict de validation.
tasks-task-record = Enregistrement de la tâche
tasks-copy = Copier
tasks-copied-what-s-shown = Contenu affiché copié
tasks-reading = Lecture…
tasks-text-19 = {" "}et { $count ->
    [one] { $count } de plus
   *[other] { $count } de plus
}
tasks-default-effort = Effort par défaut

## Kit
kit-working = En cours
kit-by-hand = À la main
effort-minimal = Minimal
effort-low = Faible
effort-medium = Moyen
effort-high = Élevé
effort-xhigh = Très élevé
effort-max = Maximal
kit-you-implement = Vous implémentez
kit-implements = { $who } implémente
kit-you-review = vous validez
kit-reviews = { $who } valide
kit-job-reviews = { $job } ({ $checker }) valide
kit-duty-sep = ,{" "}
# Words a role's name holds, to pick its icon: the back end, design or the front end, the user.
role-word-backend = Back-end
role-word-design = conception
role-word-user = Utilisateur
# The built-in roles (assets/team.json), shown in the person's language; a project that renames one keeps its words.
team-role-backend = Back-end
team-role-design = Conception d'ensemble, front-end
team-duty-backend = Back-end et implémentation : code métier, tests, builds, puis déploiement et son enregistrement une fois la validation passée. Ne modifie pas le front-end et ne fait pas de choix produit à la place de l'utilisateur. La rigueur sert aux preuves, aux corrections et aux traces : un problème trouvé par une vérification est corrigé par défaut, ou laissé passer avec une marque ; on ne bloque que là où ce qui est envoyé ne peut pas être repris, sans ajouter de barrières « au cas où ». Après une modification, l'enregistre sur la carte avec touched et record ; si le découpage en sections, étapes ou interfaces doit changer, le dit dans la note de livraison, et la conception d'ensemble modifie la structure de la carte.
team-duty-design = Structure d'ensemble et découpage des étapes (la carte d'architecture), front-end et documents de passage pour le back-end ; valide chaque livraison du back-end, avec deux issues seulement : « Réussi » ou « Renvoyé, avec un ordre de modification ». Ne modifie pas directement le code back-end : ce que le back-end doit changer est écrit pour lui en ordre de modification.

## Run overlay
run-workspace = Cet espace de travail
run-task = Tâche « { $named } »
run-task-2 = Une tâche
run-text = { $join } : { $text }
run-in-plan-changed = Dans le plan, modifiée
run-in-plan-not-changed = Dans le plan, non modifiée
run-changed-outside-plan = Modifiée hors du plan
run-workspace-2 = { $agent } · cet espace de travail
run-task-3 = { $agent } · tâche « { $of } »
run-reading = Lecture
run-waiting-for-review = En attente de validation
run-not-passed = Non réussi
run-can-t-tell = Indéterminable
run-tests-pass = Tests réussis
run-tests-fail = Tests échoués
run-tests-expired = Tests obsolètes
run-running = En cours
run-waiting = En attente
run-sent-back-redo = Renvoyé pour refaire
run-passed-review = Validation réussie
run-done = Terminé
run-ran-end-no-verdict = Allé au bout, sans verdict
run-stopped = Arrêté
run-failed = Échoué
run-merged = Fusionné
run-running-2 = En cours
run-done-2 = Terminé
run-waiting-2 = En attente
run-created = Créé
run-inputs-outputs = Entrées et sorties
run-what-takes-in-hands = Ce qu'il reçoit et ce qu'il rend, formats et limites
run-invariants = Invariants
run-conditions-must-hold-at = Conditions qui doivent toujours tenir
run-performance-budget = Budget de performance
run-limits-on-time-memory = Limites de temps, de mémoire et de nombre d'appels
run-things-must-never-do = Ce qu'il ne doit jamais faire
run-approved-difference = Différence approuvée{" "}
run-general-delivery-standard = { $key } · norme de livraison générale
run-new-step-stage = Nouvelle étape { $id } (section { $field }) : { $field2 }
run-new-interface-module = Nouveau module d'interface { $id } : { $field }
run-retire-step-moved = Retirer l'étape { $id }, déplacée vers { $field }
run-stage-s-handoff-becomes = Le passage de la section { $field } devient : { $field2 }
run-text-2 = { $flag }{ $field } { $field2 } → { $field3 }
run-text-3 = {" "}: { $label }
run-kind = Type { $kind }
run-group = Groupe { $group }
run-code = Code{" "}
run-modules = Modules{" "}
run-via = Via{" "}
run-depends-on = Dépend de{" "}
run-proposal-needs-at-least = Une proposition a besoin d'au moins une différence
run-difference-has-no-key = Une différence n'a pas de clé
run-difference-key-has-spaces = La clé de différence { $key } a des espaces au début ou à la fin
run-difference-key-used-twice = La clé de différence { $key } est utilisée deux fois
run-operation-in-change-isn = L'opération « { $op } » de la modification { $key } n'est pas reconnue
run-change-has-content-isn = La modification { $key } a un contenu non reconnu : { $join }
run-difference-has-no-id = La différence { $key } n'a pas d'id
run-difference-s-id-has = L'id de la différence { $key } a des espaces au début ou à la fin
run-difference-in-use-or = Différence { $key } : { $id } est utilisé ou retiré
run-difference-isn-t-valid = Différence { $key } : { $id } n'est pas un id de section ou d'étape valide
run-difference-has-no-title = La différence { $key } n'a pas de titre
run-difference-has-no-what = La différence { $key } n'a pas de description
run-difference-new-step-needs = Différence { $key } : une nouvelle étape a besoin d'un emplacement de code
run-difference-isn-t-valid-2 = Différence { $key } : { $id } n'est pas un id de module valide
run-difference-has-no-name = La différence { $key } n'a pas de nom
run-difference-code-location-can = Différence { $key } : un emplacement de code ne peut pas être vide
run-difference-code-location-must = Différence { $key } : l'emplacement du code doit être dans la racine des sources ({ $reference })
run-difference-doesn-t-say = La différence { $key } ne dit pas quelle étape retirer (id)
run-difference-step-can-t = Différence { $key } : l'étape { $id } ne peut pas être retirée
run-difference-handoff-refers-stage = Différence { $key } : le passage renvoie à une section qui n'existe pas
run-difference-has-no-handoff = La différence { $key } n'a pas de libellé de passage
run-difference-needs-both-ends = La différence { $key } a besoin des deux bouts du flux, from et to
run-difference-remove-must-be = Différence { $key } : remove doit être oui ou non
run-difference-unknown-kind-flow = Différence { $key } : type de flux inconnu { $group }
run-difference-several-differences-change = Différence { $key } : plusieurs différences modifient le même flux
run-difference-depends-on-must = Différence { $key } : depends_on doit être une liste de textes non vides
run-difference-refers-difference-doesn = La différence { $key } renvoie à une différence qui n'existe pas
run-difference-retirement-destination-doesn = Différence { $key } : la destination du retrait n'existe pas ou est retirée
run-difference-via-must-be = Différence { $key } : via doit être une liste de textes non vides
run-difference-modules-must-be = Différence { $key } : modules doit être une liste de textes non vides
run-difference-refers-interface-module = La différence { $key } renvoie à un module d'interface qui n'existe pas
run-difference-flow-refers-something = Différence { $key } : le flux renvoie à quelque chose qui n'existe pas ou est retiré
run-difference-flow-remove-doesn = Différence { $key } : le flux à retirer n'existe pas
run-remove = Retirer{" "}
run-add = Ajouter{" "}
run-loop = une boucle
run-jump = un saut

panels-step-by-step-review = Validation pas à pas

## Run panels
panels-agent-says = { $agent } (selon l'agent)
panels-asked = { $who } a demandé · { $join }
panels-task = {" "}· tâche « { $of } »
panels-or-write-your-own = Ou écrivez votre propre réponse
panels-write-answer = Écrire une réponse
panels-answer-write-into-map = Répondre, et l'écrire dans l'historique de la carte
panels-you-picked-option-also = Vous avez choisi une option et écrit aussi une réponse ; c'est votre réponse qui est utilisée. Videz le champ pour utiliser l'option.
panels-pick-option-first-or = Choisissez d'abord une option, ou écrivez votre propre réponse.
panels-open-map-first = Ouvrez d'abord une carte.
panels-writing-map-history = Écriture dans l'historique de la carte…
panels-map-history = l'historique de la carte
panels-map-history-task = l'historique de la carte de la tâche « { $of } »
panels-written-from-now-on =
    Écrit dans { $where } : { $answer }
    Désormais, cette décision apparaît quand vous consultez { $join } avec where, et à chaque reprise.
panels-not-written-map = Non écrit dans la carte :{" "}
panels-edit-as-form = Modifier en formulaire
panels-edit-json = Modifier le JSON
panels-difference-key-key = Clé de la différence (key)
panels-keys-differences-depends-on = Clés des différences dont elle dépend (facultatif, une par ligne)
panels-stage-stage = Section (stage)
panels-step-id-id = Id de l'étape (id)
panels-title-title = Titre (title)
panels-what-does-what = Ce qu'elle fait (what)
panels-code-locations-one-per = Emplacements du code (un par ligne)
panels-modules-involved-optional-one = Modules concernés (facultatif, un par ligne)
panels-module-id-id = Id du module (id)
panels-name-name = Nom (name)
panels-kind-optional-kind = Type (facultatif, kind)
panels-group-optional-group = Groupe (facultatif, group)
panels-what-does-optional-what = Ce qu'il fait (facultatif, what)
panels-code-locations-optional-one = Emplacements du code (facultatif, un par ligne)
panels-via-modules-optional-one = Modules intermédiaires (facultatif, un par ligne)
panels-step-id-retire-id = Id de l'étape à retirer (id)
panels-moved-destination = Déplacée vers (destination)
panels-kind-flow-group = Type de flux (group)
panels-from-from = De (from)
panels-text = Vers (to)
panels-label-label = Libellé (label)
panels-remove-existing-flow-remove = Supprimer le flux existant (remove)
panels-entry-empty = Cette entrée est vide
panels-entry-has-undefined-operation = Cette entrée a une opération non définie ou des champs particuliers ; continuez à la modifier en JSON.
panels-json-can-t-be = Le JSON est illisible ; corrigez-le avant de revenir au formulaire : { $message }
panels-use-entry = Utiliser cette entrée
panels-entry-can-t-be = Cette entrée est illisible, rien n'a changé : { $message }
panels-map-difference-proposal = Proposition de différences de carte { $name }
panels-version = {" "}· version { $version }
panels-submitted-on = Soumis par { $who } · sur { $join }
panels-approve = Approuver
panels-reject = Rejeter
panels-restore-original-proposal = Rétablir la proposition d'origine
panels-reading-map-proposal-s = Lecture de la carte de la tâche de la proposition…
panels-can-t-approve = Approbation impossible :{" "}
panels-every-difference-has-been = Toutes les différences ont été supprimées ; choisissez Rétablir la proposition d'origine ou Rejeter.
panels-text-2 = { $key }  { $describe }
panels-edit = Modifier
panels-delete = Supprimer
panels-edit-entry = Modifier cette entrée
panels-take-entry-out-proposal = Retirer cette entrée de la proposition
panels-entry-edited-dashed-lines = Entrée { $index } modifiée et pointillés de la carte mis à jour ; l'approbation utilise le contenu modifié.
panels-entry = Entrée { $index } : { $err }
panels-one-entry-taken-out = Une entrée retirée et pointillés de la carte mis à jour ; l'approbation la laisse de côté.
panels-approving = Approbation…
panels-rejecting = Rejet…
panels-sent-waiting-for-result = Envoyé ; en attente du résultat…
panels-not-sent-what-you = Non envoyé ; ce que vous avez rempli est toujours là.
panels-approved-proposal-added-do = Proposition { $name } approuvée ({ $count ->
    [one] { $count } entrée
   *[other] { $count } entrées
}) et ajoutée à la liste à faire ; la validation vérifie que chacune a été réalisée.
panels-rejected-proposal-version-won = Proposition { $name } rejetée ; cette version n'ira pas dans la liste à faire.
panels-not-approved = Non approuvé :{" "}
panels-not-rejected = Non rejeté :{" "}
panels-can-t-read-map = Impossible de lire la carte de la tâche de la proposition :{" "}
panels-proposal-s-original-content = Le contenu d'origine de la proposition est rétabli, ainsi que les pointillés de la carte.
panels-log = Journal
panels-call-trace = Trace d'appels
panels-serial = Série
panels-can-capture = Capture CAN
panels-write-file-path-first = Écrivez d'abord le chemin du fichier.
panels-file-must-be-in = Le fichier doit être dans l'espace de travail { $repo }.
panels-path-can-t-contain = Le chemin ne peut pas contenir « .. ».
panels-no-evidence-attached-yet = Aucune preuve rattachée pour l'instant.
panels-from = De { $who }
panels-not-known-which-commit = {" "}· commit correspondant inconnu
panels-attach-evidence-file = Rattacher un fichier de preuve
panels-file-in-workspace-such = Un fichier de l'espace de travail, comme logs/run.log
panels-kind = Type
panels-attach = Rattacher
panels-map-no-longer-has = La carte n'a plus de module { $module }.
panels-attaching = Rattachement…
panels-attached-refreshing-evidence-list = Rattaché à { $module } ; actualisation de la liste des preuves.
panels-not-attached = Non rattaché :{" "}
panels-text-3 = { $count ->
    [one] { $count } point réussi.
   *[other] Les { $count } points sont réussis.
}
panels-items-didn-t-pass = { $failed } points sur { $count } non réussis ou indéterminables, donc cette livraison n'est pas entièrement réussie
panels-steps-didn-t-pass = {" "}; les étapes non réussies sont marquées en rouge sur la carte et le flux.
panels-content-changed = Contenu modifié
panels-moved = Déplacé
panels-can-t-be-found = Introuvable
panels-ambiguous-needs-confirming = Ambigu, à confirmer
panels-needs-another-check = À revérifier
panels-out-scope = Hors périmètre
panels-map-changes = Modifications de la carte
panels-check-again = Vérifier à nouveau
panels-work-out-again-from = Recalculer à partir du code actuel du worktree de la tâche
panels-task-s-map-compared = La carte de cette tâche, comparée à la répartition
panels-code-locations-all-still = Les emplacements du code correspondent tous encore.
panels-changed-code-locations = Emplacements du code modifiés ({ $count })
panels-implementation-changed = Implémentation modifiée
panels-signature-changed = Signature modifiée
panels-calls-changed = Appels modifiés
panels-moved-2 = Déplacé
panels-text-4 = { $ownerId }{ $anchorId }  { $anchorStatus }
panels-steps-modules-changed = Étapes et modules modifiés :{" "}
panels-out-scope-these-files = Hors périmètre : ces fichiers sont hors de l'ensemble autorisé — { $join }
panels-no-new-functions-off = Aucune nouvelle fonction hors de la carte.
panels-new-functions-off-map = Nouvelles fonctions hors de la carte ({ $count })
panels-into-step = Dans une étape…
panels-write-function-into-chosen = Écrire cette fonction dans les emplacements du code de l'étape choisie (dans la carte de la tâche, fusionnée avec la livraison)
panels-not-part-flow = Hors du flux
panels-mark-as-not-part = Marquer comme hors du flux : les modifications de carte suivantes et touched ne la listeront plus
panels-marking-as-not-part = Marquage de { $code } comme hors du flux…
panels-adding = Ajout de { $code } à { $step }…
panels-marked-as-not-part = Marqué comme hors du flux : { $code }. Les modifications de carte suivantes et touched ne le listeront plus.
panels-added-s-in-task = Ajouté à { $step } : { $code }. C'est dans la carte de la tâche et fusionné avec la livraison.
panels-not-written-task-s = Non écrit dans la carte de la tâche :{" "}
panels-checking-task-worktree = Vérification du worktree de la tâche…
panels-couldn-t-read-map = Impossible de lire les modifications de la carte :{" "}

## Chat
chat-ask = Question
chat-technical-plan = Plan technique
chat-requirement = Besoin
chat-show-every-conversation-in = Afficher toutes les discussions de ce projet
chat-new-conversation = Nouvelle discussion
chat-message-draft = Brouillon du message
chat-add-project-file-or = Ajouter un fichier du projet (ou tapez @chemin)
chat-open-commands-or-type = Ouvrir les commandes (ou tapez / dans un brouillon vide)
chat-see-what-will-be = Voir ce qui sera envoyé
chat-what-agent-gets-time = Ce que l'agent reçoit cette fois
chat-send = Envoyer
chat-send-read-only-ctrl = Envoyer en lecture seule (Ctrl+Entrée)
chat-stop = Arrêter
chat-conversation = Discussion
chat-say-how-plan-should = Dites comment le plan doit changer
chat-ask-about-project-answers = Posez une question sur ce projet ; les réponses sont en lecture seule et ne modifient aucun fichier
chat-say-how-you-d = Dites comment vous voudriez le changer, et obtenez un plan technique
chat-in-your-own-words = Avec vos mots : qui doit accomplir quoi
chat-text = { $providerName } · { $c } · { $effortName }
chat-choose-model = { $providerName } choisir un modèle · { $effortName }
chat-model-settings = Réglages du modèle : { $full }
chat-choose-read-only-agent = Choisir l'agent en lecture seule, le modèle et l'effort de raisonnement
chat-neighbors = Voisins
chat-past-decisions = Décisions passées
chat-file = Fichier
chat-other = Autres
chat-what-agent-gets-time-2 = Ce que l'agent reçoit cette fois : { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}, { $size }
chat-gets-what-s-listed = { $who } reçoit ce qui est listé ci-dessous et cette discussion. Il peut aussi lire les fichiers de ce dépôt, mais pas les modifier.
chat-gets-only-what-s = { $who } reçoit seulement ce qui est listé ci-dessous et cette discussion ; il ne peut ni lire de fichiers ni lancer de commandes.
chat-once-you-pick-steps = Une fois des étapes ou fichiers choisis, chacun est listé ici avec sa taille.
chat-looks-like-secret = Ressemble à un secret
chat-no-steps-or-files = Aucune étape ni aucun fichier sélectionné.
chat-in-all-limit-over = { $size } en tout, limite { $size2 }. Au-delà de la limite rien n'est coupé ; rien n'est envoyé.
chat-message-body-draft-last = Le corps du message est le brouillon et les quatre derniers échanges de cette discussion ; la révision d'un plan ajoute la version précédente ; un besoin ajoute les rôles disponibles et les ids et noms de la carte.
chat-attachment-looks-like-holds = Une pièce jointe semble contenir un secret
chat-has-what-looks-like = { $join } contient ce qui ressemble à une clé ou un mot de passe. Une fois envoyé à un agent, impossible de le récupérer. Envoyer quand même ?
chat-send-anyway = Envoyer quand même
chat-start-new-conversation = Commencer une nouvelle discussion ?
chat-reply-being-written-will = La réponse en cours de rédaction s'arrêtera. L'ancienne discussion et tout brouillon non envoyé sont conservés.
chat-stop-start = Arrêter et commencer
chat-remove-from-context = Retirer { $step } du contexte
chat-remove-file = Retirer le fichier { $file }
chat-add-selected-steps-context = Ajouter les étapes sélectionnées au contexte
chat-revising-current-plan-write = Révision du plan actuel ; écrivez vos remarques.
chat-cancel-feedback = Annuler les remarques
chat-path-within-project = Chemin dans le projet
chat-project-file = Fichier du projet
chat-pick-file-map-knows = Choisissez un fichier connu de la carte, ou tapez un autre chemin du projet.
chat-read-only-agent = Agent en lecture seule
chat-model = Modèle
chat-refresh-models = Actualiser les modèles
chat-waiting-for-reply = En attente d'une réponse
chat-ask-about-project = Poser une question sur ce projet
chat-answers-look-only-at = Les réponses s'appuient uniquement sur ce que vous fournissez et ne modifient aucun fichier.
chat-see-plan-first-then = Voir d'abord le plan, puis décider s'il faut changer
chat-pick-steps-add-them = Choisissez des étapes et ajoutez-les au contexte ; un plan peut aller directement dans la liste à faire.
chat-start-from-business-goal = Partir de l'objectif métier
chat-you-ll-see-goal = Vous verrez d'abord l'objectif, le flux et les conditions de validation. Rien n'est réparti avant votre confirmation.
chat-earlier = Plus anciens
chat-later = Plus récents
chat-asked-for = Demandé : { $requested }
chat-dispatched = Réparti
chat-text-2 = { $name } { $state }{ $task }
chat-model-service-says-round = Le service du modèle indique que ce tour a utilisé ce modèle
chat-chose = Choisi : { $requested }
chat-model-service-didn-t = Le service du modèle n'a pas indiqué quel modèle il a utilisé ; c'est celui que vous avez choisi
chat-not-finished = Inachevé
chat-version = { $t } · version { $version }
chat-copy-original-text = Copier le texte d'origine
chat-original-text-copied = Texte d'origine copié
chat-business-goal = Objectif métier
chat-how-people-will-use = Comment les gens l'utiliseront
chat-what-counts-as-done = Ce qui compte comme terminé
chat-past-versions-are-for = Les anciennes versions sont seulement à consulter.
chat-round-s-usage = Consommation de ce tour : { $line }
chat-give-feedback = Faire des remarques
chat-move-do = Tout ajouter à la liste à faire
chat-plan-has-no-work = Ce plan n'a aucun élément de travail attribué à des rôles, donc rien à ajouter à la liste à faire.
chat-technical-breakdown = Découpage technique
chat-alternatives = Variantes
chat-differences-between-versions = Différences entre versions
chat-what-was-sent = Ce qui a été envoyé
chat-requested-model = Modèle demandé { $requested } · { $t }
chat-selected-steps = Étapes choisies{"  "}
chat-attachments = Pièces jointes{"  "}
chat-run-evidence = Preuves d'exécution
chat-records-looked-at = Enregistrements consultés
chat-find-on-map = Trouver { $id } sur la carte
chat-item-isn-t-tied = Cet élément n'est encore lié à aucune étape de la carte.
chat-after-adding-do-list = Après l'ajout à la liste à faire, indiquez les fichiers qu'il peut modifier.
chat-add-only-item-do = Ajouter seulement cet élément à la liste à faire
chat-version-same = Cette version est identique.
chat-choose-model-2 = Choisir un modèle
chat-default-reasoning-effort = Effort de raisonnement par défaut
chat-current-plan = Plan actuel
chat-past-plan = Plan précédent
chat-effort = Effort { $name }

## Map layout
layout-main-path = Chemin principal
layout-off-main-path = Hors du chemin principal
layout-interface-modules = Modules d'interface
layout-used-by-no-step = Utilisé par aucune étape

## Map
graph-exit = Sortie
graph-text = { $kind } : { $label }
graph-used-by = { $name } ({ $kind })
    {""}{ $what }
    Utilisé par { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
}
graph-run-evidence-attached-see = 
    {""}{ $evidenceCount ->
    [one] { $evidenceCount } preuve d'exécution rattachée
   *[other] { $evidenceCount } preuves d'exécution rattachées
} ; voyez-les dans le panneau des propriétés ou sur la page Interfaces
graph-draft-worked-out-from =
    {""}
    Ébauche : déduite du code, pas encore relue
graph-click-select-whole-stage =
    {""}
    Cliquez pour sélectionner toute la section
graph-state = État :{" "}
graph-review = Validation { $resultLabel } : { $checkLabel } · { $reason }
graph-not-passed-in-all = {" "}({ $failedCount } non réussis en tout)
graph-code-changed-so-old = {" "}: le code a changé, les anciens résultats ne comptent donc pas comme réussis
graph-click-question-mark-answer = { $count ->
    [one] { $count } question ouverte
   *[other] { $count } questions ouvertes
} ; cliquez sur le point d'interrogation pour répondre
graph-link = Lien
graph-text-2 = { $laneLabel } · { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
}
graph-parallel = {" "}· parallèle
graph-draft-not-reviewed-yet = {" "}· ébauche, pas encore relue
graph-progress = Avancement :{" "}
graph-progress-agent-says = Avancement (selon l'agent) :{" "}
graph-step-has-uncommitted-changes = Cette étape a des modifications non commitées dans l'espace de travail ; cliquez pour voir quelles fonctions ont changé
graph-changed = Modifié
graph-click-answer = { $id } · { $count ->
    [one] { $count } question ouverte
   *[other] { $count } questions ouvertes
} ; cliquez pour répondre
graph-expired = Obsolète
graph-open-questions = { $id } { $title } · questions ouvertes
graph-map-difference-proposal-waiting = Proposition de différences de carte en attente d'approbation { $name }
graph-version = {" "}· version { $ver }
graph-with-unapproved-edits = {" "}(avec des modifications non approuvées)
graph-submitted-by = Soumis par { $who }
graph-fix-before-can-be = { $issues ->
    [one] { $issues } problème
   *[other] { $issues } problèmes
} à corriger avant l'approbation ; cliquez pour voir pourquoi
graph-click-edit-approve-or = Cliquez pour modifier, approuver ou rejeter
graph-new-step-invalid-stage = Nouvelle étape (section non valide)
graph-new-interface = Nouvelle interface { $id }
graph-retired-moved = Retirée, déplacée vers { $field }
graph-handoff-becomes = Le passage devient : { $field }
graph-new-loop = Nouvelle boucle
graph-new-jump = Nouveau saut
graph-text-3 = {" "}:{" "}
graph-via = {" "}· via { $short }
graph-shared = {" "}· partagée, { $used ->
    [one] { $used } étape
   *[other] { $used } étapes
}
graph-text-4 = {" "}· { $used ->
    [one] { $used } étape
   *[other] { $used } étapes
}
graph-receive-read = Reçoit / lit
graph-write = Écrit
graph-call = Appelle
graph-configure = Configure
graph-changed-2 = Modifié
graph-not-passed = Non réussi
graph-waiting-for-you = En attente de vous
graph-not-dispatched-yet = Pas encore réparti
graph-not-finished = Inachevé
graph-reverted = Annulé
graph-state-unknown = État inconnu
graph-requirement = Besoin : { $goal }
graph-version-2 = version { $version }
graph-step-also-part = Cette étape fait aussi partie de { $more ->
    [one] { $more } autre besoin
   *[other] { $more } autres besoins
}
graph-click-see-step-s =
    {""}
    Cliquez pour voir l'historique de cette étape
graph-open-questions-2 = Questions ouvertes
graph-claimed-agent-says = Pris en charge (selon l'agent)
graph-proposals-waiting-for-approval = Propositions en attente d'approbation
graph-preview-reach = Aperçu de la portée
graph-only-outside-agents-in = Seulement les agents extérieurs de cet espace de travail
graph-only-task = Seulement la tâche « { $named } »
graph-only-one-task = Seulement une tâche
graph-requirement-2 = Besoin :{" "}

## Main window
main-search = Rechercher
main-clear-search-trace-selection = Effacer la recherche, le suivi et la sélection
main-map-flow-interfaces-do = Carte, flux, interfaces, à faire, modifications ; avec le processus strict, aussi les tâches
main-repo-group-s-repositories = Les dépôts du groupe de dépôts, par numéro
main-find-in-repo-group = Chercher dans le groupe de dépôts : sections, étapes et interfaces de tous les dépôts
main-back-previous-or-next = Revenir à la carte ouverte précédente ou suivante, y compris d'un dépôt à l'autre ; en profondeur, remonter d'un niveau
main-move-between-steps = Passer d'une étape à l'autre
main-open-or-close-current = Ouvrir ou fermer les onglets de la page actuelle
main-shift-arrow-keys-shift = Maj+flèches / Maj+clic
main-select-run-flow = Sélectionner une suite du flux
main-ctrl-click-ctrl-space = Ctrl+clic / Ctrl+Espace
main-add-selection-one-at = Ajouter à la sélection un par un
main-select-whole-stage = Sélectionner toute la section
main-trace-downstream-upstream = Suivre l'aval / l'amont
main-add-do-list-in = Ajouter à la liste à faire ; dans la discussion, envoyer
main-copy-ticked-do-items = Copier les éléments à faire cochés
main-show-or-hide-right = Afficher ou masquer le panneau de droite
main-open-another-map = Ouvrir une autre carte
main-read-map-again = Actualiser la carte
main-move-between-search-content = Passer entre la recherche, le contenu et le panneau de droite
main-shift-f10-menu-key = Maj+F10 / touche Menu
main-context-menu = Menu contextuel
main-map-drag-wheel = Carte : glisser / molette
main-pan-shift-wheel-sideways = Se déplacer (Maj+molette pour horizontal)
main-map-ctrl-wheel-0 = Carte : Ctrl+molette, + / -, 0
main-zoom-fit-window = Zoom, ajuster à la fenêtre
main-map-double-click-empty = Carte : double-clic dans le vide
main-fit-window = Ajuster à la fenêtre
main-zoom-fit-window-2 = Zoom { $text }, ajuster à la fenêtre
main-reading-again-failed-so = L'actualisation a échoué ; le contenu affiché est toujours le précédent : { $message }
main-map-updated = Carte mise à jour le { $version }
main-map-version = Version de la carte { $version }
main-match-code = ⚠ { $count ->
    [one] { $count } endroit ne correspond pas
   *[other] { $count } endroits ne correspondent pas
} au code
main-map-file-changed-was = Le fichier de la carte a changé et a été relu.
main-pick-folder-with-code = Choisissez le dossier du code
main-see-sample-project = Voir le projet d'exemple
main-open-map-file-kept = Ouvrir un fichier de carte gardé à part…
main-start-from-project = Commencer par un projet
main-pick-folder-with-code-2 = Choisissez le dossier du code : sa carte s'ouvre s'il en a une ; sinon, une carte est ébauchée à partir du code, sans modèle, et vous la relisez.
main-map-can-t-be = Cette carte ne peut pas être ouverte
main-file-wasn-t-changed = Le fichier n'a pas été modifié. Corrigez-le et choisissez « Actualiser », ou ouvrez un autre projet.
main-open-another-project = Ouvrir un autre projet…
main-project = Projet : { $folderName }
main-copy-map-file-s = Copier l'emplacement du fichier de la carte
main-map-file-location-copied = Emplacement du fichier de la carte copié
main-reason = Raison : { $problem }
main-text = { $traceName } { $count }
main-no = Pas de { $traceName }
main-text-2 = { $count ->
    [one] { $count } résultat
   *[other] { $count } résultats
}
main-no-2 = { $join }{ $sel } : pas de { $traceName }.
main-copied-change-order-for = Ordre de modification pour { $label } copié ; collez-le à votre agent.
main-file-not-found = Fichier introuvable : { $path }
main-can-t-open = Impossible d'ouvrir : { $message }
main-trace-downstream = Suivre l'aval
main-trace-upstream = Suivre l'amont
main-add-do-list = Ajouter à la liste à faire
main-copy-ids = Copier les ids
main-copied = Copié : { $label }
main-how-use = Utilisation…
main-add-new-project = Ajouter à un nouveau projet…
main-open-code = Ouvrir le code
main-show-in-flow = Afficher dans le flux
main-show-on-map = Afficher sur la carte
main-show-in-interfaces = Afficher dans Interfaces
main-select-use = Sélectionner { $count ->
    [one] l'étape qui l'utilise
   *[other] les { $count } étapes qui l'utilisent
}
main-code-repository =
    { $label }
    Dépôt de code { $repo }
main-others = {" "}et d'autres

## Interfaces
modules-text = { $name }, { $kind }
modules-run-evidence-latest = Preuves d'exécution : { $count ->
    [one] { $count } preuve
   *[other] { $count } preuves
} · la dernière { $formatLabel } { $time }
modules-run-evidence = { $title } ({ $id }) · preuves d'exécution ({ $count ->
    [one] { $count } preuve
   *[other] { $count } preuves
})
modules-pick-module-in-list = Choisissez d'abord un module dans la liste, puis voyez ou rattachez des preuves.
modules-run-evidence-kept-by = Preuves d'exécution de { $title } ({ $id }) : conservées par date et par commit ; ouvrez-en une pour voir son texte.
modules-module-run-evidence = Preuves d'exécution du module
modules-text-2 = { $count ->
    [one] { $count } broche
   *[other] { $count } broches
}
modules-interrupts = Interruptions { $join }
modules-dma = DMA { $join }
modules-via = Via { $join }
modules-text-3 = { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
} : { $join }{ $users }
modules-id-required = ID (obligatoire)
modules-for-example-uart-debug = Par exemple : uart-debug, payment-api
modules-module-id-required = ID du module, obligatoire
modules-name-required = Nom (obligatoire)
modules-for-example-debug-serial = Par exemple : port série de débogage, API de paiement
modules-module-name-required = Nom du module, obligatoire
modules-kind-optional = Type (facultatif)
modules-for-example-serial-port = Par exemple : port série, service API, base de données
modules-module-kind-optional = Type du module, facultatif
modules-group-optional = Groupe (facultatif)
modules-for-example-leave-empty = Par exemple : { $join } ; laisser vide pour « Autres »
modules-leave-empty-for-other = Laisser vide pour « Autres »
modules-module-group-optional = Groupe du module, facultatif
modules-what-does-optional = Ce qu'il fait (facultatif)
modules-what-module-offers-who = Ce que ce module offre et qui l'utilise
modules-module-description-optional = Description du module, facultative
modules-code-locations-optional-one = Emplacements du code, facultatif : un chemin par ligne, relatif à la racine des sources de la carte, ou fichier:symbole
modules-paths-relative-map-s = Chemins relatifs à la racine des sources de la carte (pour cette carte, la racine du dépôt), écrits fichier ou fichier:symbole.
modules-paths-relative-map-s-2 = Chemins relatifs à la racine des sources de la carte { $root }/, écrits fichier ou fichier:symbole ; drivers/uart.c désigne { $root }/drivers/uart.c.
modules-related-steps-optional = Étapes liées (facultatif)
modules-related-steps-pick-any = Étapes liées ; au choix
modules-related-steps-optional-picked = Étapes liées (facultatif, { $count } choisies)
modules-map-has-no-steps = La carte n'a pas encore d'étapes.
modules-add-module = Ajouter un module
modules-add = Ajouter
modules-adding = Ajout…
modules-map-s-open-has = La carte ouverte a changé, ce formulaire n'écrira donc plus rien. Fermez-le et ajoutez de nouveau dans la nouvelle carte.
modules-enter-module-id = Saisissez l'ID du module.
modules-module-id-can-t = L'ID du module ne peut pas contenir d'espaces.
modules-map-already-has-module = La carte a déjà un module ou une étape avec l'ID { $id } ; choisissez-en un autre.
modules-enter-module-name = Saisissez le nom du module.
modules-code-locations-must-be = Les emplacements du code doivent être des chemins relatifs à la racine des sources de la carte, ni absolus ni avec .. : { $trim }
modules-not-added = Non ajouté : { $message }

## Drill
drill-lines-are-calls-worked = Les lignes sont des appels déduits du code ; personne ne les a relus.
drill-where-you-are = Où vous êtes
drill-reading-code-again = {" "}· relecture du code
drill-couldn-t-read-level = Impossible de lire ce niveau
drill-try-again = Réessayer
drill-reading-code = Lecture du code…
drill-first-time-takes-few = La première fois prend quelques secondes ; ensuite, passer d'un niveau à l'autre est immédiat.
drill-text = { $join } · { $at }
drill-agent-changing = Un agent la modifie
drill-function = Fonction { $shortName }, { $where }
drill-text-2 = , { $changed }
drill-enter-see-what-calls = . Entrer pour voir ce qu'elle appelle
drill-lines =
    { $str }
    { $str2 } lignes { $int }–{ $int2 }
drill-uses-interfaces =
    {""}
    Utilise les interfaces : { $modules }
drill-text-3 = { $str }  { $where }
drill-enter = Entrer dans { $str }
drill-lines-are-calls-worked-2 = Les lignes sont des appels déduits du code ; personne ne les a relus
drill-glow-agent-changing = Halo : un agent la modifie
drill-green-frame-uncommitted-changes = Cadre vert : modifications non commitées
drill-no-functions-found = Aucune fonction trouvée
drill-worked-out-from-code = { $n ->
    [one] { $n } fonction
   *[other] { $n } fonctions
} · déduit du code
drill-from = Depuis { $id }
drill-previous-step-enter = Étape précédente { $id } { $title } ; y entrer
drill-text-4 = Vers { $id }
drill-next-step-enter = Étape suivante { $id } { $title } ; y entrer
drill-whole-file = Fichier entier · { $int ->
    [one] { $int } fonction
   *[other] { $int } fonctions
}
drill-file-enter = Fichier { $fileName }, { $int ->
    [one] { $int } fonction
   *[other] { $int } fonctions
} ; y entrer
drill-function-can-t-be = Cette fonction est introuvable dans le code
drill-function-can-t-be-2 = { $title } : cette fonction est introuvable dans le code ; cet endroit de la carte doit être mis à jour
drill-with-name = { $title } : { $count } portent ce nom
drill-functions-are-named-pick = { $count } fonctions s'appellent { $title } ; choisissez-en une pour y entrer
drill-text-5 = { $count ->
    [one] { $count } fonction
   *[other] { $count } fonctions
}
drill-text-6 = { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}
drill-step-has-no-code = Cette étape n'a pas d'emplacement de code
drill-worked-out-from-code-2 = {" "}· déduit du code
drill-more-not-drawn = {" "}; { $more } de plus non dessinées
drill-stage-has-not-drawn = Cette section a { $more ->
    [one] { $more } fonction de plus non dessinée
   *[other] { $more } fonctions de plus non dessinées
} ; entrez dans une de ses étapes pour voir toutes ses fonctions.
drill-file-has-not-drawn = Ce fichier a { $more ->
    [one] { $more } fonction de plus non dessinée
   *[other] { $more } fonctions de plus non dessinées
} ; vous pouvez les atteindre depuis les fonctions qui les appellent.
drill-step-has-no-code-2 = Cette étape n'a pas d'emplacement de code jusqu'à une fonction.
drill-no-step-uses-yet = Aucune étape ne l'utilise encore
drill-used-by-worked-out = Utilisée par { $list ->
    [one] { $list } étape
   *[other] { $list } étapes
} · { $total ->
    [one] { $total } fonction
   *[other] { $total } fonctions
} · déduit du code
drill-calls = L'appellent
drill-common = Courantes : { $names }{ $common }
drill-called-from-many-places = { $count ->
    [one] { $count } fonction courante qu'elle appelle
   *[other] { $count } fonctions courantes qu'elle appelle
} : appelées de beaucoup d'endroits, donc repliées. Ouvrez pour en choisir une où entrer
drill-calls-2 = Elle appelle
drill-library-functions-or-code = { $outside ->
    [one] { $outside } autre appel va
   *[other] { $outside } autres appels vont
} vers des fonctions de bibliothèque ou du code hors de ce projet, non dessinés.
drill-who-calls = Qui l'appelle
drill-nobody-found-calling = Personne ne l'appelle
drill-what-calls = Ce qu'elle appelle
drill-calls-no-function-in = Elle n'appelle aucune fonction de ce projet
drill-uses = Utilise { $name }
drill-enter-interface-see-functions = Entrer dans l'interface { $name } pour voir les fonctions qui l'utilisent
drill-function-has-no-recorded = Cette fonction n'a aucun appel enregistré ; seul son code est visible.
drill-code-only-no-calls = Code seulement, sans appels
drill-called-from-calls-worked = Appelée depuis { $callerCount ->
    [one] { $callerCount } endroit
   *[other] { $callerCount } endroits
} · appelle { $calleeCount } · déduit du code
drill-tests = Tests · { $count }
drill-folded-open-pick-one = { $count ->
    [one] { $count } test
   *[other] { $count } tests
} ({ $verb }), replié. Ouvrez pour en choisir un où entrer
drill-or = {" "}ou{" "}
drill-maybe = Peut-être { $names }
drill-function-may-be-code = La fonction ({ $verb }) est peut-être { $names } ; le code en a plusieurs de ce nom, choisissez-en une où entrer
drill-more-not-drawn-2 = { $more } de plus non dessinées.
drill-brief-more = { $more } de plus
drill-evidence = Indices d’appel · { $count }
drill-unverified = Correspondances non vérifiées exclues · { $count }
drill-rust-module = Le chemin du module mène à cette définition. L’appel a été ajouté.
drill-rust-macro = Ce nom désigne ici une macro. L’appel à la fonction reste à confirmer.
drill-rust-method = Il s’agit d’une méthode d’objet. Une fonction indépendante du même nom peut être sans rapport.
drill-cross-language = Les langages diffèrent. Aucun lien entre eux n’a pu être confirmé.
drill-call-site = Voir le site d’appel
drill-definition = Voir la définition
drill-brief-outside-calls = { $outside ->
    [one] { $outside } appel à une bibliothèque ou à du code externe
   *[other] { $outside } appels à des bibliothèques ou à du code externe
    }
drill-more = {" "}et { $count } de plus

## Dispatch review
review-back-do = Retour à la liste à faire
review-dispatch-review-sheet = Feuille de relecture de la répartition
review-branch = { $count ->
    [one] { $count } élément à faire
   *[other] { $count } éléments à faire
} · { $count2 ->
    [one] { $count2 } rôle
   *[other] { $count2 } rôles
} · branche { $branch }
review-checking-permissions-on-computer = Vérification des autorisations sur cet ordinateur…
review-check-again = Vérifier à nouveau
review-confirm-create-tasks = Confirmer et créer les tâches
review-limits-for-each-round = Limites de chaque tour
review-what-happens-at-limit = Que se passe-t-il à une limite ?
review-when-one-reached-round = Quand l'une est atteinte, le tour s'arrête et revient vers vous : donner un autre tour, le valider tel quel, ou arrêter. Laissez vide pour aucune limite. Chaque agent compte actions et minutes.
review-deal-with-first = { $count ->
    [one] { $count } problème
   *[other] { $count } problèmes
} à régler d'abord
review-checking-permissions-on-computer-2 = Vérification des autorisations sur cet ordinateur
review-step-sends-no-model = Cette étape n'envoie aucune requête de modèle.
review-permission-check-passed-on = Vérification des autorisations réussie sur cet ordinateur
review-freezing-only-creates-separate = Figer ne crée que des worktrees séparés et ne démarre aucun modèle. Vous lancez vous-même l'implémentation et la validation dans Tâches.
review-scope-complete = Le périmètre est complet
review-checking-permissions-on-computer-3 = Vérification des autorisations sur cet ordinateur ensuite ; cette étape n'envoie aucune requête de modèle.
review-items-picked = Éléments choisis
review-agent-can-t-implement = Cet agent ne peut pas implémenter
review-how-review-works = Fonctionnement de la validation
review-implementing-agent = Agent qui implémente
review-how-s-reviewed = Mode de validation
review-review-model = Modèle de validation
review-review-effort = Effort de validation
review-who-reviews = Qui valide
review-you = Vous
review-reviewing-role = { $name } : rôle qui valide
review-choose-or-type-model = Choisir ou saisir un modèle
review-order = Séquence
review-what-s-sent = Ce qui est envoyé
review-role-may-change-only = Ce rôle ne peut modifier que les fichiers cochés ; en sortir est arrêté par les lignes rouges.
review-no-files-pick-go = Aucun fichier à choisir. Retournez à la liste à faire et ajoutez les fichiers que cet élément peut modifier.
review-no-required-tests-add = Aucun test obligatoire. Ajoutez-en ici si besoin ; les commandes se règlent dans Tâches.
review-test-name-for-example = Nom du test, par exemple billing-check
review-add-required-test = { $name } : ajouter un test obligatoire
review-only-one-role-so = Un seul rôle, donc aucun ordre à régler.
review-once-ticked-role-starts = Une fois coché, ce rôle ne démarre qu'après la livraison de ce rôle-là.
review-implementation = Implémentation · { $provider } · { $model }
review-at-start-gets-work = Au départ, il reçoit : le travail à faire, les fichiers qu'il peut modifier, son rôle, les étapes et la note de livraison de la phase précédente. Il ne modifie qu'à l'intérieur du worktree propre à cette tâche.
review-see-implementation-prompt-will = Voir le prompt d'implémentation qui sera figé
review-copy-prompt = Copier le prompt
review-prompt-copied = Prompt copié
review-review-by-hand = Validation · à la main
review-you-look-at-delivery = Vous regardez la note de livraison, les modifications et les résultats des tests obligatoires sur cet ordinateur. Rien ne part vers un modèle.
review-review = Validation · { $provider } · { $reviewModel }
review-at-review-gets-phase = À la validation, il reçoit : l'objectif de la phase, les étapes, le code, la note de livraison et les résultats des tests obligatoires.
review-looks-at-code-directly = Regarde le code directement : Codex lit le code actuel ; avant son démarrage, le service d'arrière-plan a confirmé qu'il ne peut rien modifier.
review-sees-only-what-s = Ne voit que ce qui est envoyé : aussi l'objectif métier, les fichiers qu'il peut modifier et les modifications réelles (y compris celles de carte choisies) ; il ne peut pas ouvrir le dossier du code.

## Map entry
entry-repository-already-has-map = Ce dépôt a déjà une carte ; elle est ouverte.
entry-read-code-draft-map = Lire le code et ébaucher une carte
entry-open-map = Ouvrir la carte
entry-make-map-for-repository = Faire une carte du dépôt
entry-repository-reads-code-only = Dépôt : { $repo }. Lit seulement le code et n'appelle aucun modèle ; la carte est gardée dans le dossier de données d'Coevon et rien n'est écrit dans le dépôt.
entry-another-dialog-still-open = Une autre boîte de dialogue est encore ouverte ; fermez-la, puis faites la carte.
entry-text = { $names }…
entry-something-unexpected-happened-didn = Un imprévu s'est produit et cela n'a pas abouti. La raison est dans le journal.
entry-background-service-isn-t = Le service d'arrière-plan n'est pas connecté, aucune carte ne peut être faite pour l'instant. Réessayez une fois reconnecté.
entry-stopped-no-map-was = Arrêté ; aucune carte n'a été faite.
entry-stopping = Arrêt en cours…
entry-stopped-word = Arrêté
entry-read-again = Réessayer
entry-stage-now = { $stage } · { $time }
entry-stage-listing = Inventaire des fichiers
entry-stage-reading = Lecture du code
entry-stage-unreadable = Recherche du fichier illisible
entry-stage-relating = Rassemblement des fonctions et des appels
entry-stage-drafting = Ébauche de la carte
entry-stage-checking = Vérification de la carte
entry-stage-unreadable-why = Le lecteur de code a échoué sur un fichier ; recherche de celui-ci. Il sera ensuite laissé de côté, et d'emblée la prochaine fois.
entry-background-service-disconnected-map = Le service d'arrière-plan s'est déconnecté et la carte n'a pas été faite. Réessayez une fois reconnecté.
entry-map-wasn-t-made = La carte n'a pas été faite.
entry-map-wasn-t-made-2 = La carte n'a pas été faite ; la raison est dans les messages.
entry-map-was-made-but = La carte a été faite mais n'a pas pu être ouverte. Vous pouvez l'ouvrir depuis Ouvrir la carte.
entry-keep-in-background = Continuer en arrière-plan
entry-can-keep-working = Vous pouvez fermer cette boîte et continuer à travailler. Quand la carte sera prête, un message en haut de la fenêtre permettra de l’ouvrir. Le projet affiché restera à l’écran.
entry-drafting-pill = Ébauche en cours
entry-show-progress = Afficher la progression
entry-draft-ready-pill = La carte est prête
entry-draft-empty-what = { $name } · Aucune fonction à représenter. La carte ne contient pas encore d’étapes.
entry-draft-failed-pill = Échec de la création
entry-draft-ready-announce = La carte de { $name } est prête. Vous pouvez l’ouvrir en haut de la fenêtre.
entry-drafting-what = { $name } · { $stage }
entry-draft-ready-what = { $name } · { $stages ->
    [one] { $stages } section
   *[other] { $stages } sections
}, { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}
entry-from-map-you-can = {" "}; parmi les fichiers source propres au projet, la carte en atteint { $covered } sur { $files }
entry-draft-made-was-worked = Ébauche faite : { $stages ->
    [one] { $stages } section
   *[other] { $stages } sections
}, { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}{ $share }. Elle est déduite du code et personne ne l'a encore relue.
entry-no-function-in-code = Aucune fonction du code n'a pu être dessinée dans la carte.
entry-map-with-no-steps = { $why } Une carte sans étapes a été faite ; un agent peut la dessiner.
entry-not-made-reason-in = Non fait. La raison est dans les messages en bas de la fenêtre.
entry-didn-t-succeed = Échec
entry-text-2 = { $name }  { $word }
entry-draw-architecture-map-was = « Dessiner la carte d'architecture » a été ajouté à la liste à faire.
entry-have-agent-draw-map = Faire dessiner la carte par un agent
entry-map-has-no-steps = Cette carte n'a pas encore d'étapes
entry-draft-from-code-or-agent = Vous pouvez ébaucher la carte depuis le code sans modèle, en général en moins d'une minute (quelques minutes pour un grand projet), ou demander à un agent de la dessiner.
entry-draft-from-code = Ébaucher depuis le code
entry-agent-reads-code-architecture = Un agent lit le code à la manière de la carte d'architecture et dessine les sections, étapes et interfaces. Une fois fini, cela revient comme une mise à jour de la carte à relire ; elle prend effet après votre relecture.
entry-map-drawing-work-in = Le dessin de la carte est dans la liste à faire
entry-once-you-review-dispatch = Une fois relu et réparti par vous, un agent commence à dessiner. Une fois fini, cela revient comme une mise à jour de la carte à relire, et les sections et étapes s'affichent ici.
entry-map-being-drawn = La carte est en cours de dessin
entry-once-agent-finishes-you = Une fois qu'un agent a fini et que vous avez relu, les sections et étapes s'affichent ici.
entry-see-progress = Voir l'avancement
entry-background-service-isn-t-2 = Le service d'arrière-plan n'est pas connecté, rien ne peut être réparti pour l'instant. Réessayez une fois reconnecté.
entry-nothing-fix-yet-have = Rien à corriger pour l'instant. Faites d'abord dessiner la carte par un agent.
entry-map-drawing-work-already = Le dessin de la carte est déjà en cours ; voir l'avancement
entry-map-fixing-work-already = La correction de la carte est déjà en cours ; voir l'avancement
entry-have-agent-fix-map = Faire corriger la carte par un agent
entry-update-map-was-added = « Mettre à jour la carte » a été ajouté à la liste à faire ; il ne modifie que les étapes qui ne correspondent pas au code.
entry-more =
    {""}
    …et { $shown } de plus
entry-see-which-ones = Voir lesquels
entry-match-code = { $count ->
    [one] { $count } endroit de la carte ne correspond pas
   *[other] { $count } endroits de la carte ne correspondent pas
} au code
entry-usually-function-was-renamed = En général, une fonction a été renommée, déplacée dans un autre fichier ou supprimée. Faites modifier seulement ces étapes par un agent ; une fois fini, cela revient comme une mise à jour de la carte à relire.

## Sample project
sample-sample-project-click-try = C'est un projet d'exemple ; cliquez et essayez tout ce que vous voulez. Il se rouvre tel quel la prochaine fois.
sample-sample-project-couldn-t = Le projet d'exemple n'a pas pu être ouvert : { $message }

## Activity
activity-can-t-read-task = Impossible de lire la carte de la tâche : { $message }
activity-window-has-closed-open = Cette fenêtre a été fermée ; rouvrez-la.
activity-changed-functions-not-on = Fonctions modifiées hors de la carte
activity-no-changed-functions-are = Aucune fonction modifiée hors de la carte pour l'instant.
activity-put-each-function-into = Placez chaque fonction dans une étape, ou dites qu'elle n'appartient à aucune. Le résultat est écrit dans la carte de la tâche et fusionné avec la livraison.
activity-no-open-questions-map = Aucune question ouverte, proposition de carte ni fonction à placer.
activity-task-s-own-map = La carte propre à cette tâche
activity-current-project-s-map = La carte du projet actuel
activity-checking-current-content = Vérification du contenu actuel…
activity-read-only = Lecture seule
activity-waiting-for-your-answer = En attente de votre réponse
activity-asked = { $agent } a demandé · { $join }
activity-write-your-own-answer = Écrire votre propre réponse
activity-waiting-for-approval = En attente d'approbation
activity-reading-map-proposal = Lecture de la carte de la proposition…
activity-for-now-can-only = Pour l'instant, elle peut seulement être vue, pas approuvée.
activity-approved = Approuvée
activity-rejected = Rejetée
activity-state = État { $kind }
activity-s-in-do-list = C'est dans la liste à faire.
activity-add-do-list-again = Remettre dans la liste à faire
activity-choose-where-belongs = Choisir où elle appartient…
activity-belongs-no-step = N'appartient à aucune étape
activity-where-belongs = Où appartient { $code }
activity-confirm = Confirmer
activity-confirm-where-belongs = Confirmer où appartient { $code }
activity-confirm-belongs-no-step = Confirmer qu'elle n'appartient à aucune étape ?
activity-once-confirmed-map-stops = Une fois confirmé, la carte ne demande plus de placer cette fonction.
activity-worth-look = À regarder

## Roles and agents
team-new-dispatches-use-these = Les nouvelles répartitions utilisent d'abord ces réglages. Vous pouvez encore les changer dans la relecture de la répartition ; les tâches déjà figées ne sont pas touchées.
team-restore-default = Rétablir par défaut
team-go-back-map-s = Revenir aux réglages de la carte
team-restore-default-2 = { $name } : rétablir par défaut
team-couldn-t-read-activity = Impossible de lire l'activité : { $message }
team-refresh = Actualiser
team-workspace-has-no-agent = Cet espace de travail n'a pas encore d'activité d'agent.
team-task = Tâche « { $of } »
team-steps = Étapes{"  "}
team-actual-model-can-t = Modèle réel  invérifiable
team-model-agent-reports = Modèle annoncé par l'agent  { $reportedModel }
team-model-configured = Modèle configuré  { $configuredModel }
team-unverified = Non vérifié

## Activity
activity-unknown-source = Source inconnue

## Map updates
mapupdate-copied-order-for-agent = Ordre pour l'agent copié. Quand l'agent rendra ses modifications, elles s'afficheront une à une au-dessus de la carte, et vous déciderez lesquelles garder.
mapupdate-map-update-agent-handed = La mise à jour de carte rendue par l'agent n'a pas passé la vérification
mapupdate-drop = L'écarter
mapupdate-delete-map-update-map = Supprimer cette mise à jour de carte ; la carte reste telle quelle
mapupdate-agent-handed-in-map = L'agent a rendu une mise à jour de carte : { $count ->
    [one] { $count } modification
   *[other] { $count } modifications
}
mapupdate-look-before-deciding-which = Regardez avant de décider lesquelles garder ; ce que vous n'acceptez pas ne touchera pas la carte. Après acceptation, la carte doit encore passer la vérification.
mapupdate-be-accepted = { $count ->
    [one] { $count } ne peut pas être acceptée
   *[other] { $count } ne peuvent pas être acceptées
} : { $refused }
mapupdate-go-through-them = Les passer en revue
mapupdate-accept-all = Tout accepter
mapupdate-accept-every-change = Accepter toutes les modifications
mapupdate-drop-all = Tout écarter
mapupdate-keep-none-them-map = N'en garder aucune ; la carte reste telle quelle
mapupdate-map-update = Mise à jour de la carte
mapupdate-all-map-updates-are = Toutes les mises à jour de la carte sont traitées.
mapupdate-agent-withdrew-map-update = L'agent a retiré cette mise à jour de la carte.
mapupdate-none = (aucun)
mapupdate-before = Avant
mapupdate-after = Après
mapupdate-accept = Accepter
mapupdate-accept-2 = Accepter : { $title }
mapupdate-drop-2 = Écarter
mapupdate-drop-3 = Écarter : { $title }

## Drilling in
drillin-lines = lignes { $int }–{ $int2 }
drillin-line = ligne { $int }
drillin-reply-being-written-ask = Une réponse est en cours de rédaction. Posez votre question sur cette fonction une fois qu'elle est finie ou arrêtée.
drillin-about-function = À propos de la fonction { $str } ({ $str2 } { $lines }) :{" "}
drillin-copied-change-order-for = Ordre de modification pour { $str } copié ; collez-le à votre agent.
drillin-function-isn-t-in = Cette fonction n'est dans aucune étape de la carte, elle ne peut donc pas aller dans la liste à faire ; copiez l'ordre de modification et donnez-le directement à un agent.
drillin-function = Fonction { $str } ({ $str2 } { $lines }) : { $note }
drillin-added-do-list = Ajouté à la liste à faire.
drillin-path-too-long-click = Ce chemin est trop long. Cliquez sur la barre de chemin pour revenir à un niveau antérieur, puis redescendez.
drillin-file-can-t-be = Ce fichier est introuvable ; il a peut-être été déplacé.

## Drafts
draft-aside-tests = Tests
draft-aside-examples = Exemples
draft-aside-others = Code tiers
draft-aside-docs = Documentation
draft-aside-generated = Code généré
draft-aside-build = Scripts de compilation
draft-left-root = (dossier racine du dépôt)
draft-unreadable-root = dossier racine du dépôt
draft-whole-map-marked-as = Toute la carte est marquée comme relue et n'est plus marquée comme ébauche.
draft-stages-marked-as-reviewed = Sections { $join } marquées comme relues.
draft-map-s-steps-reach = Parmi les fichiers source propres au projet, les étapes de la carte en atteignent { $covered } sur { $files } ({ $files2 } %), hors tests, exemples et bibliothèques tierces.{" "}
draft-not-reviewed-yet = { $count ->
    [one] { $count } section
   *[other] { $count } sections
} pas encore relue(s).{" "}
draft-draft-worked-out-from = Ébauche : déduite du code, pas encore relue
draft-open-step-see-its = { $left }{ $reach }Ouvrez une étape pour voir ses fonctions et sa source.
draft-where-doesn-t-reach = Ce qu'elle n'atteint pas
draft-see-which-code-map = Voir le code que la carte n'atteint pas, et ce qui a été laissé hors de la carte comme tests et exemples
draft-have-agent-improve = La faire améliorer par un agent
draft-copy-order-for-your = Copier un ordre pour votre agent : nommer les choses, écrire les descriptions, ajuster les sections ; chaque modification revient vers vous pour relecture
draft-all-reviewed = Tout est relu
draft-mark-whole-map-as = Marquer toute la carte comme relue ; elle n'est plus marquée comme ébauche
draft-about-draft = À propos de l'ébauche
draft-map-s-steps-reach-2 = Les étapes de la carte atteignent tous les fichiers source.
draft-files-calls-don-t = Fichiers que les appels n'atteignent pas
draft-text = { $dir } · { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}
draft-not-listed = { $count ->
    [one] { $count } dossier de plus non listé
   *[other] { $count } dossiers de plus non listés
}.
draft-not-drawn-into-map = Non dessiné dans la carte
draft-text-2 = { $why } : { $files ->
    [one] { $files } fichier
    [many] { $files } fichiers
   *[other] { $files } fichiers
}
draft-draw-them-in-add = Pour les y dessiner, ajoutez des étapes à la carte, ou faites améliorer la carte par un agent.
draft-place = { $name } dans { $top }
draft-inventory = Le calcul repose sur la liste des fichiers sources. Sur les { $indexed } fichiers avec des fonctions, les étapes en indiquent { $anchored } et permettent d’en atteindre { $via } autres par des appels directs.
draft-without-functions = Fichiers sans fonction indexée ({ $count })
draft-unreached-functions = Fichiers avec des fonctions hors des chemins d’appel ({ $count })
draft-reach-counts = Le pourcentage indique quelle part des fichiers source propres au projet qui définissent des fonctions est accessible depuis les étapes de la carte. Les tests, exemples, bibliothèques tierces, documents, fichiers générés, scripts de compilation et fichiers illisibles sont exclus.
draft-unreadable-in = { $top } · { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
draft-unreadable = { $count ->
    [one] { $count } fichier illisible a été ignoré et exclu du calcul
   *[other] { $count } fichiers illisibles ont été ignorés et exclus du calcul
} ({ $where }).{" "}
draft-unreadable-title = Fichiers illisibles
draft-unreadable-why = Le lecteur de code s'arrête sur ces fichiers ; la carte les laisse donc de côté pour l'instant. Les fichiers eux-mêmes n'ont pas été modifiés.

## Background service
hostui-draft-still-running = L’ébauche de la carte de { $name } est en cours
hostui-closing-stops-draft = Fermer la fenêtre arrête la création. La carte inachevée ne sera pas enregistrée.
hostui-copied = Copié
hostui-checked = Vérifié { $fromUnixTimeMilliseconds }
hostui-not-checked-yet = Pas encore vérifié
hostui-click-check-again = Cliquez pour vérifier à nouveau
hostui-check-again = { $text }, vérifier à nouveau
hostui-can-t-watch-agent = Impossible de suivre l'activité des agents ; elle s'actualise quand même quand vous revenez à la fenêtre : { $message }
hostui-added-do-list-in = Ajouté à la liste à faire ({ $host ->
    [one] { $host } élément
   *[other] { $host } éléments
} en tout).
hostui-reply-being-written-ask = Une réponse est en cours de rédaction. Posez une question sur la sélection ou soumettez un besoin une fois qu'elle est finie ou arrêtée.
hostui-nothing-waiting-for-you = Rien ne vous attend
hostui-when-something-needs-your = Quand quelque chose demande votre décision, cela s'affiche ici.
hostui-still-running = { $count ->
    [one] { $count } tâche est encore en cours
   *[other] { $count } tâches sont encore en cours
}
hostui-reply-still-being-written = Une réponse est encore en cours de rédaction
hostui-close-anyway = { $what } ; fermer quand même ?
hostui-closing-stops-agents-first = La fermeture arrête d'abord les agents. Les fichiers des tâches et les modifications faites sont conservés ; vous pourrez commencer un nouveau tour plus tard pour continuer.
hostui-stop-close = Arrêter et fermer

## Flow
flow-requirement = { $id } { $title }, besoin : { $reqText }
flow-text = { $count ->
    [one] { $count } question
   *[other] { $count } questions
}
flow-tests-expired-code-changed = Tests expirés : le code a changé, les anciens résultats ne comptent donc pas comme réussis
flow-tests-failed-some-bound = Tests échoués : des tests liés ont échoué ou fini en erreur
flow-tests-passed-all-bound = Tests réussis : tous les tests liés passent sur le code actuel
flow-parallel = Parallèle
flow-hands-out = Rend { $handoff }
flow-off-main-path = {" "}(hors du chemin principal)

## Selection
selection-ask-about-selection-read = Poser une question sur la sélection ; lecture seule, aucune tâche n'est créée
selection-raise-requirement = Soumettre un besoin
selection-raise-requirement-about-selection = Soumettre un besoin sur la sélection ; l'agent revient avec un plan que vous pouvez répartir
selection-add-do-list-ctrl = Ajouter à la liste à faire (Ctrl+Entrée)
selection-copy-change-order-ctrl = Copier l'ordre de modification (Ctrl+C)
selection-clear-selection = Effacer la sélection
selection-actions-on-selection = Actions sur la sélection
selection-trace = Suivre { $text }

## Activity strip
strip-task-activity = Activité des tâches
strip-background-service-disconnected = Le service d'arrière-plan s'est déconnecté
strip-reconnect = Se reconnecter
strip-reconnect-then-check-tasks = Se reconnecter, puis vérifier l'état des tâches
strip-stop-keep = Arrêter et garder
strip-stop-round-changes-so = Arrêter ce tour ; les modifications faites sont conservées
strip-running = { $count ->
    [one] { $count } tâche en cours
   *[other] { $count } tâches en cours
}
strip-waiting-for-you = { $count ->
    [one] { $count } tâche vous attend
   *[other] { $count } tâches vous attendent
}
strip-switch-task = { $text }, changer de tâche

## Engine
engine-installation-incomplete-archmap-exe = L'installation est incomplète : coevon.exe est absent. Réinstallez.
engine-reading-map-failed-engine = La lecture de la carte a échoué : le moteur n'a rien renvoyé.
engine-map-data-can-t = Les données de la carte sont illisibles : { $message }
engine-map-switched = La carte a été changée ; rouvrez-la.
engine-unknown-map-edit = Modification de carte inconnue
engine-open-map-workspace-question = Ouvrez d'abord la carte de l'espace de travail de la question.
engine-open-map-workspace-proposal = Ouvrez d'abord la carte de l'espace de travail de la proposition.
engine-map-file-not-found = Fichier de carte introuvable : { $mapPath }
engine-map-engine-can-t = Le moteur de carte ne peut pas démarrer.
engine-map-operation-failed-exit = L'opération sur la carte a échoué (code de sortie { $exitCode })

## Background service link
host-installation-incomplete-archmap-host = L'installation est incomplète : coevon-host.exe est absent. Réinstallez.
host-background-service-can-t = Le service d'arrière-plan ne peut pas démarrer. Fermez la fenêtre et rouvrez-la ; si cela ne suffit pas, réinstallez.
host-background-service-isn-t = Le service d'arrière-plan ne répond pas. Fermez la fenêtre et rouvrez-la.
host-window-background-service-are = La fenêtre et le service d'arrière-plan ne sont pas de la même version. Réinstallez.
host-background-service-quit-as = Le service d'arrière-plan s'est arrêté dès son démarrage. Fermez la fenêtre et rouvrez-la ; si cela ne suffit pas, réinstallez.
host-background-service-disconnected-s = Le service d'arrière-plan s'est déconnecté ; on ne sait pas si cette étape est passée. Reconnectez-vous, puis vérifiez l'état de la tâche.
host-background-service-quit = Le service d'arrière-plan s'est arrêté : { $detail }
host-background-service-quit-2 = Le service d'arrière-plan s'est arrêté.
host-background-service-isn-t-2 = Le service d'arrière-plan n'est pas connecté ; reconnectez-vous.
host-background-service-disconnected-so = Le service d'arrière-plan s'est déconnecté, cette étape n'a donc pas été envoyée. Reconnectez-vous et réessayez.

## Changes view
diff-previous-page-changes = Page de modifications précédente
diff-next-page-changes = Page de modifications suivante
diff-only-first-48-kib = Seuls les 48 Kio premiers de modifications sont affichés. Voyez tout dans VS Code.
diff-from-line = À partir de la ligne { $value }
diff-new-file = {" "}(nouveau fichier)
diff-deleted = {" "}(supprimé)
diff-was = {" "}(anciennement { $line })
diff-binary-file-content-not = Fichier binaire, contenu non affiché

## Rich text
markdown-long-so-only-first = C'est long, seules les { $maxLines } premières lignes sont affichées. Copiez l'original pour tout voir.
markdown-image-not-loaded = [Image : { $alt }, non chargée]
markdown-text = { $text } ({ $target })
markdown-open-link-in-browser = Ouvrir ce lien dans le navigateur ?
markdown-copy-code = Copier le code
markdown-code-copied = Code copié

## Waiting for you
decisions-task = Tâche
decisions-agent-question = Question d'agent
decisions-map-proposal = Proposition de carte
decisions-plan = Plan
decisions-limit-reached = Limite atteinte
decisions-deal-with = À traiter
decisions-involves = Concerne{" "}
decisions-more = {" "}et { $count } de plus

## Tags
tags-pinned = Épinglé
tags-open = Ouvert
tags-closed = Fermé
tags-alt = { $open } (Alt+{ $index })
tags-close = Fermer
tags-open-2 = Ouvrir
tags-unpin = Désépingler { $name }
tags-pin-so-stays-open = Épingler { $name } pour qu'il reste ouvert quand d'autres onglets s'ouvrent

## Notifications
notify-waiting-for-you-new = En attente de vous : { $count } nouveaux, { $count2 } en tout
notify-waiting-for-you = En attente de vous : { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
notify-waiting-for-you-nothing = En attente de vous : rien
notify-something-new-waiting-for = Du nouveau attend votre décision ({ $count } en tout)
notify-new-things-are-waiting = { $count } nouvelles choses attendent votre décision ({ $count2 } en tout)
notify-open-archmap-see = Ouvrez Coevon pour le voir

## Tips
tips-click-step-try = Cliquez sur une étape pour essayer
tips-right-pane-says-what = Le panneau de droite dit ce qu'elle fait, où est son code et ce que sa modification atteindrait.
tips-once-selected = Après la sélection
tips-you-can-ask-what = Vous pouvez demander à quoi sert l'élément sélectionné ou soumettre un besoin métier à son sujet.

## App
app-something-went-wrong-in = Un problème est survenu dans la fenêtre ; les tâches ne sont pas touchées. La raison est dans le journal et vous pouvez continuer ; si cela se répète, redémarrez Coevon

## Pane splitter
splitter-resize-right-pane = Redimensionner le panneau de droite

## Rich text
markdown-no-description = sans description

## Words named in XAML
pane-chat = Discussion et plans
pane-close = Fermer le panneau de droite
pane-close-tip = Fermer le panneau de droite (Ctrl+I)
zoom-out = Zoom arrière
zoom-out-tip = Zoom arrière (-)
zoom-fit-tip = Ajuster à la fenêtre (0)
zoom-in = Zoom avant
zoom-in-tip = Zoom avant (+)
flow-answer-tip = Ouvrir pour répondre
flow-changed-tip = Cette étape a des modifications non commitées dans l'espace de travail
modules-tab = Modules
modules-kind-environment-variable = Variables d’environnement
modules-kind-external-http = HTTP externe
modules-kind-external-address = Adresses externes
modules-kind-external-service = Services externes
modules-kind-http-client = Clients HTTP
modules-kind-public-interface = Interfaces externes
modules-kind-http-service = Services HTTP
modules-kind-database = Bases de données
modules-kind-database-table = Tables de base de données
modules-kind-data = Données
modules-kind-peripheral = Périphériques
modules-kind-host-extension = Points d’extension de l’hôte
modules-kind-mcp = Serveurs MCP
modules-kind-cli = Points d’entrée de la CLI
modules-kind-script = Scripts
modules-kind-workflow = Processus de développement
modules-kind-plugin-entry = Points d’entrée des extensions
modules-kind-device-tree = Nœuds de l’arbre des périphériques
modules-kind-service = Services
modules-kind-process = Processus
modules-kind-background = Contextes d’arrière-plan
modules-kind-extension-context = Contextes d’extension
modules-kind-content-script = Scripts de contenu
modules-kind-extension-page = Pages d’extension
modules-kind-browser-api = API du navigateur
modules-kind-host-api = API de l’hôte
modules-kind-site-access = Accès aux sites
modules-kind-command = Commandes
modules-kind-extension-host = Hôtes d’extensions
modules-kind-view = Vues
modules-kind-custom-editor = Éditeurs personnalisés
modules-kind-settings = Paramètres
modules-kind-config = Configuration
modules-kind-language = Langues
modules-kind-shortcut = Raccourcis clavier
modules-kind-plugin-class = Classes principales des extensions
modules-kind-main-thread = Thread principal
modules-kind-ui = Interface utilisateur
modules-kind-agent-extension = Extensions d’agents
modules-kind-slash-command = Commandes obliques
modules-kind-subagent = Sous-agents
modules-kind-hook = Crochets
modules-kind-clock = Horloges
modules-kind-system = Système
modules-kind-interrupt-controller = Contrôleurs d’interruptions
modules-kind-serial = Ports série
modules-kind-flash = Mémoire flash externe
modules-kind-storage = Stockage
modules-kind-timer = Minuteries
modules-kind-ethernet = Ethernet
modules-kind-memory-card = Cartes mémoire
modules-kind-external-memory = Mémoire externe
modules-kind-audio = Audio
modules-kind-display = Affichage
modules-kind-camera = Caméras
modules-kind-watchdog = Chiens de garde
modules-kind-rtc = Horloges temps réel
modules-kind-compute = Unités de calcul
modules-kind-middleware = Intergiciel
modules-kind-debug-timebase = Débogage et base de temps
modules-pins-tab = Table des broches
modules-attach-evidence = Rattacher une preuve
modules-attach-evidence-tip = Rattacher un journal, une trace d'appels, une capture série ou CAN au module sélectionné
modules-add-module-tip = Écrire à la main un module d'interface dans la carte
modules-evidence-tip = Sélectionnez un module pour voir ses preuves ci-dessous et dans le panneau des propriétés
modules-pin = Broche
modules-signal = Signal
modules-mode = Mode
modules-module = Module
modules-none-yet = Pas encore de modules d'interface
modules-none-said = Les périphériques, services extérieurs et bases de données que le programme touche sont listés ici. Vous pouvez d'abord en ajouter un à la main.

## How a step relates to a module (the map's own words)
how-receive = reçoit
how-read = lit
how-write = écrit
how-configure = configure
how-use = utilise
how-interrupt = interruption

## Next steps
guide-stopping-waiting-for-wrap = Arrêt ; en attente de la fin
guide-wait-for-finish-you = Attendez la fin ; vous pouvez l'arrêter si besoin
guide-wait-for-step-finish = Attendez la fin de cette étape
guide-activity-log-follows-every = Le journal d'activité suit chaque action. La tâche ne peut pas être modifiée pendant l'exécution.
guide-first-check-run-didn = Vérifiez d'abord l'exécution qui ne s'est pas terminée normalement
guide-program-running-has-quit = Le programme qui l'exécutait s'est arrêté, le worktree peut donc contenir du travail à moitié fait. Une fois vérifié, décidez s'il faut commencer un nouveau tour.
guide-you-can-start = Vous pouvez démarrer { $after }
guide-once-started-agent-can = L’IA travaille sur une copie. Les modifications non autorisées bloquent l’intégration. Vous pouvez l’arrêter sans perdre le travail.
guide-next-start = Ensuite : démarrer { $after }
guide-choose-phase-then-start = Choisissez cette phase, puis démarrez l'implémentation.
guide-review = Valider { $after }
guide-look-at-red-lines = Regardez d'abord les lignes rouges, la note de livraison et les modifications, puis validez.
guide-next-review = Ensuite : valider { $after }
guide-choose-phase-then-review = Choisissez cette phase, puis validez.
guide-write-reason-start-new = Écrire la raison et commencer un nouveau tour
guide-after-stopping-round-can = Après l'arrêt, le tour ne peut pas reprendre là où il en était ; les modifications du worktree sont conservées.
guide-see-why-was-sent = Voir pourquoi c'est renvoyé et commencer un nouveau tour
guide-review-evidence-says-what = Les preuves de validation disent ce qui n'a pas passé. Dites ce qu'il faut changer, puis commencez un nouveau tour.
guide-review-what-will-be = Relire ce qui sera fusionné
guide-every-phase-passed-review = Toutes les phases ont réussi la validation. Avant la fusion, le reçu est vérifié à nouveau ; aucun commit n'est créé avant votre confirmation.
guide-nothing-committed-target-branch = Aucun commit n'est créé et la branche cible ne change pas avant votre confirmation.
guide-deal-with-reason-then = Traiter la raison, puis relire de nouveau
guide-not-merged-into-target = Pas encore fusionné dans la branche cible. Une fois les raisons ci-dessous traitées, vous pouvez relire et confirmer le même contenu.
guide-see-what-was-found = Voir ce qui a été trouvé anormal après la fusion
guide-code-already-on-target = Le code est déjà sur la branche cible. Voyez la raison et traitez-la rapidement.
guide-nothing-for-you-do = Rien à faire pour vous
guide-revert-has-been-checked = L'annulation a été vérifiée ; vous pouvez la revoir dans le journal d'activité.
guide-records-evidence-are-kept = Les enregistrements et les preuves sont conservés ; vous pouvez les revoir à tout moment.

## Activity log
tl-service = Service
tl-action-background-service-recorded = Une action enregistrée par le service d'arrière-plan
tl-actual-changes-background-service = Les modifications réelles vérifiées par le service d'arrière-plan avec Git
tl-compiler = Compilateur
tl-what-compiler-reported = Ce que le compilateur a rapporté
tl-action-you-confirmed = Une action que vous avez confirmée
tl-agent-says = Selon l'agent
tl-what-agent-said-about = Ce que l'agent a dit de lui-même ; le service d'arrière-plan ne l'a pas vérifié
tl-unnamed-action = Action sans nom
tl-running-command = Exécution d'une commande
tl-ran-command = Commande exécutée
tl-changing-files = Modification de fichiers
tl-calling-tool = Appel d'un outil
tl-called-tool = Outil appelé
tl-used-tool = Outil utilisé
tl-searching-web = Recherche sur le web
tl-searched-web = Recherche web faite
tl-model-working = Le modèle travaille
tl-tool-request-blocked = Requête d'outil bloquée
tl-refused = Refusé
tl-succeeded = Réussi
tl-failed-exit-code = Échec · code de sortie { $code }
tl-run-s-usage = Consommation de cette exécution
tl-limit-reached-round-stopped = Limite atteinte ; ce tour s'est arrêté
tl-round-s-phase-limits = Les limites de phase de ce tour ont été mises à jour
tl-dispatch-confirmed-scope-prompts = Répartition confirmée ; périmètre et prompts figés
tl-required-test-command-saved = Commande de test obligatoire enregistrée
tl-implementation-started = Implémentation démarrée
tl-checked-changed = Vérifié : { $files_count ->
    [one] { $files_count } fichier modifié
   *[other] { $files_count } fichiers modifiés
}
tl-phase-delivered = Phase livrée
tl-review-done = Validation faite
tl-review-interrupted = Validation interrompue
tl-required-test-started = Test obligatoire démarré
tl-required-test-finished = Test obligatoire terminé
tl-didn-t-pass-exit = Non réussi · code de sortie { $code }
tl-no-result = Aucun résultat
tl-required-test-expired = Test obligatoire expiré
tl-required-test-interrupted = Test obligatoire interrompu
tl-review-results-confirmed = Résultats de validation confirmés
tl-ready-merge = Prêt à fusionner
tl-item = Point { $as_str } : { $as_str2 }
tl-per-item-sign-off = Raisons d'approbation point par point enregistrées
tl-task-stopped-worktree-kept = Tâche arrêtée ; worktree conservé
tl-last-run-didn-t = La dernière exécution ne s'est pas terminée normalement
tl-phase-handed-over = Phase relayée à { $to }
tl-external-tracker-references-updated = Références de suivi externe mises à jour
tl-actual-model = Modèle réel
tl-claimed-steps = Étapes prises en charge
tl-reported-progress = Avancement signalé
tl-asked-question = Question posée
tl-proposed-map-change = Modification de carte proposée
tl-sent-report = Rapport envoyé
tl-checkpoint-recorded = Point de contrôle enregistré
tl-merge-confirmed = Fusion confirmée
tl-reverting-merge-confirmed = Annulation de la fusion confirmée
tl-merge-reverted = Fusion annulée
tl-revert-refused = Annulation refusée
tl-revert-record-not-verified = Enregistrement d'annulation non vérifié
tl-merged-into-target-branch = Fusionné dans la branche cible
tl-merged-check-afterwards-found = Fusionné ; la vérification ensuite a trouvé un problème
tl-needs-attention = À traiter
tl-external-map-updated = Carte externe mise à jour
tl-applied = Appliqué
tl-task-committed-not-merged = Commit de la tâche créé ; pas encore fusionné dans la branche cible
tl-waiting-merge = En attente de fusion
tl-merge-refused = Fusion refusée
tl-s = { $ms },{ $ms2 } s
tl-min-s = { $minutes } min { $ms } s

## Service calls
calls-do-item-has-changed = Cet élément à faire a changé ; vérifiez-le avant de continuer.
calls-map-was-switched-refresh = La carte a été changée ; actualisez l'activité.
calls-map-s-activity-list = La liste d'activité de la carte est incomplète ; actualisez-la.
calls-map-being-made-for = Attendez que l’ébauche en cours se termine ou s’arrête avant d’en commencer une autre.
calls-repository-isn-t-in = Ce dépôt n'est pas dans le groupe de dépôts, ou pas sur cet ordinateur
calls-added-from = { $step } ajoutée depuis { $repo }
calls-changed-how-used = utilisation de { $step } modifiée
calls-repository-isn-t-in-2 = Ce dépôt n'est pas dans le groupe de dépôts, ou pas sur cet ordinateur.
calls-path-too-long-go = Ce chemin est trop long ; revenez à la carte et entrez de nouveau.
calls-record-has-no-source = Cet enregistrement n'a pas d'emplacement source à ouvrir.
calls-only-items-business-plan = Seuls les éléments d'un plan métier peuvent recevoir des fichiers.
calls-dispatch-review-sheet-has = La feuille de relecture de la répartition a été fermée.
calls-role-can-t-be = Ce rôle est introuvable.
calls-role-s-settings-can = Les réglages de ce rôle sont introuvables.
calls-phase-depends-on-isn = La phase dont il dépend n'est pas valide.
calls-enter-test-name = Saisissez le nom du test.
calls-review-sheet-changed-before = La feuille de relecture a changé avant votre confirmation ; vérifiez-la de nouveau.
calls-project-s-roles-are = Les rôles du projet sont enregistrés.
calls-choose-codex-claude-or = Choisissez Codex, Claude ou Gemini.
calls-step-no-longer-on = Cette étape n'est plus sur la carte.
calls-choose-task-first = Choisissez d'abord une tâche.
calls-task-or-round-has = La tâche ou le tour a changé ; vérifiez avant de continuer.
calls-enter-review-reason = Saisissez la raison de validation.
calls-what-will-be-merged = Ce qui sera fusionné a changé ; relisez-le de nouveau.
calls-enter-message = Saisissez le message.
calls-confirm-external-map-s = Confirmez d'abord la mise à jour de la carte externe.

## Chat (service)
hchat-looking-up-client-s = Recherche de la liste des modèles du client…
hchat-model-list-connection-closed = La connexion à la liste des modèles s'est fermée
hchat-model-list = Liste des modèles de { $provider } : { $e }
hchat-model-connection-closed = La connexion au modèle s'est fermée
hchat-plan-can-t-go =
    {""}
    {""}
    Le plan ne peut pas passer à la répartition : { $e }
hchat-file-must-be-inside = Un @fichier doit se trouver dans le projet.
hchat-file-can-t-be = Le fichier est introuvable ou illisible.
hchat-project-folder-can-t = Le dossier du projet est illisible.
hchat-file-isn-t-in = Le fichier n'est pas dans le projet.
hchat-no-permission-read = Pas d'autorisation de le lire.
hchat-attachment-s-size-can = La taille de la pièce jointe est illisible.
hchat-attachment-bytes-over-64 = La pièce jointe fait { $size } octets, au-delà de la limite de 64 Kio.
hchat-attachment-must-be-utf = Une pièce jointe doit être du texte UTF-8 de 64 Kio au plus.
hchat-conversation-already-running = Une conversation est déjà en cours.
hchat-open-map = Ouvrir une carte
hchat-enter-question-actual-model = Saisissez la question et l'identifiant réel du modèle.
hchat-unknown-agent = Agent inconnu
hchat-version-plan-doesn-t = Cette version du plan n'existe pas.
hchat-there-s-newer-version = Il existe une version plus récente du plan ; donnez votre avis sur celle-là.
hchat-there-s-newer-version-2 = Il existe une version plus récente du plan ; utilisez celle-là.
hchat-version-has-no-business = Cette version n'a pas de plan métier.
hchat-plan-has-no-such = Le plan ne contient pas cet élément.
hchat-plan-s-record-has = L'enregistrement du plan a changé ; retirez l'ancien élément de la liste à faire et ajoutez-le de nouveau.
hchat-linked-existing-do-item = Lié à l'élément existant de la liste à faire · { $title }
hchat-already-in-do-list = « { $title } » est déjà dans la liste à faire.
hchat-added-do-list = Ajouté à la liste à faire · { $step }
hchat-for-business-plan-add = Pour un plan métier, ajoutez chaque élément à la liste à faire depuis Découpage technique.
hchat-round-was-question-there = Ce tour était une question ; il n'y a pas de plan à mettre dans la liste à faire.
hchat-plan-isn-t-tied = Ce plan n'est lié à aucune étape. Ajoutez des étapes au contexte et refaites-le.
hchat-plan-in-do-list = Le plan est dans la liste à faire.
hchat-plan-in-do-list-2 = Le plan est dans la liste à faire ; les ordres de modification que vous aviez écrits sont conservés : { $join }
hchat-chosen-can-t-be = { $status }. Le modèle choisi, { $model }, n'est pas utilisable pour l'instant ; choisissez-en un autre
hchat-claude-s-official-list = La liste officielle de Claude propose { $usable_count ->
    [one] { $usable_count } modèle
   *[other] { $usable_count } modèles
}
hchat-these-can-t-confirm = . Ceux-ci ne peuvent pas confirmer quel modèle a réellement répondu, ils ne sont donc pas encore proposés : { $join }
hchat-returned = { $provider } a renvoyé { $live_count ->
    [one] { $live_count } modèle
   *[other] { $live_count } modèles
}
hchat-read = Lu · { $display } · { $bytes }
hchat-read-2 = Lu · { $display }

## Service views
view-workspace-clean = Espace de travail propre
view-text = { $dirty ->
    [one] { $dirty } modification non commitée
   *[other] { $dirty } modifications non commitées
}
view-nothing-committed-yet = Aucun commit pour l'instant
view-not-on-branch = Pas sur une branche { $hint }
view-not-in-git = Pas dans Git
view-can-t-check-workspace = Impossible de vérifier l'espace de travail
view-checking-workspace = Vérification de l'espace de travail…
view-text-2 = { $text } ({ $detail })
view-text-3 = { $a }, { $b }
view-more = { $a }, { $b } et { $titles_count } autres
view-task = cette tâche
view-text-4 = « { $title } »
view-can-be-checked-once = Vérifiable une fois que chaque phase a passé la validation
view-interrupted = Interrompu
view-expired = Obsolète
view-not-run-yet = Pas encore lancé
view-no-command-set-yet = Aucune commande définie
view-stopped-as-asked-didn = Arrêté à votre demande, pas terminé
view-over-time-limit-stopped = Délai dépassé, arrêté
view-round-command-or-files = Le tour, la commande ou les fichiers ont changé depuis l'exécution ; relancez
view-merged-check-found-problem = Fusionné ; la vérification a trouvé un problème
view-external-map-applied-code = Carte externe appliquée ; la branche de code n'a pas changé
view-merge-refused = Fusion refusée
view-task-committed-not-merged = Commit de la tâche créé ; pas encore fusionné dans la branche cible
view-workspace-integrity = Intégrité de l'espace de travail
view-role-scope = Rôle / périmètre
view-read-only-review = Validation en lecture seule
view-code-locations = Emplacements du code
view-business-review = Validation métier
view-not-verified = Non vérifié
view-not-applicable = Sans objet
view-took = Durée : { $took }

## Activity work
aw-task-folder-missing = Le dossier de la tâche est manquant
aw-task-doesn-t-belong = La tâche n'appartient pas au worktree de ce projet.
aw-map-has-no-file = La carte n'a pas de nom de fichier
aw-task-map-isn-t = La carte de la tâche n'est pas dans le dossier propre à ce projet.
aw-task-s-git-worktree = Le worktree Git ou la branche de la tâche a changé.
aw-changed-files = Fichiers modifiés
aw-places-reached = Endroits atteints
aw-functions-not-confirmed = Fonctions non confirmées
aw-place-not-on-map = Un endroit absent de la carte
aw-code-location-needs-checking = L'emplacement du code est à vérifier
aw-task-has-passed-review = La tâche a passé la validation ; cette page est en lecture seule.
aw-original-task-has-passed = La tâche d'origine a passé la validation ou a été fusionnée ; cette page est en lecture seule.
aw-map-or-task-changed = La carte ou la tâche a changé pendant la lecture ; vérifiez de nouveau.
aw-map-changed-after-was = La carte a changé depuis son affichage ; vérifiez de nouveau.
aw-question-doesn-t-match = La question ne correspond pas à cette vérification
aw-answer-was-written-into = La réponse a été écrite dans l'historique de carte affiché.
aw-proposal-doesn-t-match = La proposition ne correspond pas à cette vérification
aw-proposal-approved-its-differences = La proposition est approuvée et ses différences sont enregistrées.
aw-proposal-rejected = La proposition est rejetée.
aw-changed-functions-can-only = Les fonctions modifiées ne peuvent être placées que dans un worktree de tâche
aw-function-no-longer-waiting = Cette fonction n'attend plus d'être placée ; vérifiez de nouveau.
aw-task-s-content-changed = Le contenu de la tâche a changé ; vérifiez de nouveau.
aw-placed-in-task-map = { $code } placé dans la carte de la tâche
aw-refresh-isn-t-write = Actualiser n'est pas une écriture
aw-older-task-s-content = Le contenu ou l'état de l'ancienne tâche a changé ; vérifiez de nouveau.
aw-check-current-content-first = Vérifiez d'abord le contenu actuel
aw-checking-please-wait = Vérification en cours ; veuillez patienter.
aw-window-has-closed = Cette fenêtre est fermée.
aw-approved-proposal-can-t = Cette proposition approuvée est introuvable ; vérifiez de nouveau.
aw-checking-thread-has-ended = Le fil de vérification s'est arrêté
aw-checking-current-state-failed = { $note } La vérification de l'état actuel a échoué : { $e }
aw-map-change = Modification de la carte

## Task actions
ha-implementing = Implémentation
ha-independent-review-running = Validation indépendante en cours
ha-submitting-your-review = Envoi de votre validation
ha-checking-review-results = Vérification des résultats de la validation
ha-starting-new-round = Démarrage d'un nouveau tour
ha-preparing-merge-review = Préparation de la validation de la fusion
ha-merging = Fusion en cours
ha-preparing-revert-review = Préparation de la validation de l'annulation
ha-reverting-merge = Annulation de la fusion
ha-reading-test-results = Lecture des résultats des tests
ha-saving-test-command = Enregistrement de la commande de test
ha-running-required-tests = Exécution des tests obligatoires
ha-handing-over-next-phase = Passage du relais à la phase suivante
ha-exporting-summary = Export du résumé
ha-updating-external-tracker = Mise à jour du suivi externe
ha-wait-for-current-action = Attendez la fin de l'action en cours
ha-task-has-nothing-running = Rien ne tourne pour cette tâche.
ha-task-doing-another-step = Cette tâche fait une autre étape ; réessayez quand elle aura fini.
ha-reference-material-over-64 = Le document de référence dépasse 64 Kio
ha-external-reference-json-isn = Le JSON de référence externe n'est pas valide : { $e }
ha-test = { $name } : test { $known }
ha-stopped-as-asked = { $name } arrêté à votre demande · { $e }
ha-step-was-interrupted-unexpectedly = Cette étape a été interrompue de façon inattendue ; réessayez.
ha-copied-s-summary-references = Résumé et références de { $name } copiés
ha-added = { $name } : { $count ->
    [one] { $count } référence de suivi externe ajoutée
   *[other] { $count } références de suivi externe ajoutées
}
ha-updated = { $name } mis à jour
ha-reverted-s-merge = Fusion de { $name } annulée
ha-committed-but-not-merged = { $name } : commit créé, mais pas encore fusionné dans la branche cible · { $reason }
ha-s-external-map-updated = La carte externe de { $name } est à jour ; { $if }. L'original est sauvegardé dans le dossier de la tâche
ha-code-merged-into-target = le code est fusionné dans la branche cible
ha-target-branch-didn-t = la branche cible n'a pas changé
ha-merged-into-target-branch = { $name } est fusionné dans la branche cible
ha-merged-into-target-branch-2 = { $name } est fusionné dans la branche cible · { $reason }

## Task view
tv-task-s-worktree-moved = Le worktree de la tâche a été déplacé ; actualisez les tâches avant de l'ouvrir.
tv-worktree-can-t-be = Ce worktree ne peut pas être ouvert dans VS Code.
tv-worktree-path-can-t = { $id } : le chemin du worktree ne peut pas être vérifié
tv-git-baseline-isn-t = { $id } : la base Git n'est pas valide
tv-external-map-applied = Carte externe appliquée
tv-review-passed = Validation réussie
tv-delivered-waiting-for-review = Livré, en attente de validation
tv-run-didn-t-finish = Une exécution n'a pas abouti ; à vérifier
tv-assigned = Répartie
tv-committed-waiting-merge = Commit créé, en attente de fusion
tv-review-confirmed-waiting-merge = Validation confirmée, en attente de fusion
tv-waiting-for-review-be = En attente de confirmation de la validation
tv-waiting-run = En attente d'exécution
tv-some-phases-delivered = Certaines phases livrées
tv-red-line-checking-thread = Le fil de vérification des lignes rouges s'est arrêté
tv-phase-has-no-delivery = Cette phase n'a pas de livraison
tv-past-delivery-has-no = Cette ancienne livraison n'a pas d'enregistrement des modifications de la phase
tv-changes-when-phase-delivered =
    Les modifications au moment de la livraison de cette phase
    { $body }
tv-every-change-since-dispatch =
    Toutes les modifications depuis la répartition
    { $from_utf8_lossy }
tv-candidate-changes-external-map =
    {""}
    Modifications candidates de la carte externe
    {""}
tv-worktree-changed-while-reading = Le worktree a changé pendant la lecture ; regardez de nouveau les modifications.

## Task actions
ha-code-merged = le code est fusionné dans la branche cible
ha-target-unchanged = la branche cible n'a pas changé

## Chat (service)

## Assembly (service)
asm-new-project-s-map = La carte du nouveau projet est illisible : { $e }
asm-new-project-s-map-2 = La carte du nouveau projet n'a pas le bon format : { $e }
asm-map-has-be-in = La carte doit se trouver dans un dossier
asm-new-project-s-folder = Le dossier du nouveau projet ne peut pas être créé : { $e }
asm-folder-already-has-map = Ce dossier a déjà une carte. Pour y ajouter des modules, ouvrez-le simplement.
asm-new-project = Nouveau projet
asm-new-project-put-together = Un nouveau projet assemblé à partir de modules existants. Chaque étape indique de quel dépôt elle vient et comment elle est utilisée ; une fois son code intégré, elle est en place.
asm-has-no-map-yet = { $source } n'a pas encore de carte. Ouvrez-le et dessinez-en une d'abord.
asm-s-map-has-no = La carte de { $source } n'a pas de { $step }
asm-there-s-no-assembly = Aucune modification d'assemblage à annuler ou à rétablir.
asm-map-couldn-t-be = La carte n'a pas pu être réécrite : { $e }
asm-step-other-steps-in = Cette étape est en { $iter }, et les autres étapes du nouveau projet sont en { $iter2 } : des langages différents. Choisissez « Référence seulement », ou reliez-les par une interface.
asm-new-project-s-map-3 = La carte du nouveau projet n'est pas dans un dossier docs.
asm-repository-has-no-map = Ce dépôt n'a pas encore de carte.
asm-code-reading-thread-ended = Le fil de lecture du code s'est arrêté de façon inattendue
asm-assembly-order-thread-ended = Le fil de l'ordre d'assemblage s'est arrêté de façon inattendue
asm-new-project-s-map-4 = La carte du nouveau projet n'a encore aucune étape ajoutée depuis d'autres dépôts.
asm-source-isn-t-in = La source { $name } n'est pas dans le groupe de dépôts ; ajoutez-la d'abord.
asm-has-no-map = { $name } n'a pas de carte

## Project maps
pmaps-interface-modules-couldn-t = Les modules d'interface n'ont pas pu être lus dans les réglages du projet ; l'agent les ajoutera en dessinant la carte
pmaps-choose-repository-folder = Choisissez un dossier de dépôt
pmaps-repository-folder-has-no = Le dossier du dépôt n'a pas de nom
pmaps-repository-already-has-map = Ce dépôt a déjà une carte ; ouvrez-la directement
pmaps-can-t-check-whether = Impossible de savoir si le dépôt a déjà une carte
pmaps-can-t-find-archmap = Le dossier de données d'Coevon est introuvable
pmaps-can-t-read-repository = Le nom du dossier du dépôt est illisible
pmaps-there-s-already-file = Un fichier existe déjà à cet endroit ; choisissez-en un autre
pmaps-map-in-repository = Cette carte est dans le dépôt. L'ébauche depuis le code ne sert qu'aux cartes gardées dans le dossier de données de l'application ; rien n'est écrit dans le dépôt.
pmaps-map-has-steps-now = Cette carte a maintenant des étapes ; elle n'a donc pas été remplacée.
pmaps-choose-where-map-file = Choisissez où placer le fichier de la carte
pmaps-can-t-find-map = Le dossier de la carte est introuvable
pmaps-choose-place-in-archmap = Choisissez un endroit dans le dossier de données d'Coevon, hors du dépôt
pmaps-can-t-find-project = Les préférences du projet sont introuvables
pmaps-place-keeps-project-preferences = Cet endroit contient les préférences du projet ; choisissez-en un autre
pmaps-can-t-make-map = Impossible de créer le dossier de la carte
pmaps-can-t-make-map-2 = Impossible de créer l'ébauche de la carte
pmaps-can-t-write-map = Impossible d'écrire l'ébauche de la carte
pmaps-can-t-save-map = Impossible d'enregistrer l'ébauche de la carte

## Repo group (service)
rgroup-repository-set-map-only = Ce dépôt est réglé sur carte seulement : son code n'est pas lu, il ne peut donc pas être vu ici. Décochez « Carte seulement » dans le groupe de dépôts.
rgroup-system-stale = Le groupe ou une carte a changé pendant la création de la carte du système. Relancez la création.
rgroup-empty-member = Chaque dépôt du groupe doit avoir un nom.
rgroup-changed = Le groupe de dépôts a changé ailleurs. Rouvrez la fenêtre et réessayez.
rgroup-already-here = Ce dépôt est déjà ici ou occupé.
rgroup-repo-group-couldn-t = Le groupe de dépôts n'a pas pu être enregistré : { $e }
rgroup-repo-group-file-couldn = Le fichier du groupe de dépôts n'a pas pu être enregistré : { $e }
rgroup-repo-group-file-can = Ce fichier de groupe de dépôts est illisible : { $e }
rgroup-repository-isn-t-in = Ce dépôt n'est pas dans le groupe de dépôts
rgroup-repository-has-no-git = Ce dépôt n'a pas d'adresse Git enregistrée ; trouvez-la vous-même et ajoutez le dossier.
rgroup-folder-already-has-folder = Cet endroit contient déjà un dossier du même nom ; choisissez-en un autre.
rgroup-doesn-t-look-like = Cela ne ressemble pas à une adresse Git.
rgroup-choose-two-four-steps = Choisissez de deux à quatre étapes à comparer.
rgroup-repository-isn-t-in-2 = Ce dépôt n'est pas dans le groupe de dépôts.
rgroup-isn-t-on-computer = { $name } n'est pas sur cet ordinateur ; clonez-le d'abord.
rgroup-has-no-map-yet = { $name } n'a pas encore de carte.
rgroup-s-map-can-t = La carte de { $name } est illisible.
rgroup-system-map-needs-at = Une carte du système demande au moins deux dépôts avec une carte. Ajoutez d'abord des dépôts au groupe ; ouvrez ceux qui n'ont pas de carte et dessinez-en une.
rgroup-system-map-thread-ended = Le fil de la carte du système s'est arrêté de façon inattendue
rgroup-s-map-can-t-2 = La carte de { $name } est illisible : { $e }
rgroup-s-map-isn-t = La carte de { $name } n'a pas le bon format : { $e }
rgroup-system-map-couldn-t = La carte du système n'a pas pu être enregistrée : { $e }

## Usage
usage-min-s = { $minutes } min { $seconds } s
usage-s = { $seconds } s
usage-took = durée : { $time }
usage-text = { $actions ->
    [one] { $actions } action
   *[other] { $actions } actions
}
usage-text-2 = { $calls ->
    [one] { $calls } appel
   *[other] { $calls } appels
}
usage-tokens-in-from-cache = { $token_count } jetons en entrée ({ $token_count2 } depuis le cache)
usage-tokens-in = { $token_count } jetons en entrée
usage-tokens-from-cache = { $token_count } jetons depuis le cache
usage-tokens-out = { $token_count } jetons en sortie
usage-min = { $minutes } min
usage-h = { $hours } h
usage-h-min = { $hours } h { $minutes } min
usage-about-tokens = environ { $about } jetons

## Source links
srcl-source-file-can-t = Le fichier source { $file } est introuvable
srcl-line-number-too-large = Le numéro de ligne est trop grand
srcl-line-number-outside-current = Le numéro de ligne est hors du fichier actuel.
srcl-setting-defined-in-several = Le réglage est défini à plusieurs endroits, sa ligne source ne peut donc pas être déterminée.
srcl-setting-can-t-be = Le réglage est introuvable dans le fichier actuel.
srcl-file-outside-worktree = Le fichier est hors du worktree
srcl-symbol-matches-in-current = Le symbole { $symbol } correspond à { $rows_count ->
    [one] { $rows_count } endroit
   *[other] { $rows_count } endroits
} dans le fichier actuel.
srcl-function-s-place-in = L'emplacement de cette fonction dans le code est introuvable.
srcl-code-changed-while-finding = Le code a changé pendant la recherche ; réessayez.
srcl-vs-code-can-t = VS Code est introuvable. Installez VS Code et réessayez.
srcl-finding-current-source = Recherche de la source actuelle…
srcl-source-finding-thread-has = Le fil de recherche de la source s'est fermé
srcl-source-file-has-been = Le fichier source a été supprimé
srcl-copied = { $location } copié
srcl-opened = { $location } ouvert

## Pre checks
hchecks-agent = Cet agent
hchecks-can-t-change-code = { $name } ne peut pas encore modifier le code sur cet ordinateur : son isolation des fichiers n'a pas été vérifiée, la vérification l'arrêtera donc. Utilisez Codex pour l'implémentation.
hchecks-claude-code-looks-only = Claude Code ne regarde que la note de livraison, les modifications et les résultats de tests qui lui sont envoyés, et n'ouvre pas le dossier du code. Cet ordinateur doit être connecté à Claude et exécuter le proxy de sécurité Claude (Claude Proxy Guard).
hchecks-claude-code-looks-only-unix = Claude Code ne regarde que la note de livraison, les modifications et les résultats de tests qui lui sont envoyés, et n'ouvre pas le dossier du code. Cet ordinateur doit être connecté à Claude.
hchecks-gemini-looks-only-at = Gemini ne regarde que la note de livraison, les modifications et les résultats de tests qui lui sont envoyés ; il ne peut utiliser aucun outil et n'ouvre pas le dossier du code.
hchecks-checking-permissions-on-computer = Vérification des autorisations sur cet ordinateur.
hchecks-check-permissions-on-computer = Vérifiez d'abord les autorisations sur cet ordinateur.
hchecks-treview-by-person = { $role }	validation · par une personne
hchecks-t-no-agent-set = { $role }	{ $part } · aucun agent défini
hchecks-tsees-only-what-s = { $role }	ne voit que ce qui est envoyé · { $actual } · seuls la note de livraison, les étapes choisies, les modifications de ce rôle et les résultats des tests obligatoires sont envoyés ; il ne peut pas utiliser d'outils
hchecks-tthis-kind-review-can = { $role }	ce type de validation n'est pas utilisable pour l'instant : { $e }
hchecks-version-unknown = version inconnue
hchecks-t-usable-t = { $role }	{ $part } · { $name } { $model } · utilisable	{ $version } · { $detail }
hchecks-t-blocked-t = { $role }	{ $part } · { $name } { $model } · bloqué : { $detail }	{ $version }
hchecks-preview-thread-was-interrupted = Le fil d'aperçu a été interrompu
hchecks-pre-check-thread-has = Le fil de pré-vérification s'est fermé.

## Session
hsession-older-project-preferences-couldn = Les anciennes préférences du projet n'ont pas pu être lues : { $e }
hsession-project-preferences-couldn-t = Les préférences du projet n'ont pas pu être lues : { $e }
hsession-map-activity-waiting-for = L'activité de carte en attente de validation est illisible : { $e }
hsession-recent-projects-couldn-t = Les projets récents n'ont pas pu être enregistrés : { $e }
window-state-unsaved = Des modifications de cette carte ne sont pas enregistrées
window-state-conflict = Une autre fenêtre a modifié le même ordre ou la même commande de test. La version enregistrée est intacte. Annulez pour copier vos modifications.
window-state-unavailable = Les paramètres de la fenêtre de cette carte n’ont pas pu être enregistrés. Vérifiez l’accès au fichier ou annulez pour copier vos modifications.
window-state-discard = Abandonner les modifications non enregistrées
hsession-orders-changed = Les tâches sélectionnées ont changé. Vérifiez la liste mise à jour avant de continuer.
hsession-uncertain-target = Le code de { $id } a changé d’emplacement. Conservez vos notes, retirez l’ancienne référence et sélectionnez à nouveau la cible.
hsession-preferences-conflict = Une autre fenêtre a modifié les mêmes données. Copiez les modifications à conserver. Rouvrez la carte actuelle pour abandonner les modifications non enregistrées.
hsession-project-preferences-couldn-t-2 = Les préférences du projet n'ont pas pu être enregistrées : { $e }
hsession-task-can-t-be = Cette tâche est introuvable ; actualisez la liste des tâches.
hsession-project-s-tasks-couldn = Les tâches du projet n'ont pas pu être lues ; actualisez et réessayez
hsession-current-map-couldn-t = La carte actuelle n'a pas pu être lue
hsession-map-has-changed-open = La carte a changé ; rouvrez-la avant de corriger la carte
hsession-map-do-item-couldn = L'élément de la liste à faire de la carte n'a pas pu être enregistré ; réessayez
hsession-what-you-selected-no = Ce que vous aviez sélectionné n'est plus sur la carte ; sélectionnez de nouveau.
hsession-frozen-waiting-for-you = { $task_name } est figée et attend que vous la lanciez.

## Workspace agents
hagents-what-agent-said-about = Ce que l'agent a dit de lui-même, non vérifié
hagents-submitted-map-proposal = A soumis une proposition de carte
hagents-reported-interface-evidence = A signalé des preuves d'interface
hagents-reported-test-results = A signalé des résultats de tests
hagents-earlier-record-not-checked = Un enregistrement antérieur, non vérifié maintenant
hagents-round = Tour { $round }

## Service: task_info
task-info-task-root-folder-can = Le dossier racine des tâches est introuvable
task-info-older-task-isn-t = L'ancienne tâche n'est pas dans le projet actuel
task-info-task-reading-thread-has = Le fil de lecture des tâches s'est arrêté.
task-info-frozen-prompt-settings = { $stage_name } · prompt et paramètres figés
task-info-task-s-round-has = Le tour de la tâche a changé ; rouvrez-la.
task-info-phase-can-t-be = Cette phase est introuvable ; actualisez les tâches.

## Service: dispatch/review
dispatch-review-file-isn-t-among = Ce fichier ne fait pas partie des fichiers sélectionnables.
dispatch-review-several-phases-picked-map = Plusieurs phases ont choisi cette carte ; retirez-la des autres phases, ou répartissez-les séparément
dispatch-review-project-has-uncommitted-changes = Le projet a des modifications non commitées. Commitez-les ou annulez-les d'abord, puis répartissez.
dispatch-review-choose-agent-implements = { $role } : choisissez l'agent qui implémente.
dispatch-review-choose-how-s-reviewed = { $role } : choisissez comment c'est validé.
dispatch-review-enter-review-model-or = { $role } : saisissez le modèle de validation, ou passez à une validation manuelle.
dispatch-review-review-implementation-use-same = { $role } : la validation et l'implémentation utilisent le même modèle, ce n'est pas une validation indépendante. Choisissez un autre modèle de validation, ou validez à la main.
dispatch-review-tick-at-least-one = { $name } : cochez au moins un fichier qu'il peut modifier.

## Service: next
next-round-has-already-passed = Ce tour a déjà passé la validation
next-phase-has-already-delivered = Cette phase a déjà livré
next-run-didn-t-end = Une exécution ne s'est pas terminée normalement ; choisissez d'abord « Vérifier les exécutions inachevées »
next-task-has-stopped-start = La tâche s'est arrêtée ; lancez un nouveau tour pour continuer
next-finish-phase-depends-on = Terminez d'abord la phase dont elle dépend
next-can-be-reviewed-once = Elle pourra être validée une fois que chaque phase aura livré

## Service: map_updates
map-updates-map-update-agent-handed = La mise à jour de la carte remise par l'agent contient des éléments que l'application ne sait pas lire. Demandez à l'agent de lancer la vérification et de corriger jusqu'à ce qu'elle réussisse, puis de la remettre.
map-updates-changed = La carte ou la mise à jour proposée a changé. Vérifiez de nouveau le contenu.
map-updates-no-map-update-waiting = Aucune mise à jour de la carte n'attend de validation
map-updates-after-accepting-map-check = Après acceptation, la vérification de la carte échoue : { $first }
map-updates-map-update-agent-handed-2 = La mise à jour de la carte remise par l'agent n'est pas un JSON complet ; il y a une erreur près de la ligne { $line }. Demandez à l'agent de la corriger, puis de la remettre.
map-updates-what-agent-handed-in = Ce que l'agent a remis n'est pas une carte : il n'y a pas de liste de sections. Demandez à l'agent de copier la carte comme l'indique l'ordre, puis de la modifier.
map-updates-map-update-agent-handed-3 = La mise à jour de la carte remise par l'agent n'a pas passé la vérification ({ $found_count ->
    [one] { $found_count } endroit
   *[other] { $found_count } endroits
}), par exemple : { $first }. Demandez à l'agent de lancer la vérification et de corriger jusqu'à ce qu'elle passe, puis de la remettre.

## Service: dispatch/scope
dispatch-scope-file-scope-must-be = Le périmètre de fichiers doit contenir des fichiers relatifs au dépôt, sans chemin parent.
dispatch-scope-parent-folder-missing = Le dossier parent est manquant
dispatch-scope-new-file-s-parent = Le dossier parent du nouveau fichier doit exister et être vérifiable
dispatch-scope-new-file-s-parent-2 = Le dossier parent du nouveau fichier est hors du dépôt.
dispatch-scope-work-can-t-be = Le travail ne peut pas être réparti dans ce dossier.
dispatch-scope-file-name-missing = Le nom de fichier est manquant
dispatch-scope-code-scope-has-absolute = Le périmètre de code contient un chemin absolu ou parent.
dispatch-scope-code-location-outside-repository = L'emplacement du code est hors du dépôt
dispatch-scope-code-location-can-t = L'emplacement du code { $name } ne peut pas être réparti

## Service: dispatch/freeze
dispatch-freeze-scope-map-covers-has = Le périmètre couvert par la carte a changé ; revérifiez.
dispatch-freeze-roles-have-changed-review = Les rôles ont changé ; revérifiez.
dispatch-freeze-some-files-weren-t = Certains fichiers ne vous ont pas été montrés sur la fiche de vérification ; revérifiez.
dispatch-freeze-required-tests-set-by = Les tests obligatoires fixés par la carte ne peuvent pas être retirés. Pour les changer, modifiez d'abord la carte.
dispatch-freeze-do-items-roles-branch = Les éléments de la liste à faire, les rôles, la branche ou la carte ont changé ; revérifiez.
dispatch-freeze-review-sheet-doesn-t = La fiche de vérification ne correspond plus à la situation ; revérifiez avant de répartir.
dispatch-freeze-worktree-kept-at = { $e }. Le worktree est conservé dans { $folder }

## Service: decisions
decisions-phase = cette phase
decisions-question-waiting-for-your = Une question attend votre réponse
decisions-agent-asked-question-needs = Un agent a posé une question et a besoin de plus d'informations de votre part.
decisions-map-differences-waiting-for = Différences de carte en attente de validation
decisions-check-proposal-s-changes = Vérifiez les modifications de la proposition, puis décidez de l'approuver ou non.
decisions-version-plan-has-work = La version { $version } du plan a des éléments de travail dans la liste à faire, en attente de votre vérification et de la répartition
decisions-version-plan-isn-t = La version { $version } du plan n'est pas encore dans la liste à faire

## Service: drill/layers
drill-layers-step-no-longer-on = Cette étape n'est plus sur la carte. Revenez à la carte pour regarder.
drill-layers-stage-no-longer-on = Cette section n'est plus sur la carte. Revenez à la carte pour regarder.
drill-layers-interface-no-longer-on = Cette interface n'est plus sur la carte. Revenez à la carte pour regarder.
drill-layers-not-on-map = Absent de la carte
drill-layers-function-can-t-be = Cette fonction est introuvable dans le code ; elle a peut-être été renommée ou déplacée. Remontez d'un niveau pour regarder.
drill-layers-level-isn-t-recognized = Ce niveau n'est pas reconnu. Revenez à la carte et réessayez.

## Service: code_facts
code-facts-code-reading-component-installed = Le composant de lecture du code installé avec Coevon est introuvable. Réinstallez, puis réessayez.
code-facts-project-s-code-folder = Impossible de lire le dossier de code du projet. Vérifiez les droits d’accès au dossier sélectionné et à son dépôt Git.
code-facts-code-folder-has-index = Le dossier de code contient un index laissé par un autre outil ; supprimez-le, puis réessayez.
code-facts-reading-code-was-cancelled = La lecture du code a été annulée.
code-facts-reading-code-timed-out = La lecture du code a pris trop de temps. Cela arrive avec les très grands projets ; réessayez plus tard.
code-facts-code-couldn-t-be = Le code n'a pas pu être lu entièrement ; réessayez plus tard.

## Service: chat/proposals
chat-proposals-version-plan-doesn-t = Cette version du plan n'existe pas
chat-proposals-there-s-newer-version = Il existe une version plus récente du plan ; revérifiez-la.
chat-proposals-business-plan-missing = Le plan métier est manquant
chat-proposals-add-steps-context-make = Ajoutez des étapes au contexte et faites un nouveau plan technique, puis vérifiez et répartissez.
chat-proposals-question-doesn-t-lead = Une question ne mène pas à une répartition.

## Service: map_watch
map-watch-outside-change-can-t = La modification externe ne peut pas être relue ; la carte lue la dernière fois reste affichée. { $e }
map-watch-outside-change-switched-map = Une modification externe a changé l'espace de travail de la carte ; rouvrez le projet pour confirmer.
map-watch-loaded-map-changed-outside = Carte modifiée à l'extérieur chargée.
map-watch-map-activity-waiting-for = {" "}L'activité de carte en attente de validation n'a pas pu être actualisée pour l'instant.

## Service: project/legacy
project-legacy-older-map-difference = Ancienne différence de carte { $d }
project-legacy-older-do-item = Ancien élément de la liste à faire

## Service: extensions
extensions-no-such-extension = Extension inexistante
extensions-extension-settings-couldn-t = Les réglages de l'extension n'ont pas pu être enregistrés : { $e }

## Service: task_view/compare
task-view-compare-step-comparison-was-interrupted = La comparaison des étapes a été interrompue.
task-view-compare-steps-actually-changed-can = Les étapes réellement modifiées ne peuvent pas être vérifiées pour l'instant ; actualisez la tâche et réessayez.

## Service: roles
roles-project-has-no-role = Le projet n'a pas de rôle { $id }.
roles-roles-were-updated-from = Les rôles ont été mis à jour depuis une autre fenêtre ; annulez et rouvrez-les.

## Service: dispatch/roles
dispatch-roles-no-team-roles = Aucun rôle d'équipe
dispatch-roles-role-has-no-id = Un rôle n'a pas d'identifiant

## Service: repo_status
repo-status-git-status-thread-has = Le fil d'état Git s'est arrêté

## Service: main
main-unrecognized-request = Demande non reconnue : { $e }

## Service: creating
creating-code-reading-thread-ended = Le fil de lecture du code s'est arrêté de façon inattendue.

## Service: first_map
first-map-summary = Ébauche tirée du code : { $stages ->
    [one] { $stages } section
    [many] { $stages } sections
   *[other] { $stages } sections
}, { $steps ->
    [one] { $steps } étape
    [many] { $steps } étapes
   *[other] { $steps } étapes
}. Personne ne l’a encore relue.
first-map-summary-reviewed = Carte tirée du code : { $stages ->
    [one] { $stages } section
    [many] { $stages } sections
   *[other] { $stages } sections
}, { $steps ->
    [one] { $steps } étape
    [many] { $steps } étapes
   *[other] { $steps } étapes
}. La relecture est terminée.
first-map-version = Ébauche
first-map-stage-and-more = { $name } et autres
first-map-title-in = { $title } ({ $place })
first-map-list-sep = ,{" "}
first-map-lane-main = Programme principal
first-map-lane-isr = Interruptions
first-map-lane-task = Tâches et fils d’exécution
first-map-lane-timer = Minuteries
first-map-lane-frame = Boucle de rendu
first-map-lane-host = Points d’extension de l’hôte
first-map-context-entry = point d’entrée
first-map-context-isr = interruption
first-map-context-callback = fonction de rappel d’interruption
first-map-context-task = tâche ou fil d’exécution
first-map-context-timer = minuterie
first-map-context-frame = boucle de rendu
first-map-context-host = point d’extension de l’hôte
first-map-more-files = { $count } fichiers dont { $file }
first-map-more-files-detail = Explorez ces fichiers à partir de { $names }. Chaque fichier est représenté par une fonction. Leur ordre ne décrit pas une chaîne d’appels.
first-map-step-where = Dans { $file }, ligne { $line }.{" "}
overview-choose-folder = Choisissez un dossier pour ouvrir sa carte
overview-folder-only = Cette étape regroupe les fichiers du dossier courant. Ouvrez un fichier depuis son emplacement dans le code.
overview-no-index = Cet aperçu ne contient pas d’index de fonctions. Ouvrez un sous-dossier pour explorer ses fonctions et ses modifications.
overview-summary = L’arborescence contient { $files } fichiers et { $dirs } sous-dossiers. Les liens indiquent les règles Kbuild. Ouvrez un dossier pour l’explorer.
overview-summary-folders = Le dossier contient { $files } fichiers et { $dirs } sous-dossiers. Ouvrez un dossier pour l’explorer.
overview-empty-folder = Ce dossier ne contient aucun fichier à placer sur une carte.
overview-count = Fichiers dans ce groupe · { $files }
overview-lane = Arborescence
overview-root = Fichiers à la racine
overview-core = Démarrage et cœur du noyau
overview-memory = Mémoire et bibliothèques
overview-storage = Systèmes de fichiers et E/S
overview-network = Réseau
overview-devices = Pilotes et audio
overview-arch = Architectures et virtualisation
overview-security = Sécurité et cryptographie
overview-interfaces = Interfaces et exemples
overview-tools = Outils de développement
overview-docs = Documentation et licences
first-map-direct-call = Appel direct
first-map-step-callers-none = Aucun appel à cette fonction n’a été trouvé
first-map-step-callers = Cette fonction est appelée depuis { $count ->
    [one] { $count } endroit
    [many] { $count } endroits
   *[other] { $count } endroits
}
first-map-step-callers-outside = Cette fonction est appelée depuis { $count ->
    [one] { $count } endroit
    [many] { $count } endroits
   *[other] { $count } endroits
}, dont { $outside ->
    [one] { $outside } endroit
    [many] { $outside } endroits
   *[other] { $outside } endroits
} dans d’autres sections
first-map-step-calls-none = {" "}; elle n’appelle aucune autre fonction du projet.{" "}
first-map-step-calls = {" "}; elle appelle { $names }.{" "}
first-map-step-calls-more = {" "}; elle appelle { $count ->
    [one] { $count } fonction
    [many] { $count } fonctions
   *[other] { $count } fonctions
} au total, dont { $names }.{" "}
first-map-step-scanned = L’analyse l’identifie comme : { $kinds }.
first-map-module-found = L’analyse a repéré cette interface dans le code à { $count ->
    [one] { $count } endroit
    [many] { $count } endroits
   *[other] { $count } endroits
}. Personne ne l’a encore relue.
first-map-nothing-to-draw = Aucune fonction du code n’a pu être placée sur la carte. Le projet ne contient peut-être que des tests, des exemples ou du code dans un langage non pris en charge.
first-map-malformed = Le format de l’ébauche est incorrect : { $problem }
first-map-unchecked = L’ébauche n’a pas passé la vérification de la carte : { $problems }
first-map-problems-sep = {" "};{" "}
first-map-none-passed = Aucune fonction n’a passé la vérification de la carte. L’ébauche n’a pas pu être créée.
first-map-still-problems = L’ébauche présente encore des problèmes après trois vérifications.

## Service: dispatch/prepare
dispatch-prepare-steps = étapes
dispatch-prepare-files = fichiers
dispatch-prepare-another-task = une autre tâche
dispatch-prepare-task-still-holds-finish = La tâche { $task } détient encore { $join }. Terminez-la ou arrêtez-la d'abord, ou retirez le chevauchement.
dispatch-prepare-and = {" "}et{" "}
dispatch-prepare-map-has-changed-open = La carte a changé ; rouvrez-la avant de vérifier.
dispatch-prepare-choose-at-least-one = Choisissez au moins un élément de la liste à faire.
dispatch-prepare-plan-s-record-has = L'enregistrement du plan a changé ; ajoutez-le de nouveau à la liste à faire.
dispatch-prepare-original-approval-record-missing = L'enregistrement d'approbation d'origine est manquant
dispatch-prepare-difference-has-no-approval = La différence n'a pas d'approbation
dispatch-prepare-plan-s-history-doesn = L'historique du plan n'existe pas
dispatch-prepare-refers-older-plan-review = { $step } renvoie à un ancien plan ; revérifiez la dernière version.
dispatch-prepare-drawing-map-fixing-map = Dessiner la carte et corriger la carte modifient des choses différentes ; répartissez-les séparément
dispatch-prepare-source-root-outside-worktree = La racine source est hors du worktree
dispatch-prepare-reviewed-business-plan-missing = Le plan métier vérifié est manquant
dispatch-prepare-roles-goal-or-map = Les rôles, l'objectif ou l'action sur la carte ont changé ; revérifiez le plan métier.
dispatch-prepare-work-item-isn-t = Cet élément de travail n'a pas le droit de modifier la carte.
dispatch-prepare-can-t-be-found = { $id } est introuvable dans la carte
dispatch-prepare-has-no-code-scope = { $step } n'a pas de périmètre de code à figer ; liez d'abord un emplacement du code sur la carte.
dispatch-prepare-couldn-t-be-confirmed = Impossible de confirmer si cela modifierait le même endroit qu'une autre tâche : { $join }. Réessayez plus tard.
dispatch-prepare-chosen-steps-or-files = Les étapes ou fichiers choisis sont détenus par une autre tâche ; attendez qu'elle se termine avant de répartir

## Round limits
limits-reached-actions = Limite que vous avez fixée atteinte : { $limit ->
    [one] { $limit } action
   *[other] { $limit } actions
}
limits-reached-minutes = Limite que vous avez fixée atteinte : { $limit ->
    [one] { $limit } minute
   *[other] { $limit } minutes
}

## Runtime: run_host/redlines
redlines-checked-task-worktree-target = Worktree de la tâche, branche cible et carte d'origine vérifiés
redlines-worktree-changed-during-read = Le worktree a changé pendant la validation en lecture seule
redlines-waiting-for-independent-review = En attente de la validation indépendante
redlines-review-snapshot-doesn-t = L'instantané de validation ne correspond pas au contenu actuel
redlines-worktree-snapshots-before-after = Les instantanés du worktree avant et après la validation correspondent
redlines-waiting-for-business-verdict = En attente du verdict métier
redlines-business-verdict-for-earlier = Le verdict métier porte sur un instantané antérieur
redlines-independent-review-passed = Validation indépendante réussie
redlines-independent-review-sent-back = La validation indépendante l'a renvoyé
redlines-phase-has-no-frozen = Cette phase n'a pas de tests obligatoires figés
redlines-checked-host-s-report = Rapport et code de sortie du service d'arrière-plan vérifiés
redlines-required-test-ended-with = Un test obligatoire s'est terminé avec un code de sortie non nul
redlines-test-report-command-round = Le rapport de test, la commande, le tour ou l'instantané du worktree a changé
redlines-test-running = Le test est en cours
redlines-test-was-interrupted-without = Le test a été interrompu, sans résultat complet
redlines-candidate-map-will-be = La carte candidate sera vérifiée à la validation
redlines-command-saved-waiting-run = Commande enregistrée, en attente d'exécution
redlines-checked-host-test-report = Rapport de test du service d'arrière-plan lié à la validation vérifié
redlines-snapshot-or-test-report = L'instantané ou le rapport de test lié à la validation a changé
redlines-existing-test-evidence-has = Les preuves de test existantes ont expiré
redlines-host-test-evidence-missing = Les preuves de test du service d'arrière-plan sont manquantes
redlines-task-s-content-changed = Le contenu de la tâche a changé pendant la vérification ; actualisez Tâches.
redlines-review-verdict-for-earlier = Le verdict de validation porte sur un instantané antérieur
redlines-phase-didn-t-pass = Une phase n'est pas passée
redlines-waiting-for-phases-review = En attente des verdicts de validation des phases
redlines-waiting-for-sign-off = En attente d'une raison d'approbation finale saisie à la main
redlines-signed-off-with-reason = Approuvé avec une raison saisie à la main
redlines-item = Point { $key } : { $text }. { $detail }
redlines-checked-frozen-role-scope = Vérifié : périmètre figé du rôle et { $changes_count ->
    [one] { $changes_count } modification nette
   *[other] { $changes_count } modifications nettes
}
redlines-outside-frozen-scope = Hors du périmètre figé : { $into_iter }
redlines-problem-found-in-check = Problème trouvé lors de la vérification après fusion
redlines-checked-at-final-review = Vérifié à la validation finale et à la fusion
redlines-checked-at-final-review-2 = Vérifié à la validation finale

## Runtime: run_host/mod
mod-frozen-phase-missing = La phase figée est manquante
mod-scope-drawing-or-fixing = Le périmètre du dessin ou de la correction de la carte a changé ; revérifiez
mod-acceptance-conditions-numbers-or = Les numéros ou le contenu des conditions de validation ne correspondent pas ; revérifiez.
mod-task-root-folder-missing = Le dossier racine des tâches est manquant
mod-task-worktree-s-record = L'enregistrement du worktree de la tâche ne correspond pas à la confirmation de répartition
mod-task-s-round-has = Le tour de la tâche a changé ; vérifiez-le avant de continuer.
mod-not-valid-task-folder = Dossier de tâche non valide
mod-task-was-reverted = La tâche a été annulée
mod-external-map-was-applied = La carte externe a été appliquée et la tâche est terminée
mod-task-merged = La tâche est fusionnée { $as_str }
mod-original-map-changed-after = La carte d'origine a changé après confirmation ; revérifiez : { $original }
mod-phase-isn-t-in = La phase { $id } n'est pas dans le plan figé
mod-task-has-passed-review = La tâche a passé la validation ; ce qui a été validé ne peut pas être modifié.
mod-task-worktree-changed-since = Le worktree de la tâche a changé depuis son affichage ; vérifiez de nouveau.
mod-material-review-session = Session de validation sur pièces { $session_id }
mod-round-has-already-passed = Ce tour a déjà passé la validation. Revérifiez ce qui sera fusionné ; l'implémentation n'a pas besoin de recommencer
mod-task-has-stopped-current = La tâche s'est arrêtée ; le worktree actuel est conservé
mod-worktree-changed-while-recording = Le worktree a changé pendant l'enregistrement des modifications de la phase
mod-task-map-isn-t = La carte de la tâche n'est pas valide : { $e }
mod-map-from-before-fix = La carte d'avant la correction n'a pas pu être lue
mod-original-map-isn-t = La carte d'origine n'est pas valide
mod-candidate-map-isn-t = La carte candidate n'est pas valide
mod-not-every-approved-map = Toutes les différences de carte approuvées n'ont pas été appliquées : { $json }
mod-item-content-changed-review = Point { $key } : le contenu a changé ; revérifiez-le.
mod-frozen-phase-input-missing = L'entrée figée de la phase est manquante
mod-content-differs-from-proof = Le contenu diffère de la preuve vérifiée par l'utilisateur
mod-worktree-changed-during-review = Le worktree a changé pendant la validation
mod-review-receipt-missing = Le reçu de validation est manquant

## Runtime: run_host/revert
revert-revert-form-changed-prepare = Le formulaire d'annulation a changé ; préparez-le de nouveau
revert-revert-content-in-temporary = Le contenu de l'annulation dans le worktree temporaire ne peut pas être vérifié
revert-target-branch-couldn-t = La branche cible n'a pas pu avancer en avance rapide ; vérifiez la copie de travail et préparez de nouveau
revert-revert-content-in-target = Le contenu de l'annulation dans la copie de travail cible doit être revérifié
revert-revert-commit-has-landed = Le commit d'annulation est arrivé sur la branche cible ; l'annulation reste à vérifier. { $reason }
revert-task-s-merge-record = L'enregistrement de fusion de la tâche est illisible
revert-task-s-commit-record = L'enregistrement des commits de la tâche ne peut pas être vérifié
revert-merge-didn-t-land = Cette fusion n'est pas arrivée sur la branche cible, elle n'a donc pas besoin d'être annulée
revert-task-has-no-merge = Cette tâche n'a pas encore d'enregistrement de fusion
revert-merge-has-already-been = Cette fusion a déjà été annulée
revert-checkable-merge-commit-missing = Il manque un commit de fusion vérifiable
revert-merge-record-doesn-t = L'enregistrement de fusion ne correspond pas à la cible de la répartition
revert-external-map-s-merge = L'enregistrement de confirmation de fusion de la carte externe est illisible
revert-map-check-record-applied = L'enregistrement de vérification de la carte appliqué à ce moment-là est manquant
revert-external-map-doesn-t = La carte externe ne correspond pas à l'enregistrement de confirmation de fusion
revert-map-backup-from-before = La sauvegarde de la carte d'avant la fusion est manquante
revert-target-branch-s-current = L'historique actuel de la branche cible ne contient pas ce commit de fusion
revert-earlier-revert-confirmation-can = La confirmation d'annulation antérieure ne peut pas être vérifiée
revert-task-has-another-action = Cette tâche a une autre action en cours ; préparez l'annulation plus tard
revert-landed-revert-commit-s = Le message du commit d'annulation arrivé est illisible
revert-revert-commit-has-landed-2 = Le commit d'annulation est arrivé sur la branche cible ; les fichiers de la copie de travail cible doivent être revérifiés
revert-task-has-another-action-2 = Cette tâche a une autre action en cours ; confirmez l'annulation plus tard
revert-revert-confirmation-couldn-t = La confirmation d'annulation n'a pas pu être écrite dans le journal de la tâche
revert-revert-has-landed-but = L'annulation est arrivée, mais le résultat n'a pas pu être écrit dans le journal de la tâche. Préparez-la de nouveau et vérifiez
revert-reason-for-refusing-couldn = { $reason }. La raison du refus n'a pas pu être écrite dans le journal de la tâche

## Runtime: integration
integration-target-branch-or-head = La branche cible ou HEAD a changé. Attendu { $target } @ { $expected }, trouvé { $branch } @ { $head }
integration-target-workspace-has = L'espace de travail cible a { $paths_count ->
    [one] { $paths_count } chemin non commité
   *[other] { $paths_count } chemins non commités
}. { $names }
integration-path-outside-scope = Chemin hors du périmètre
integration-file-type-or-content = Le type ou le contenu du fichier ne peut pas être vérifié dans le worktree
integration-current-review-receipt-missing = Le reçu de validation actuel est manquant
integration-task-target-branch-or = La tâche, la branche cible ou le tour de validation ne correspondent pas
integration-review-receipt-has-expired = Le reçu de validation a expiré
integration-external-map-has-no = La carte externe n'a pas d'autorisation figée, ou son original a changé
integration-task-folder-missing = Le dossier de la tâche est manquant
integration-another-merge-under-way = Une autre fusion est en cours
integration-review-sheet-changed-or = La fiche de vérification a changé, ou le message de commit est manquant
integration-task-branch-changed = La branche de la tâche a changé
integration-review-tick-confirm-external = Vérifiez et cochez pour confirmer séparément les différences de la carte externe
integration-there-are-no-changes = Il n'y a aucune modification à fusionner
integration-external-map-s-review = La validation de la carte externe a expiré
integration-task-branch-has-moved = La branche de la tâche s'est écartée de la base figée
integration-worktree-changed-before-committing = Le worktree a changé avant le commit
integration-files-changed-after-staging = Des fichiers ont changé après l'indexation ; revérifiez
integration-commit-hook-changed-content = Le contenu ou l’historique du commit diffère de ce qui a été vérifié. Vérifiez-le à nouveau avant la fusion.
integration-committed-but-task-worktree = Commit créé, mais le worktree de la tâche a encore des modifications
integration-git-checkout-filter-would = Un filtre d'extraction Git modifierait le contenu vérifié de { $file } ; revérifiez-le sous la forme de la copie de travail cible
integration-target-workspace-s-file = Le contenu des fichiers de l'espace de travail cible doit être revérifié. { $path }
integration-code-merged-external-map = Le code est fusionné ; la carte externe n'est pas encore à jour. { $reason }

## Runtime: run_host/revert/checkout
revert-checkout-commit-history-can-t = L'historique des commits ne peut pas être vérifié
revert-checkout-commit-history-in-repository = L'historique des commits du dépôt ne peut pas être vérifié
revert-checkout-current-checkout-isn-t = La copie de travail actuelle n'est pas sur la branche cible de cette fusion
revert-checkout-target-workspace-can-t = L'espace de travail cible ne peut pas être vérifié
revert-checkout-target-workspace-has = L'espace de travail cible a { $dirty_count ->
    [one] { $dirty_count } fichier non commité
   *[other] { $dirty_count } fichiers non commités
}
revert-checkout-target-branch-s-current = Le commit actuel de la branche cible ne peut pas être vérifié
revert-checkout-files-revert-touches-can = Les fichiers touchés par l'annulation sont illisibles
revert-checkout-file-name-can-t = Un nom de fichier ne peut pas être affiché, l'annulation ne peut donc pas être confirmée
revert-checkout-revert-s-temporary-folder = Le dossier temporaire de l'annulation ne peut pas être créé
revert-checkout-temporary-worktree-s-path = Le chemin du worktree temporaire est illisible
revert-checkout-revert-s-temporary-worktree = Le worktree temporaire de l'annulation ne peut pas être créé
revert-checkout-merge-commit-doesn-t = Le commit de fusion ne correspond pas à la base de la répartition
revert-checkout-external-map-s-merge = La base de fusion de la carte externe ne peut pas être vérifiée
revert-checkout-merge-commit-can-t = Le commit de fusion ne peut pas être vérifié
revert-checkout-merge-s-range-can = La plage de la fusion ne peut pas être vérifiée
revert-checkout-merge-s-linear-commit = La plage linéaire de commits de cette fusion ne peut pas être vérifiée
revert-checkout-revert-commit-couldn-t = Le commit d'annulation n'a pas pu être créé ; vérifiez le contenu de l'annulation et les réglages de commit de cet ordinateur
revert-checkout-files-revert-touches-can-2 = Les fichiers touchés par l'annulation ne peuvent pas être vérifiés
revert-checkout-revert-conflicts-with-later = L'annulation entre en conflit avec des modifications ultérieures ; vérifiez les fichiers en conflit
revert-checkout-revert-commit-can-t = Le commit d'annulation ne peut pas être vérifié
revert-checkout-later-commits-conflicting-files = Les commits ultérieurs des fichiers en conflit ne peuvent pas être vérifiés
revert-checkout-conflicting-files-commit-record = L'enregistrement des commits des fichiers en conflit est incomplet

## Runtime: lib
lib-task-baseline-or-implementing = La tâche, la base ou le rôle d'implémentation est manquant
lib-phase-or-role-settings = Les réglages de la phase ou du rôle sont manquants
lib-implementing-role-can-t = Le rôle d'implémentation ne peut pas se valider lui-même de façon indépendante
lib-dispatch-scope-must-use = Le périmètre de répartition doit utiliser des noms de fichiers relatifs au dépôt
lib-phase-dependencies-have-cycle = Les dépendances des phases forment un cycle ou renvoient à une phase inconnue
lib-unknown-phase = Phase inconnue
lib-task-isn-t-ready = La tâche n'est pas prête, ou le worktree a déjà un rédacteur
lib-dependency-hasn-t-delivered = Une dépendance n'a pas encore livré
lib-no-matching-active-phase = Aucune phase active ni preuve de livraison correspondante
lib-what-was-actually-written = Ce qui a réellement été écrit sort du périmètre de cette phase
lib-stop-current-writer-first = Arrêtez d'abord le rédacteur en cours
lib-all-implementation-handovers-must = Toute l'implémentation et tous les passages de relais doivent d'abord être terminés
lib-review-identity-read-only = L'identité de validation, l'instantané en lecture seule ou les preuves ne correspondent pas
lib-reviews-aren-t-all = Les validations ne sont pas toutes arrivées
lib-net-changes-go-outside = Les modifications nettes sortent du périmètre
lib-review-didn-t-pass = La validation n'est pas passée, a expiré ou manque de tests obligatoires

## Runtime: run_host/map_work
map-work-there-s-already-map = Il y a déjà un travail de dessin de carte
map-work-there-s-already-map-2 = Il y a déjà un travail de correction de carte
map-work-draw-architecture-map = Dessiner la carte d'architecture
map-work-update-map-match-code = Mettre à jour la carte : { $steps_count ->
    [one] { $steps_count } étape ne correspond pas
   *[other] { $steps_count } étapes ne correspondent pas
} au code
map-work-delivery-includes-steps-outside = La livraison contient des étapes hors du périmètre de cette correction
map-work-map-has-no-stages = La carte n'a pas de sections
map-work-step-has-no-id = Une étape n'a pas d'identifiant
map-work-fixing-map-must-keep = La correction de la carte doit garder les identifiants des étapes ; une étape supprimée doit dire où elle est allée
map-work-step-change-no-longer = Une étape à modifier n'est plus sur la carte candidate
map-work-map-s-retirement-record = L'enregistrement des retraits de la carte n'est pas valide
map-work-deleted-step-must-move = Une étape supprimée doit passer dans l'enregistrement des retraits et dire où elle est allée
map-work-map-fix-goes-beyond = La correction de la carte dépasse les étapes listées

## Runtime: run_host/worktask
worktask-not-valid-checkpoint-number = Numéro de point de contrôle non valide
worktask-task-round-has-no = Ce tour de tâche n'a pas ce point de contrôle
worktask-checkpoint-file-missing = Le fichier du point de contrôle est manquant
worktask-checkpoint-file-changed = Le fichier du point de contrôle a changé
worktask-worktree-changed-while-taking = Le worktree a changé pendant la prise du point de contrôle
worktask-not-valid-checkpoint-file = Fichier de point de contrôle non valide
worktask-checkpoint-numbers-are-used = Les numéros de point de contrôle sont épuisés
worktask-unknown-watch-state = État de surveillance inconnu
worktask-read-path-outside-task = Le chemin lu est hors du worktree de la tâche
worktask-worktree-changed-while-watching = Le worktree a changé pendant la surveillance
worktask-worktree-changed-while-checking = Le worktree a changé pendant la vérification de la validation

## Runtime: run_host/handoff
handoff-hand-over-needs-new = Un passage de relais demande un nouveau modèle et une note de relais
handoff-only-stopped-task-or = Seule une tâche arrêtée, ou dont la phase a été renvoyée, peut passer le relais
handoff-unknown-implementation-phase = Phase d'implémentation inconnue
handoff-model-effort-haven-t = Le modèle et l'effort n'ont pas changé ; utilisez plutôt Continuer
handoff-hand-over-runner-same = L'exécutant du relais est le même que le modèle de validation indépendante figé
handoff-no-delivery-yet = Pas encore de livraison
handoff-frozen-task-missing = La tâche figée est manquante
handoff-hand-over-file-name = Le nom du fichier de relais n'est pas valide
handoff-hand-over-settings-path = Le chemin des réglages de relais n'est pas valide
handoff-hand-over-settings-don = Les réglages de relais ne correspondent pas au reçu figé

## Runtime: acceptance
acceptance-review-verdict-includes-items = Le verdict de validation contient des points hors du périmètre de cette phase.
acceptance-item-verdict-given-twice = Point { $key } : le verdict est donné deux fois.
acceptance-item-enter-review-reason = Point { $key } : saisissez la raison de la validation.
acceptance-item-review-verdict-missing = Point { $key } : le verdict de validation est manquant.
acceptance-each-acceptance-condition-can = Chaque condition de validation ne peut avoir qu'une raison d'approbation finale.
acceptance-phase-judged-not-passed = Une phase l'a jugé non passé.
acceptance-phase-still-has-no = Une phase n'a toujours pas de verdict de validation.
acceptance-every-phase-judged-not = Chaque phase l'a jugé sans objet ou n'a pas pu le vérifier ; saisissez une raison d'approbation finale.
acceptance-passed-no-sign-off = C'est passé ; aucune raison d'approbation finale n'est nécessaire.
acceptance-signed-off-reason-recorded = Approuvé ; la raison est enregistrée.
acceptance-item = Point { $key } : { $problem }
acceptance-sign-off-reasons-include = Les raisons d'approbation finale contiennent des points hors de cette tâche.

## Runtime: run_host/external
external-external-map-mark-doesn = Cette marque de carte externe n'appartient pas au projet actuel
external-external-map-over-material = La carte externe dépasse la limite de ce document ; découpez-la, ou modifiez à la main la copie de la tâche
external-external-map-delivery-over = La livraison de la carte externe dépasse la taille limite
external-external-map-delivery-s = Le JSON de la livraison de la carte externe n'est pas valide. { $e }
external-external-map-delivery-s-2 = La note de la livraison de la carte externe est manquante
external-external-map-delivery-missing = Il manque à la livraison de la carte externe l'objet de correctif convenu
external-external-map-patch-can = Le correctif de la carte externe ne peut pas modifier l'espace de travail ni la version du format
external-external-map-copy-changed = La copie de la carte externe a changé

## Runtime: run_host/exchange
exchange-external-system-s-name = Le nom du système externe n'est pas valide
exchange-enter-external-task-number = Saisissez le numéro de la tâche externe ou son lien web
exchange-external-link-isn-t = Le lien externe n'a pas le bon format
exchange-external-link-must-be = Le lien externe doit être l'adresse d'une page de tâche, sans identifiants ni paramètres de requête
exchange-external-number-has-characters = Le numéro externe contient des caractères non valides
exchange-external-reference-isn-t = La référence externe n'est pas liée à une tâche de ce projet, ou il y en a trop
exchange-each-task-keeps-at = Chaque tâche garde au plus 64 références externes

## Runtime: limits
limits-enter-whole-number-from = Saisissez un nombre entier de 1 à 4294967295 pour la limite ; laissez vide pour aucune limite.
limits-enter-whole-number-above = Saisissez un nombre entier supérieur à zéro pour la limite ; laissez vide pour aucune limite.

## Runtime: run_host/diff
diff-not-valid-phase-file = Fichier de phase non valide
diff-not-valid-phase-changes = Fichier de modifications de phase non valide
diff-phase-s-changes-don = Les modifications de la phase ne correspondent pas au reçu du service d'arrière-plan

## Runtime: run_host/review/required
review-required-map-check-run-by = La vérification de la carte est lancée par le service d'arrière-plan ; aucune commande à définir
review-required-result-required-test-has = Le résultat du test obligatoire { $name } a expiré : le worktree a changé après son exécution. Relancez le test, puis démarrez la validation.
review-required-required-test-has-no = Le test obligatoire { $name } n'a pas encore de résultat utilisable. Lancez d'abord le test, puis démarrez la validation.

## Runtime: run_host/review
review-phase-s-changes-for = Les modifications de cette phase pour la validation sur pièces dépassent 96 Kio ; découpez la phase, ou choisissez une validation qui peut regarder le worktree lui-même
review-external-map-s-differences = Les différences de la carte externe dépassent la limite des pièces ; validez à la main ou découpez la phase
review-give-valid-verdict-reason = Donnez un verdict et une raison valides pour chaque condition de validation de cette phase.

## Runtime: run_host/integrate
integrate-writing-task-log-failed = { $err } ; l'écriture du journal de la tâche a échoué : { $store }
integrate-git-operation-done-but = { $reason } ; l'opération Git est faite, mais l'écriture du journal de la tâche a échoué : { $error }
integrate-external-map-updated-backup = La carte externe est à jour, sauvegarde { $backup } ; l'écriture du journal a échoué : { $error }

## Runtime: integration/proof
integration-proof-file-path-isn-t = Le chemin du fichier n'est pas en UTF-8

## Map check
check-needs-list-text = { $k } demande une liste de textes
check-needs-non-empty-text = { $k } demande un texte non vide
check-outside-source-root = { $id } : hors de la racine source { $file }
check-file-not-found = { $id } : fichier introuvable { $file }
check-can-t-be-found = { $id } : { $join } introuvable dans { $file } ({ $anchor })
check-criteria-accepts-only-io = criteria n'accepte que io, invariants, budget, red_lines
check-needs-file-symbol = demande fichier:symbole · { $r }
check-function-both-belongs-flow = Une fonction appartient au flux et est en même temps marquée hors de lui : { $r }
check-decision-needs-valid-step = Une décision demande un identifiant d'étape valide
check-map-has-no-steps = La carte n'a pas encore d'étapes
check-role-agent-can-only = Rôle { $id } : l'agent ne peut être que codex, claude ou gemini
check-role-hand-over-document = Rôle { $id } : le document de relais { $brief } n'existe pas
check-project-project-name-missing = project (le nom du projet) est manquant
check-code-root-doesn-t = La racine du code n'existe pas : { $root }
check-module-id-can-use = L'identifiant de module « { $id } » ne peut contenir que des minuscules, des chiffres et des tirets
check-module-id-used-twice = L'identifiant de module { $id } est utilisé deux fois
check-module-has-no-name = Le module { $id } n'a pas de nom
check-stage-id-must-be = L'identifiant de section « { $sid } » doit être une ou deux lettres majuscules
check-stage-id-used-twice = L'identifiant de section { $sid } est utilisé deux fois
check-stage-has-no-name = La section { $sid } n'a pas de nom
check-stage-s-isn-t = { $k } { $shown } de la section { $sid } n'est pas dans { $group }
check-step-id-must-start = L'identifiant d'étape « { $id } » doit commencer par la lettre de sa section, { $sid }, suivie d'un nombre
check-step-id-used-twice = L'identifiant d'étape { $id } est utilisé deux fois
check-step-id-retired-can = L'identifiant d'étape { $id } est retiré et ne peut pas être réutilisé
check-has-no = { $id } n'a pas de { $k }
check-has-no-code-location = { $id } n'a pas d'emplacement du code (code)
check-module-which-refers-isn = Le module { $mid }, auquel { $id } renvoie, n'est pas dans modules
check-in-isn-t-stage = { $end } « { $id } » dans { $k } n'est pas un identifiant de section, d'étape ou de module
check-module-s-via-isn = via « { $v } » du module { $id } n'est pas un identifiant de module
check-history-entry-needs-object = Une entrée d'historique demande un objet et une liste d'identifiants
check-in-change-record-isn = { $id }, dans l'enregistrement de modification { $txt }, n'est pas sur la carte
check-module = Module { $id }
check-settings-source-outside-source = settings_source est hors de la racine source : { $file }
check-file-in-settings-source = Un fichier de settings_source n'existe pas : { $file }
check-setting-can-t-be = { $id } : le réglage { $k } est introuvable dans { $files }
check-incomplete = Vérification de la carte incomplète
check-source-changed = Des fichiers ont changé pendant la vérification. Enregistrez vos modifications et réessayez.
check-structure-check-passed-older =
    La vérification de structure a réussi. Les anciens emplacements du code sont vérifiés en mode compatibilité ; lancez « anchors status » pour voir les ancres non vérifiées.
    {""}
check-map-code-don-t =
    La carte et le code ne correspondent pas :
    {""}

## Map updates (service)
update-text = { $label } : { $shown }
update-cleared = { $label } : (effacé)
update-name = Nom
update-where = Où
update-handoff = Passage
update-handoff-note = Note de passage
update-tag = Étiquette
update-what-does-now = Ce qu'elle fait maintenant
update-subheading = Sous-titre
update-what-does = Ce qu'elle fait
update-group = Groupe
update-project-name = Nom du projet
update-one-line-summary = Résumé en une ligne
update-text-2 = { $text } { $text2 } : { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}{ $as_bool }
update-main-path = {" "}(chemin principal)
update-text-3 = { $count ->
    [one] { $count } lien
   *[other] { $count } liens
}, { $count2 ->
    [one] { $count2 } boucle
   *[other] { $count2 } boucles
}, { $count3 ->
    [one] { $count3 } sortie
   *[other] { $count3 } sorties
} ; { $modules ->
    [one] { $modules } interface
   *[other] { $modules } interfaces
}
update-new-stage = Nouvelle section { $text } « { $text2 } »
update-stage-renumbered-as = Section { $text } « { $text2 } » renumérotée en { $text3 }
update-order-steps-in-stage = L'ordre des étapes de la section { $text } « { $text2 } » a changé
update-stage-changed = Section { $text } « { $text2 } » : { $k } a changé
update-stage-removed = Section { $text } « { $text2 } » supprimée
update-new-step-in-stage = Nouvelle étape « { $text } » dans la section { $sid }, code { $key }
update-step-moved-from-stage = Étape « { $text } » déplacée de la section { $was_sid } « { $stage_name } » vers la section { $sid } « { $stage_name2 } »
update-step-code-locations-changed = Étape « { $text } » : emplacements du code modifiés
update-step-interfaces-used-changed = Étape « { $text } » : interfaces utilisées modifiées
update-step-removed-was-in = Étape « { $text } » supprimée (elle était dans la section { $sid })
update-new-interface = Nouvelle interface « { $text } »
update-interface-how-s-recognized = Interface « { $text } » : la façon de la reconnaître ou ce par quoi elle passe a changé
update-interface-removed = Interface « { $text } » supprimée
update-links = Liens
update-loops = Boucles
update-exits = Sorties
update-lanes = Couloirs
update-systems = Systèmes
update-start = Départ
update-changed = { $label } a changé
update-text-4 = { $more ->
    [one] { $more } de plus
   *[other] { $more } de plus
}
update-how-stages-steps-are = Comment les sections et les étapes sont disposées
update-map-s-name-summary = Le nom et le résumé de la carte
update-stage-name-description = Section { $text } « { $text2 } » : nom et description
update-step-name-description = Étape { $text } « { $text2 } » : nom et description
update-interface-name-description = Interface « { $text } » : nom et description
update-map-update-isn-t = La mise à jour de la carte n'est pas une carte
update-stage-no-longer-on = Cette section n'est plus sur la carte
update-stage-no-longer-in = Cette section n'est plus dans la mise à jour de la carte
update-step-no-longer-in = Cette étape n'est plus dans la mise à jour de la carte
update-step-no-longer-on = Cette étape n'est plus sur la carte
update-interface-no-longer-in = Cette interface n'est plus dans la mise à jour de la carte
update-interface-no-longer-on = Cette interface n'est plus sur la carte
update-map-update-entry-isn = Cette entrée de mise à jour de la carte n'est pas reconnue

## Library: proposal
proposal-each-difference-needs-object = Chaque différence demande un objet
proposal-difference-key-has-spaces = Une clé de différence a des espaces au début ou à la fin
proposal-map-change-has-operation = La modification de carte { $key } a une opération ou un contenu non reconnu
proposal-id-has-spaces-at = Un identifiant a des espaces au début ou à la fin
proposal-in-use-or-retired = { $id } est utilisé ou retiré
proposal-isn-t-valid-stage = { $id } n'est pas un identifiant de section ou d'étape valide
proposal-new-step-needs-code = Une nouvelle étape demande un emplacement du code
proposal-not-valid-module-id = Identifiant de module non valide
proposal-code-location-must-be = L'emplacement du code doit être dans la racine source
proposal-step-can-t-be = L'étape { $id } ne peut pas être retirée
proposal-handoff-refers-stage-doesn = handoff renvoie à une section qui n'existe pas
proposal-remove-needs-true-or = remove demande true ou false
proposal-unknown-kind-flow = Type de flux inconnu
proposal-several-differences-change-same = Plusieurs différences modifient le même flux { $slot }
proposal-difference-refers-doesn-t = La différence à laquelle elle renvoie n'existe pas
proposal-retirement-destination-doesn-t = La destination du retrait n'existe pas ou est retirée
proposal-interface-module-refers-doesn = Le module d'interface auquel elle renvoie n'existe pas
proposal-flow-refers-something-doesn = Le flux renvoie à quelque chose qui n'existe pas ou est retiré
proposal-flow-remove-doesn-t = Le flux à supprimer n'existe pas
proposal-proposal-key-missing = La clé de la proposition est manquante
proposal-workspace-path-must-be = Le chemin de l'espace de travail doit être en UTF-8
proposal-needs-approve-or-reject = Demande approve ou reject
proposal-map-changed-after-review = La carte a changé après la vérification ; vérifiez de nouveau
proposal-proposal-s-version-changed = La version de la proposition a changé, ou elle a déjà été traitée
proposal-proposal-doesn-t-belong = La proposition n'appartient pas au projet et à l'espace de travail vérifiés

## Library: module_edit
module-edit-file-not-found = Fichier { $file } introuvable
module-edit-outside-source-folder = Hors du dossier source
module-edit-enter-full-symbol-name = Saisissez le nom complet du symbole : { $raw }
module-edit-outside-worktree = Hors du worktree
module-edit-repo-only-for-checking = --repo sert seulement à vérifier et à regarder. Pour ajouter un module, choisissez la carte à écrire avec --map.
module-edit-module-added = Module { $trim } ajouté
module-edit-module-id-must-start = Un identifiant de module doit commencer par une minuscule ou un chiffre, et ne contenir que des minuscules, des chiffres et des tirets.
module-edit-map-already-has-id = La carte a déjà l'identifiant { $id } ; choisissez un autre identifiant de module.
module-edit-module-id-retired-use = L'identifiant de module { $id } est retiré ; utilisez un nouvel identifiant.
module-edit-related-step-can-t = L'étape liée { $step } est introuvable ; actualisez la carte et choisissez de nouveau.
module-edit-modules-needs-list = modules demande une liste
module-edit-stages-missing = stages est manquant
module-edit-nodes-missing = nodes est manquant
module-edit-step-not-found = Étape introuvable
module-edit-code-needs-non-empty = code demande un texte non vide
module-edit-file-not-found-2 = Fichier { $f } introuvable
module-edit-choose-function = Choisissez une fonction
module-edit-outside-source-root = Hors de la racine source
module-edit-function-already-on-map = La fonction est déjà sur la carte
module-edit-code-reference-missing = La référence au code est manquante
module-edit-function-can-t-be = Fonction : { $join } introuvable dans { $file } ({ $projection })
module-edit-anchors-needs-list = anchors demande une liste
module-edit-new-style-symbol-anchor = Une ancre de symbole nouvelle forme demande que la source soit vérifiée
module-edit-code-needs-list = code demande une liste
module-edit-excluded-functions-needs-list = excluded_functions demande une liste

## Library: worktree/external
worktree-external-map-was-changed-again = La carte a de nouveau été modifiée après la fusion
worktree-external-map-backup-from-before = La sauvegarde de la carte d'avant la fusion ne peut pas être vérifiée
worktree-external-map-backup-from-before-2 = La sauvegarde de la carte d'avant la fusion est illisible
worktree-external-original-map-s-binding = La liaison de la carte d'origine ne peut pas être vérifiée
worktree-external-map-backup-from-before-3 = La sauvegarde de la carte d'avant la fusion ne correspond pas à l'enregistrement de répartition
worktree-external-external-map-can-t = La carte externe ne peut pas être verrouillée
worktree-external-map-from-before-revert = La carte d'avant l'annulation ne peut pas être mise de côté
worktree-external-restoring-map-backup-can = La restauration de la sauvegarde de la carte ne peut pas être préparée
worktree-external-map-backup-can-t = La sauvegarde de la carte ne peut pas être restaurée
worktree-external-restored-map-can-t = La carte restaurée ne peut pas être vérifiée
worktree-external-restored-map-s-content = Le contenu de la carte restaurée doit être revérifié
worktree-external-map-folder-missing = Le dossier de la carte est manquant
worktree-external-external-map-changed-during = La carte externe a changé pendant la comparaison
worktree-external-map-difference-output-missing = La sortie des différences de carte est manquante
worktree-external-external-map-comparison-failed = La comparaison de la carte externe a échoué, ou son contenu a changé
worktree-external-map-name-missing = Le nom de la carte est manquant
worktree-external-external-map-s-binding = La liaison de la carte externe a changé
worktree-external-external-map-s-review = La fiche de vérification de la carte externe a expiré ; revérifiez
worktree-external-external-map-s-content = Le contenu de la carte externe ne correspond pas à la confirmation
worktree-external-original-map-changed-before = La carte d'origine a changé avant l'enregistrement

## Library: board
board-archmap-task-root-must = ARCHMAP_TASK_ROOT doit être un chemin absolu
board-task-folder-can-t = Le dossier de la tâche n'est pas utilisable
board-task-folder-must-be = Le dossier de la tâche doit être hors de l'espace de travail d'origine
board-dispatch-lock-path-out = Le chemin du verrou de répartition est hors limites
board-another-dispatch-review-being = Une autre vérification de répartition est en cours de confirmation ; réessayez : { $e }
board-waiting-for-phase-start = En attente du démarrage de la phase
board-run-state-recorded-current = État d'exécution enregistré ; le processus actuel ne l'a pas vérifié
board-self-reported-activity-current = Activité déclarée par l'agent ; le processus actuel ne l'a pas vérifiée
board-task-map-missing = La carte de la tâche est manquante
board-task-workspace-missing = L'espace de travail de la tâche est manquant
board-task-folder-can-t-2 = Le dossier de la tâche est illisible : { $e }
board-task-folder-can-t-3 = Le dossier de la tâche est inaccessible : { $e }
board-task-entry-can-t = Une entrée de tâche est illisible : { $e }
board-text = { $id } : { $e }
board-task-folder-s-link = Le lien du dossier de la tâche est hors limites
board-task-metadata-out-bounds = Les métadonnées de la tâche sont hors limites
board-task-map-isn-t = La carte de la tâche n'est pas dans le worktree enregistré
board-task-round-file-out = Le fichier de tour de la tâche est hors limites

## Library: context
context-bytes = { $label } { $bytes } octets
context-what-would-be-sent = L'envoi ferait { $total } octets, au-delà de la limite de { $LIMIT } octets ({ $breakdown }). Choisissez moins d'étapes ou de fichiers et réessayez.
context-attachment-looks-like-holds = La pièce jointe « { $join } » semble contenir un secret ; confirmez avant l'envoi.
context-text = {" "}», «{" "}
context-untitled = Sans titre
context-selected-map-steps-are = Les étapes de carte sélectionnées ne sont plus valides
context-text-2 = { $direction } de { $from } · { $id } { $title }
context-attachment = { $label } (pièce jointe { $index })
context-attachment-can-t-be = La pièce jointe « { $label } » est illisible : { $error }

## Library: map_edit
map-edit-path-can-t-be = Le chemin ne peut pas être écrit en UTF-8
map-edit-user-data-folder-can = Le dossier des données utilisateur est introuvable
map-edit-workspace-mismatch-task-bound = WORKSPACE_MISMATCH : la tâche n'est liée qu'à son propre worktree
map-edit-workspace-mismatch-edit-commands = WORKSPACE_MISMATCH : les commandes de modification ne sont liées qu'à la carte de la tâche actuelle
map-edit-workspace-mismatch-only-task = WORKSPACE_MISMATCH : seule la carte de la tâche peut être écrite
map-edit-needs-non-empty-text = { $label } demande un texte non vide
map-edit-needs-list-text = { $label } demande une liste de textes
map-edit-map-needs-object = La carte demande un objet
map-edit-history-needs-list = history demande une liste
map-edit-question-already-has-another = La question a déjà une autre réponse
map-edit-map-was-switched-or = La carte a été changée ou modifiée ; rouvrez-la
map-edit-map-path-has-no = Le chemin de la carte n'a pas de dossier parent
map-edit-map-changed-while-editing = La carte a changé pendant la modification

## Library: proposal/approval
proposal-approval-task-map-missing = La carte de la tâche est manquante
proposal-approval-task-worktree-missing = Le worktree de la tâche est manquant
proposal-approval-approval-record-from-current = L'enregistrement d'approbation de l'espace de travail actuel est introuvable
proposal-approval-proposal-has-newer-version = La proposition a une version plus récente ou a été retirée ; revérifiez-la
proposal-approval-do-difference-doesn-t = La différence de la liste à faire ne correspond pas à l'élément approuvé d'origine
proposal-approval-do-target-doesn-t = La cible de la liste à faire ne correspond pas au périmètre approuvé
proposal-approval-map-has-no-stages = La carte n'a pas de sections
proposal-approval-object-or-its-stage = L'objet ou sa section ne correspond pas
proposal-approval-differs-from-what-was = { $field } diffère de ce qui a été approuvé
proposal-approval-approved-relation-missing = La relation { $field } approuvée { $text } est manquante
proposal-approval-step-still-in-use = L'étape est encore utilisée, ou la destination du retrait ne correspond pas
proposal-approval-stage-handoff-doesn-t = Le passage de la section ne correspond pas
proposal-approval-flow-differs-from-what = Le flux diffère de ce qui a été approuvé
proposal-approval-unknown-approval-operation = Opération d'approbation inconnue
proposal-approval-checked = Vérifié

## Library: anchors
anchors-source-check-didn-t = La vérification de la source n'a pas trouvé le fichier
anchors-settings-format-has-no = Le format des réglages n'a pas d'adaptateur
anchors-setting-repeated-or-doesn = Le réglage est répété ou n'existe pas
anchors-checked-file-location-or = Emplacement du fichier ou clé de réglage vérifié
anchors-not-enough-coverage-confirm = Couverture insuffisante pour confirmer la définition
anchors-several-definitions-match = Plusieurs définitions correspondent
anchors-candidate-has-no-separate = Le candidat n'a pas de preuve distincte de déplacement ou de renommage
anchors-original-signature-gone-overload = La signature d'origine a disparu ; l'identité de la surcharge doit être confirmée
anchors-language-or-fingerprint-version = Le langage ou la version de l'empreinte ne correspond pas
anchors-fingerprint-baseline-used-missing = L'empreinte utilisée par la base est manquante
anchors-only-definition-was-found = Seule la définition a été trouvée ; la correspondance de l'implémentation n'est pas confirmée
anchors-checked-against-definition-available = Vérifié par rapport à la définition et aux empreintes disponibles
anchors-older-code-location-not = { $c } · un ancien emplacement du code, pas encore migré
anchors-anchors-must-be-array = anchors doit être un tableau
anchors-repeated-anchor-or-code = Une ancre répétée, ou code est en conflit avec la projection des ancres

## Library: evidence
evidence-workspace-file-can-t = Le fichier de l'espace de travail est introuvable
evidence-needs-non-empty-text = { $key } demande un texte non vide
evidence-junit-xml-isn-t = Le XML JUnit est mal formé : { $e }
evidence-needs-junit-testsuite-testsuites = Demande un testsuite/testsuites JUnit
evidence-testcase-name-needs-non = testcase.name demande un texte non vide
evidence-evidence-file-doesn-t = Le fichier de preuve n'existe pas
evidence-interface-module-doesn-t = Le module d'interface n'existe pas
evidence-not-valid-kind-evidence = Type de preuve non valide
evidence-source-changed-while-reading = La source a changé pendant la lecture de la preuve
evidence-map-changed-check-module = La carte a changé ; revérifiez le module.
evidence-question-isn-t-in = La question n'est pas dans cet espace de travail
evidence-decision-record-can-t = L'enregistrement de décision est introuvable

## Library: worktree
worktree-dispatch-needs-clean-git = La répartition demande un espace de travail Git propre ; créez un commit ou mettez les modifications de côté (stash) d'abord.
worktree-git-operation-in-progress = Une opération Git est en cours ({ $state }). Vérifiez git status avant de continuer.
worktree-needs-root-folder-git = Demande le dossier racine d'un espace de travail Git
worktree-external-name-collision = Le fichier modifié @external-map du dépôt porte le même nom que le marqueur de la carte externe. Laissez ce fichier inchangé pour cette tâche.
worktree-map-isn-t-committed = La carte n'est pas commitée dans Git
worktree-task-folder-must-be = Le dossier de la tâche doit être hors de l'espace de travail
worktree-git-path-too-long = Git pour Windows ne peut pas ouvrir le répertoire de travail à cet emplacement. Choisissez un chemin plus court pour les données des tâches.
worktree-map-path-has-no = Le chemin de la carte n'a pas de nom de fichier
worktree-original-branch-changed-during = La branche d'origine a changé pendant la répartition ; le worktree est conservé dans { $folder }
worktree-git-snapshot-failed = L'instantané Git a échoué : { $from_utf8_lossy }
worktree-task-folder-path-isn = Le chemin du dossier de la tâche n'est pas en UTF-8
worktree-not-valid-git-object = Identifiant d'objet Git non valide

## Library: preview
preview-proposal-s-target-stage = La section cible de la proposition n'existe pas
preview-nodes-needs-list = nodes demande une liste
preview-flow-needs-list = Le flux demande une liste
preview-unknown-proposal-operation = Opération de proposition inconnue
preview-task-map-path-missing = Le chemin de la carte de la tâche est manquant
preview-approved-proposal-version-can = La version approuvée de la proposition est introuvable
preview-file-has-no-function = Ce fichier n'a aucune définition de fonction vérifiable
preview-static-call-graph-covers = Le graphe d'appels statique a ses limites ; la répartition à l'exécution et les définitions extérieures peuvent manquer
preview-preview-includes-unknown-id = L'aperçu contient un identifiant inconnu

## Library: repo_group/git
repo-group-git-already-exists-choose-another = { $into } existe déjà ; choisissez un autre dossier.
repo-group-git-branch-name-isn-t = Le nom de branche n'est pas correct.
repo-group-git-git-can-t-be = Git est introuvable : { $e }
repo-group-git-cloning-didn-t-succeed = Le clonage n'a pas réussi : { $from_utf8_lossy }
repo-group-git-checking-for-updates-didn = La recherche de mises à jour n'a pas réussi : { $from_utf8_lossy }
repo-group-git-git-s-answer-can = La réponse de Git est illisible : { $counts }
repo-group-git-you-have-uncommitted-changes = Vous avez des modifications non commitées ; commitez-les avant de récupérer les nouveaux commits.
repo-group-git-branch-has-no-remote = Cette branche n'a pas de branche distante, il n'y a donc rien d'où tirer.
repo-group-git-both-sides-have-new = Les deux côtés ont de nouveaux commits ; fusionnez-les dans Git. La fusion n'est pas automatique.

## Library: board/native
board-native-task-record-out-bounds = L'enregistrement de la tâche est hors limites
board-native-original-map-path-missing = Le chemin de la carte d'origine est manquant
board-native-worktree-path-missing = Le chemin du worktree est manquant
board-native-task-worktree-or-map = Le worktree ou la carte de la tâche est hors limites
board-native-not-valid-task-number = Numéro de tâche non valide
board-native-dispatch-number-or-role = Le numéro de répartition ou l'enregistrement de rôle n'est pas valide

## Library: overlay
overlay-outside-agent = Agent extérieur
overlay-works-in-workspace-as = Travaille dans cet espace de travail (selon l'agent)
overlay-active-in-workspace = Actif dans cet espace de travail
overlay-has-open-question-waiting = A une question ouverte, en attente de confirmation

## Library: repo_group/system
repo-group-system-maybe = Peut-être : { $kind } { $key }
repo-group-system-system-map = Carte du système
repo-group-system-system-map-links-between = Carte du système de { $parts_count ->
    [one] { $parts_count } dépôt
   *[other] { $parts_count } dépôts
} : { $join }. Les liens entre dépôts sont déduits du code ; ceux marqués « Peut-être » ne sont pas certains.

## Library: agents/catalog
agents-catalog-model-list-too-large = La liste des modèles est trop grande
agents-catalog-looking-up-model-list = La consultation de la liste des modèles a échoué { $status }
agents-catalog-claude-didn-t-answer = Claude n'a pas répondu à la demande de contrôle du modèle
agents-catalog-model-list-isn-t = La liste des modèles n'a pas le bon format
agents-catalog-client-returned-no-models = Le client n'a renvoyé aucun modèle à choisir

## Library: app_state
app-state-older-version-s-data = Le dossier de données de l'ancienne version doit être un chemin absolu
app-state-older-version-s-local = Le dossier de données local de l'ancienne version est introuvable
app-state-older-project-preferences-need = Les anciennes préférences du projet demandent un objet JSON
app-state-older-recent-projects-list = L'ancienne liste des projets récents n'est pas valide

## Library: lib
lib-workspace-mismatch-source-folder = WORKSPACE_MISMATCH : le dossier source est hors du worktree lié

## Library: agents/mod
agents-confinement-not-contained = Le bac à sable de Codex n'a pas réussi la vérification sur cet ordinateur, donc rien n'a été lancé ({ $mode } : { $seen }). Mettez Codex à jour et réessayez. Sous Linux, vérifiez aussi que le système autorise Codex à utiliser son bac à sable bubblewrap.
agents-confinement-not-stopped = Coevon n'a pas pu confirmer sur cet ordinateur que l'arrêt termine aussi les programmes laissés en arrière-plan, donc rien n'a été lancé. Mettez Codex à jour et réessayez.
agents-mod-role-uses-read-only = Ce rôle utilise un accès en lecture seule au worktree
agents-mod-external-task-map-must = Une carte de tâche externe doit être la copie du service d'arrière-plan dans un dossier de tâche qui lui est propre

## Library: change_diff/batch
change-diff-batch-git-path-incomplete = Le chemin Git est incomplet
change-diff-batch-new-path-rename-missing = Le nouveau chemin du renommage est manquant

## Library: anchors/confirm
anchors-confirm-chosen-anchor-couldn-t = L'ancre choisie n'a pas pu être vérifiée

## Library: anchors/bind
anchors-bind-enter-full-symbol-name = Saisissez le nom complet du symbole

## Library: redact
redact-credentials-hidden = [identifiants masqués]

## Library: repo_group/file
repo-group-file-repository = Dépôt

## Library: repo_group/compare
repo-group-compare-step-no-longer-on = Cette étape n'est plus sur la carte.

## Library: change_diff
change-diff-parsing-was-cancelled = L'analyse a été annulée

## Library: assembly/take
assembly-take-isn-t-on-map = { $id } n'est pas sur la carte

## Library: assembly/plan
assembly-plan-new-project-s-map = La carte du nouveau projet n'a pas le bon format
assembly-plan-there-s-no-such = Cette section n'existe pas
assembly-plan-only-ways-use-are = Les seuls usages possibles sont : tel quel, retravaillé et référence seulement
assembly-plan-new-project-s-map-2 = La carte du nouveau projet n'a pas de { $step }
assembly-plan-wasn-t-added-from = { $step } n'a pas été ajouté depuis un autre dépôt

# Team collaboration
menu-team = Travail en équipe
nav-team = Équipe
nav-team-tip = Configurer l’équipe et suivre les exécutions
collab-config = Configuration
collab-runs = Exécutions
collab-template = Modèle
collab-template-plan = Planifier + réaliser + relire
collab-template-lead = Responsable + deux exécutants
collab-template-cross = Réalisation + revue croisée
collab-template-solo = Solo
collab-apply = Appliquer le modèle
collab-replace = Remplacer l’équipe ?
collab-replace-said = Cela remplace l’équipe et les modifications non enregistrées.
collab-import = Importer l’équipe
collab-export = Exporter l’équipe
collab-save = Enregistrer l’équipe
collab-validate = Vérifier la configuration
collab-add-member = Ajouter un membre
collab-add-edge = Ajouter une relation
collab-member = Membre
collab-name = Nom
collab-role = Description du rôle
collab-role-plan = Planifier et synthétiser
collab-role-implement = Réaliser
collab-role-review = Relire
collab-role-second = Réaliser la seconde tâche
collab-client = Agent
collab-model = Modèle
collab-effort = Effort de raisonnement
collab-default = Par défaut
collab-permission = Autorisation
collab-ro = Lecture seule
collab-ws = Peut modifier
collab-read-only-reason = Claude et Antigravity sont en lecture seule et ne voient que les éléments qui leur sont fournis ; seul Codex peut modifier les fichiers dans une copie isolée.
collab-allow = Chemins autorisés (un par ligne)
collab-deny = Chemins interdits (un par ligne)
collab-maxseconds = Durée limite (secondes)
collab-maxtokens = Limite de jetons (facultatif)
collab-maxactions = Limite d’actions (facultatif)
collab-entry = Entrée
collab-set-entry = Définir comme entrée
collab-delete-member = Supprimer le membre
collab-map-scope = Utiliser la sélection de la carte
collab-relation = Type de relation
collab-from = De
collab-to = Vers
collab-assign = Attribuer
collab-handoff = Transmettre
collab-review = Contrôler
collab-rework = Reprendre
collab-reverse = Inverser
collab-delete-edge = Supprimer la relation
team-send = Confier à l’équipe

# Team validation and runs
collab-issue-empty = Ce champ ne peut pas être vide.
collab-issue-scope = Un membre autorisé à écrire doit avoir un chemin non interdit.
collab-issue-positive = La limite doit être positive.
collab-issue-path = Utilisez des chemins relatifs au dépôt ou des motifs génériques.
collab-issue-unreachable = Ce membre est inaccessible depuis l’entrée ; ajoutez une relation.
collab-issue-member = Choisissez un membre existant.
collab-issue-writer = L’entrée doit atteindre un membre autorisé à écrire.
collab-issue-edge = Une relation ne peut être réflexive ni dupliquée.
collab-issue-review = Ce membre nécessite une relation de revue.
collab-issue-invalid = Vérifiez les champs signalés de l’équipe.
collab-file-error = Impossible de lire ou écrire le fichier d’équipe.
collab-no-runs = Aucune exécution
collab-ready = Préparation
collab-running = En cours
collab-awaitingconfirmation = En attente de confirmation
collab-merging = Fusion en cours
collab-merged = Fusionné
collab-blocked = Bloqué
collab-failed = Échec
collab-stopped = Arrêté
collab-stop = Arrêter
collab-merge = Fusionner…
collab-merge-confirm = Confirmer la fusion ?
collab-merge-said = Les modifications proposées ne seront intégrées à votre branche qu’après confirmation.
collab-accepted = Modifications acceptées
collab-rejected = Modifications hors périmètre rejetées
collab-directory-changed = Votre répertoire a changé pendant l’exécution
collab-pair-limit = Limite d’allers-retours atteinte ; tâche renvoyée
collab-usage = Utilisation
collab-input-tokens = Jetons d’entrée
collab-output-tokens = Jetons de sortie
collab-unknown = Inconnu
collab-hidden = (masqué)
collab-summary = Modifications candidates
collab-map-steps = Étapes de carte concernées

# Team error messages
collab-team-client-unavailable = Cet agent est indisponible : il n’est pas installé, connecté ou n’a pas réussi les vérifications.
collab-team-config-invalid = Configuration d’équipe invalide
collab-team-disabled = Le travail en équipe est désactivé
collab-team-busy = L’équipe traite une autre opération
collab-team-brief-empty = Sélectionnez des tâches ou saisissez un brief
collab-team-project-required = Ouvrez d’abord un projet
collab-team-candidate-moved = Le candidat a changé ; vérifiez à nouveau
collab-team-checkout-dirty = Votre répertoire contient des modifications ; fusion refusée
collab-team-confirmation-mismatch = La confirmation est périmée ; confirmez à nouveau
collab-team-target-moved = La branche cible a changé ; fusion refusée
collab-team-not-awaiting-confirmation = Cette exécution n’attend pas de confirmation
collab-team-action-limit = Limite d’actions atteinte
collab-team-token-limit = Limite de jetons atteinte
collab-team-member-timeout = Durée limite du membre atteinte
collab-team-deadline = Durée limite de l’équipe atteinte
collab-team-handoff-limit = Limite de transmissions atteinte
collab-team-pair-limit = Limite d’allers-retours atteinte
collab-team-stopped = Exécution arrêtée
collab-team-agent-blocked = Membre bloqué
collab-team-agent-error = Erreur d’exécution du membre
collab-team-agent-failed = Le membre n’a pas terminé la tâche
collab-team-handoff-invalid = Transmission invalide
collab-team-route-invalid = La transmission ne suit pas les relations de l’équipe
collab-team-review-required = Les modifications nécessitent une revue
collab-team-interrupted = Exécution interrompue
collab-team-git-error = Échec de l’opération sur le dépôt
collab-team-io-error = Impossible de lire ou écrire les données
collab-team-store-error = Échec du stockage de l’équipe
collab-team-isolation-unverified = Impossible de confirmer l’isolement de la copie de travail ; le travail n’a pas commencé.
collab-team-round-changed = Le répertoire du tour a changé de façon inattendue
collab-team-session-mismatch = Le membre n’a pas pu reprendre son travail précédent.
collab-team-state-invalid = L’état de l’exécution interdit cette action
collab-team-redacted = Contenu masqué
collab-team-server = Le service d’équipe n’a pas terminé l’action

# Team editing feedback
collab-run-label = Exécution
collab-require-review = Revue obligatoire après travail
collab-saved = Équipe enregistrée

# Team timeline
collab-selected-run = Exécution sélectionnée
collab-seconds = Secondes
collab-actions = Actions

# Team rounds
collab-round = Tour

# Team file export
collab-save-before-export = Enregistrez l’équipe avant de l’exporter.

# Template member names
collab-name-lead = Planificateur
collab-name-implement = Exécutant
collab-name-review = Réviseur
collab-name-second = Second exécutant

# Team returned work
collab-returned = Le travail a été renvoyé à un membre

collab-merge-accept = Confirmer la fusion

collab-project-storage = Les équipes sont enregistrées par projet dans les données propres à l'application, pas dans le dépôt.

collab-issue-member-id = Un membre est en double ou non reconnu ; ajoutez-le à nouveau.

collab-issue-version = Cette configuration d’équipe provient d’une version non prise en charge.

collab-issue-worktree = Le travail doit se faire dans une copie isolée.

collab-issue-confirmation = Une personne doit confirmer avant la fusion.

collab-issue-file = Ce fichier de configuration d’équipe ne peut pas être lu.

collab-issue-field = Le contenu ou le format de ce champ est incorrect.

collab-send-title = Confier à l’équipe ?

collab-send-confirm = Confirmer et démarrer

collab-send-members = Membres de l’équipe pour ce travail

collab-send-brief = Aperçu du brief

collab-send-branch = L’équipe travaille sur une branche séparée. Votre branche ne change qu’après votre confirmation de la fusion.

collab-send-cost = Ce travail utilisera votre quota d’agents.

collab-send-changed = Le projet ou l’équipe a changé. Vérifiez et confirmez à nouveau.

collab-round-task = Tâche de ce tour

collab-round-handoff = À qui le travail a été transmis et pourquoi

collab-round-result = Résultat du tour

collab-round-title = Tour { $number } · { $name } ({ $agent })
collab-team-config-changed = L’équipe a changé. Vérifiez et confirmez à nouveau.
collab-round-return-task = Synthétiser le travail et renvoyer le résultat
collab-discarded = Abandonnée
collab-discard = Abandonner…
collab-discard-confirm = Abandonner cette exécution ?
collab-discard-details = La branche de tâche et les copies de travail de cette exécution seront supprimées, y compris leurs modifications non commitées. L’historique de l’exécution, les événements et les correctifs hors périmètre seront conservés.
collab-discard-accept = Abandonner l’exécution
collab-discard-dirty = Une copie de travail contenait des modifications non commitées lors de sa suppression.

# 收尾一：审图修正（界面）
flow-module-link = { $how } { $module }
flow-verb-receive = reçoit
flow-verb-read = lit
flow-verb-write = écrit
flow-verb-configure = configure
flow-verb-use = utilise
flow-verb-interrupt = déclenchée par l’interruption de
section-summary = { $name } : { $summary }
section-collapse = réduire
section-expand = développer
section-tip = { $summary } ({ $action })
section-tip-shortcut = { $summary } ({ $action }, Alt+{ $number })
decision-review-phase = Valider cette phase
review-method-manual = Valider à la main
legend-loop = Boucle
search-short = Rechercher
selection-ask-button = Demander
unit-byte = o
unit-kb = ko
unit-mb = Mo
neighbour-none = Aucune
neighbour-no-previous = Aucune étape précédente
neighbour-no-next = Aucune étape suivante
model-effort-phrase = effort { $name }
delivery-note-delivered = Livrée
delivery-note-pending = Pas encore livrée
review-evidence-passed = Réussies
review-evidence-returned = Renvoyées
tests-none = Aucun
acceptance-none = Aucune
redline-passed = Réussie
redline-expired = Obsolète
test-expired = Obsolète
phase-delivered-awaiting-review = Livrée, en attente de validation
redlines-all-passed = { $total ->
    [one] Réussie
   *[other] Toutes les { $total } ont réussi
}
redlines-count-passed = { $passed } sur { $total } réussies
changed-files-outside = { $files }, avec des changements hors périmètre
role-name-frontend = Front-end
role-name-design = Conception
pin-breakdown = Épingler le découpage technique pour qu'il reste ouvert quand d'autres onglets s'ouvrent
pane-toggle-name = Panneau de droite : propriétés et discussion
pane-toggle-tip = Panneau de droite : propriétés et discussion (Ctrl+I)
redline-failed = Échouée
redline-unverified = Non vérifiée
decision-start-phase = Vous pouvez démarrer cette phase

first-map-context-startup = initialisation
first-map-step-startup = Appelée au démarrage par { $macro }
first-map-step-registered = Enregistrée via { $member } pour être appelée de l’extérieur
first-map-step-assigned = Affectée au champ { $field } dans { $owner }
first-map-step-armed = Configurée par { $macro } dans { $owner }
first-map-step-armed-top = Configurée par { $macro } au niveau du fichier
first-map-step-armed-by = Configurée par { $macro }
first-map-step-armed-unnamed = Enregistrée comme fonction de rappel

first-map-step-handed-via = Transmise par { $owner } via { $via }
first-map-step-handed-argument = Passée en argument à { $via } dans { $owner }
first-map-step-handed-value = Transmise comme pointeur de fonction par { $owner }
drill-hands-to = Transmet le contrôle à
drill-handed-from = Reçoit le contrôle de
first-map-step-exported = Exportée via { $macro }. Aucun appelant trouvé dans le projet

drill-no-direct-caller = Aucun appelant direct
drill-no-direct-callee = Aucun appel direct ici
drill-handoff-via = via { $via }
drill-handoff-guess = Cible possible selon le type
drill-handoff-lines = Les pointillés indiquent un transfert
drill-handoff-counts = Transfert reçu de { $from ->
    [one] { $from } fonction
   *[other] { $from } fonctions
} · transfert vers { $to ->
    [one] { $to } fonction
   *[other] { $to } fonctions
}
drill-handoff-pointer = Pointeur de fonction
drill-direct-lines = Les traits pleins indiquent un appel
drill-by-type = Par type
drill-type-lines = Les lignes de points indiquent un transfert possible selon le type
drill-unreviewed-links = Ces liens sont déduits du code et personne ne les a encore vérifiés
drill-brief-function = Fonction

signals-title = Diagnostic
signals-input = Pile d’appels, URL, libellé, erreur ou clé d’état
signals-help = Laisser vide pour voir les risques. Un nombre de commits remplace les 7 derniers jours. Analyse locale. Retirer les données privées.
signals-week = 7 jours
signals-window = De 1 à 500 commits hors fusions
signals-find = Rechercher
signals-focus = Analyser la sélection
signals-clear = Effacer la couche
signals-pin = Afficher sur la carte
signals-noise = Trames externes
signals-count = Fichiers { $files } · Sites { $nodes } · Trames externes filtrées { $noise }
signals-legend = Rouge pour la pile, vert pour les fichiers modifiés, jaune pour les oublis possibles, violet pour les risques. Les pointillés indiquent des pistes.
signals-nogit = Historique Git indisponible.
signals-history = Commits analysés { $count }. Modifications groupées exclues { $bulk }.
signals-limited = Couverture partielle. Vérifier le code.
signals-missing = Oubli possible · Modifié → À vérifier
signals-empty = Aucun résultat. Essayer un chemin relatif avec ligne ou un texte plus court.
signals-state = État partagé · Écritures et lectures
signals-read = Lecture
signals-write = Écriture
signals-recent = Commits récents du fichier
signals-emptycatch = Gestionnaire d’exception vide
signals-resource = Plus d’acquisitions que de libérations. Vérifier le propriétaire.
signals-earlyexit = Une sortie anticipée peut empêcher la libération des ressources
signals-untested = Aucun test repéré · Appelants
signals-candidate = Nom identique
signals-frame = Trame suivante
signals-shared = État partagé
signals-emit = Émission
signals-on = Écoute
signals-publish = Publication
signals-subscribe = Abonnement
signals-api = Route API
signals-request = Requête
signals-page = Page
signals-event = Événement
signals-topic = Sujet
signals-env = Variable d’environnement
signals-message = Message entre processus
signals-probe = Sonde isolée · Sélectionner les fonctions ci-dessous
signals-watch = Relever les entrées et sorties
signals-program = Chemin absolu de Python ou Node.js
signals-entry = Script relatif au dépôt
signals-consent = Utiliser un script fiable dans un dépôt propre. Exécution isolée de 30 s maximum. Les valeurs peuvent être privées. Copie supprimée automatiquement.
signals-required = Sélectionner 1 à 16 fonctions et les deux chemins.
signals-run = Confirmer et exécuter en isolation
signals-success = Réussi, copie supprimée · Échantillons
signals-failed = Échec, copie supprimée · Échantillons
signals-missed = Aucun retour ni exception relevé

boundary-title = Tests aux limites
boundary-select = Maintenez Maj enfoncée et faites glisser pour sélectionner les fonctions à tester
boundary-help = Sélectionnez de 1 à 16 fonctions pour tester les nombres négatifs, zéro, les valeurs nulles autorisées et les limites de type, sans script.
boundary-summary = Total · Réussis { $passed } · Échecs { $failed } · À vérifier { $review } · Non exécutés { $blocked }
boundary-cleaned = Copies temporaires supprimées
boundary-generator-local = Génération locale
boundary-generator-empty = Aucun ajout de l’agent. Règles locales utilisées.
boundary-generator-fallback = Agent indisponible ou réponse invalide. Règles locales utilisées.
boundary-generator-agent = Cas ou résultats attendus proposés par l’agent
boundary-input = Entrée
boundary-expected = Attendu
boundary-actual = Obtenu
boundary-failed = Échec
boundary-passed = Réussi
boundary-review = À vérifier
boundary-blocked = Non exécuté
boundary-negative = Négatif
boundary-zero = Zéro
boundary-null = Valeur nulle
boundary-minimum = Minimum
boundary-maximum = Maximum
boundary-cases = Autres cas
boundary-unsupported = Fonctions de module Python et Node.js, fonctions entières simples C/C++ et Rust et conversions IIO rescale. Signatures incompatibles, surcharges et noms sensibles ignorés.
boundary-git = Analysez d’abord un projet Git ayant au moins un commit.
boundary-skipped = Aucune fonction admissible
boundary-compare = Tester aussi le commit parent pour comparer les résultats
boundary-agent = Demander à l’agent de proposer des cas et des résultats attendus
boundary-provider = Le modèle sélectionné recevra du code du projet et pourra consommer des crédits. Décochez pour générer les tests localement.
boundary-local = Aucun modèle sélectionné. Règles locales utilisées.
boundary-runtime = Interpréteurs et compilateurs · détection ou sélection
boundary-consent = Utilisez un dépôt fiable sans modifications. Chaque compilation ou exécution a une limite de 30 s. Les résultats peuvent contenir des données privées.
boundary-count = Sélectionnez de 1 à 16 fonctions.
boundary-running = Génération et exécution des tests, puis nettoyage automatique…
boundary-run = Générer et exécuter les tests
boundary-basis-previous = Commit parent
boundary-basis-agent = Résultat prévu par l’agent, à vérifier
boundary-basis-type = Type de retour déclaré
boundary-basis-test = Assertion existante
boundary-basis-unknown = Résultat attendu inconnu. Seule la valeur obtenue est enregistrée.
boundary-error-runtime = Interpréteur introuvable. Sélectionnez-le manuellement.
boundary-error-load = Impossible de charger la fonction ou le module. Vérifiez les dépendances.
boundary-error-timeout = Délai d’appel dépassé
boundary-error-output = Résultat absent ou invalide
boundary-extra = Cas de l’agent
boundary-skip-count = Fonctions ignorées { $count }
boundary-native = Clang pour C/C++, rustc pour Rust. Les tests couvrent les signes, les dépassements et la division par zéro. Les conversions IIO se font sans accès au matériel.
boundary-tools = Sélectionnez python, node, clang, clang++ ou rustc.
boundary-basis-checked = Test aux limites. Vérifiez le domaine des entrées.
boundary-basis-iio = Règles de conversion IIO · calcul entier indépendant
boundary-guarded = Traiter la valeur sans exception non gérée ni erreur arithmétique
boundary-positive = Positif
boundary-minneg = Minimum avec −1
boundary-product = Maximum avec 2
boundary-fixed = Échelle en virgule fixe
boundary-sign = Inversion du signe
boundary-divzero = Division par zéro
boundary-overflow = Dépassement d’entier
boundary-conversion = Bouclage ou conversion d’entier, à vérifier
boundary-shift = Décalage invalide
boundary-nullaccess = Déréférencement nul
boundary-panic = Exception non gérée
boundary-error-clang = Clang introuvable. Sélectionnez clang.
boundary-error-rustc = Compilateur Rust introuvable. Sélectionnez rustc.
boundary-error-compile = Échec de compilation. Vérifiez les dépendances, en-têtes et compilateur.
boundary-error-link = Échec d’édition de liens. Vérifiez le SDK Windows, le runtime C et l’éditeur de liens.
boundary-error-process = Arrêt inattendu du processus de test
boundary-signs = Combinaisons de signes
boundary-guard-count = { $count } échecs concernent la protection aux limites. Vérifiez les entrées admises.

## Command line on macOS and Linux
paths-not-absolute = { $name } doit être un chemin absolu (commençant par /).
paths-no-home = Dossier personnel introuvable. Définissez HOME, ou indiquez dans COEVON_HOME le dossier où Coevon doit garder ses fichiers.
paths-cannot-create = Impossible de créer le dossier { $path } : { $error }
cbm-no-build = Coevon n'a pas de lecteur de code pour cette plateforme ({ $platform }) ; il ne peut donc pas lire le code ici. Plateformes prises en charge : macOS (arm64, x86_64), Linux (x86_64, arm64) et Windows (x64).
cbm-missing = Lecteur de code (CBM { $platform } 0.9.0) introuvable ; il doit se trouver ici : { $path }. Indiquez son chemin dans COEVON_CBM, ou relancez l'installation : { $install }
cbm-not-executable = Le lecteur de code { $path } (CBM { $platform } 0.9.0) ne peut pas s'exécuter : il n'a pas le droit d'exécution. Rendez-le exécutable avec chmod +x, ou relancez l'installation : { $install }
cbm-unverified = { $path } n'est pas le lecteur de code fixé par Coevon (CBM { $platform } 0.9.0) ; par sécurité, il n'a pas été lancé. Si la variable COEVON_CBM ou ARCHMAP_CBM est définie, supprimez-la ou faites-la pointer vers le lecteur fixé ; sinon, relancez l'installation : { $install }
open-no-browser = Impossible d'ouvrir un navigateur. Ouvrez la page de la carte dans un navigateur : { $path }

## Shared page (the offline map build --html writes)
viewer-app-name = Carte d'architecture
viewer-title = { $project } — carte d'architecture
viewer-search-placeholder = Rechercher des étapes, interfaces, fichiers ou fonctions
viewer-search-source-placeholder = Rechercher un nom de fichier ou un chemin de dossier
viewer-search = Rechercher
viewer-keys = Raccourcis clavier
viewer-pane-toggle = Afficher ou masquer le volet des propriétés
viewer-pane = Volet des propriétés
viewer-views = Vues
viewer-commands = Commandes
viewer-source = Dossiers source
viewer-functions = Fonctions
viewer-close = Fermer
viewer-splitter = Redimensionner le volet des propriétés
viewer-properties = Propriétés
viewer-pane-close = Fermer le volet des propriétés
viewer-zoom-out = Zoom arrière
viewer-zoom = Zoom
viewer-zoom-in = Zoom avant
viewer-canvas-label = Canevas de la carte : faites glisser pour vous déplacer, Ctrl+molette pour zoomer
viewer-copy-blocked = Le navigateur n'a pas autorisé la copie. Le texte complet est dans l'aperçu à droite ; copiez-le depuis là.
viewer-nav-toggle = Développer ou réduire la navigation
viewer-flow-sub = { $counts }, dans l'ordre d'exécution
viewer-graph-sub = Tous les liens entre sections, étapes et interfaces
viewer-no-modules-yet = Aucune interface importée pour l'instant
viewer-changes-sub-list = { $count ->
    [one] { $count } élément dans la liste de modifications
   *[other] { $count } éléments dans la liste de modifications
}
viewer-changes-sub-history = { $count ->
    [one] { $count } modification récente
   *[other] { $count } modifications récentes
}
viewer-n-stages = { $count ->
    [one] { $count } section
   *[other] { $count } sections
}
viewer-n-steps = { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
}
viewer-n-modules = { $count ->
    [one] { $count } interface
   *[other] { $count } interfaces
}
viewer-n-mods = { $count ->
    [one] { $count } module
   *[other] { $count } modules
}
viewer-n-interfaces = { $count ->
    [one] { $count } interface
   *[other] { $count } interfaces
}
viewer-n-interfaces-short = { $count ->
    [one] { $count } interface
   *[other] { $count } interfaces
}
viewer-n-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
viewer-n-dirs = { $count ->
    [one] { $count } dossier
   *[other] { $count } dossiers
}
viewer-n-items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
viewer-n-functions = { $count ->
    [one] { $count } fonction
   *[other] { $count } fonctions
}
viewer-functions-found = { $count ->
    [one] { $count } fonction
   *[other] { $count } fonctions
}
viewer-n-hops = { $count ->
    [one] { $count } saut
   *[other] { $count } sauts
}
viewer-n-pins = { $count ->
    [one] { $count } broche
   *[other] { $count } broches
}
viewer-n-selected = { $count ->
    [one] { $count } élément sélectionné
   *[other] { $count } éléments sélectionnés
}
viewer-selected = Sélection : { $label } ({ $count ->
    [one] { $count } élément
   *[other] { $count } éléments
})
viewer-nothing-selected = Aucune sélection
viewer-not-tracing = Aucun traçage
viewer-downstream-n = Aval : { $count ->
    [one] { $count } endroit
   *[other] { $count } endroits
}
viewer-upstream-n = Amont : { $count ->
    [one] { $count } endroit
   *[other] { $count } endroits
}
viewer-code-version = Code { $version }
viewer-back-to-overview = Retour à la vue d'ensemble du code
viewer-source-root = Racine du code
viewer-open-flow = Ouvrir le flux
viewer-downstream = Aval
viewer-downstream-tip = Tracer l'aval : ce qu'une modification ici touche
viewer-upstream = Amont
viewer-upstream-tip = Tracer l'amont : d'où viennent ses données et ses conditions
viewer-clear = Effacer
viewer-clear-tip = Effacer la sélection, le traçage et la recherche
viewer-hide-overview = Masquer la vue d'ensemble
viewer-show-overview = Afficher la vue d'ensemble
viewer-fit = Ajuster à la fenêtre
viewer-collapse-stages = Replier par section
viewer-interface-modules = Interfaces
viewer-all-edges = Tous les liens
viewer-all-edges-tip = Les liens entre étapes et interfaces sont normalement estompés
viewer-copy-all = Tout copier ({ $count })
viewer-copy-all-tip = Copier toute la liste de modifications pour votre agent
viewer-clear-list = Vider la liste
viewer-add-to-list = Ajouter à la liste
viewer-add-to-list-tip = Mettre la sélection et la modification rédigée dans la liste de modifications
viewer-copy-order = Copier l'ordre de modification
viewer-main-path = Chemin principal : { $path }
viewer-hands-over = , transmet { $what }
viewer-semi = {" "};{" "}
viewer-colon = {" "}:{" "}
viewer-paren = ({ $text })
viewer-jump-to = Aller à { $name }
viewer-main-path-overview = Vue d'ensemble du chemin principal
viewer-main-path-legend = Chaque bande est une ligne d’exécution ; les flèches portent ce qui est transmis ; les pointillés rouges sont des boucles
viewer-select-stage = Section entière
viewer-select-stage-tip = Sélectionner toutes les étapes de cette section
viewer-open-stage-functions = Voir les fonctions de cette section
viewer-uses-modules = Interfaces utilisées : { $names }
viewer-exit = Sortie : { $exit }
viewer-side-and-base = Chemins annexes et socle
viewer-group-other = Autres
viewer-no-steps = La carte n'a pas encore d'étapes.
viewer-graph-label = Carte : { $counts }
viewer-stage-steps = { $steps } : { $titles }
viewer-name-kind = { $name } ({ $kind })
viewer-no-modules-title = Pas encore d'interfaces
viewer-no-modules-how = Demandez à votre agent d'exécuter { $command } pour les importer depuis CubeMX, un manifeste d'extension ou de plugin, package.json, etc., ou écrivez-les à la main d'après ce que trouve { $scan }.
viewer-import-target = dossier du projet ou fichier de configuration
viewer-irq = IRQ { $priorities }
viewer-used-in-steps = Utilisée dans { $count ->
    [one] { $count } étape
   *[other] { $count } étapes
}
viewer-not-linked = Reliée à aucune étape
viewer-pin-table = Toutes les broches
viewer-col-pin = Broche
viewer-col-signal = Signal
viewer-col-label = Libellé
viewer-col-module = Module
viewer-col-mode = Mode
viewer-sort-hint = cliquez sur un en-tête de colonne pour trier
viewer-change-list = Liste de modifications
viewer-list-empty = La liste est vide
viewer-list-empty-how = Choisissez un endroit dans Flux, Carte ou Interfaces, écrivez comment le modifier, puis choisissez « Ajouter à la liste ».
viewer-list-empty-how-2 = Une fois que vous en avez plusieurs, copiez-les toutes ici pour votre agent.
viewer-item-note = Note de l'élément { $n }
viewer-goals = Objectifs : { $goals }
viewer-move-up = Monter
viewer-move-down = Descendre
viewer-remove = Retirer
viewer-remove-tip = Retirer cet élément
viewer-copy-whole-list = Copier toute la liste ({ $count ->
    [one] { $count } élément
   *[other] { $count } éléments
})
viewer-recent-changes = Modifications récentes
viewer-history-empty = Après avoir modifié le code, votre agent exécute coevon record ; l'enregistrement apparaît ici et les étapes touchées sont marquées « modifiée » sur la carte.
viewer-recent-mark = modifiée
viewer-folder-path = Chemin du dossier actuel
viewer-prev-page = Page précédente
viewer-next-page = Page suivante
viewer-source-no-match = Aucun fichier ni dossier ne correspond.
viewer-search-results = Résultats de recherche
viewer-root-files = Fichiers à la racine
viewer-browse-by-map = Parcourir par groupes de la carte
viewer-file-distribution = Répartition des fichiers
viewer-treemap-hint = La surface indique le nombre de fichiers, sous-dossiers compris · cliquez sur un bloc pour ouvrir son dossier
viewer-files-here = Fichiers ici
viewer-treemap-label = Carte proportionnelle des fichiers par dossier
viewer-open-submap = Ouvrir la carte d'un sous-système
viewer-file-path = Chemin du fichier
viewer-relative-path = Chemin relatif
viewer-copy-relative-path = Copier le chemin relatif
viewer-copied-relative-path = Chemin relatif copié
viewer-copy-path-blocked = Le navigateur n'a pas autorisé la copie ; sélectionnez le chemin du fichier et copiez-le vous-même.
viewer-back-to-folder = Retour à son dossier
viewer-up-one-level = Remonter d'un niveau
viewer-top-folders = Dossiers de premier niveau
viewer-subfolders = Sous-dossiers
viewer-files = Fichiers
viewer-pick-something = Choisissez une étape ou une interface
viewer-pick-how = Maj sélectionne une suite d’étapes ; Ctrl les ajoute une par une.
viewer-pick-how-2 = Clic droit pour tracer, copier ou ajouter à la liste.
viewer-interface-module = Interface
viewer-remove-id = Retirer { $id }
viewer-remove-from-selection = Retirer de la sélection
viewer-prop-code = Code
viewer-prop-state = État
viewer-prop-timing = Cadence
viewer-prop-settings = Paramètres
viewer-prop-records = Enregistrements
viewer-auto-found = Trouvée automatiquement : { $at }
viewer-written-in-map = Écrit dans la carte
viewer-prop-config = Configuration
viewer-prop-irq = Interruptions
viewer-irq-priority = préemption { $priority }
viewer-irq-sub = sous-priorité { $sub }
viewer-prop-via = Via
viewer-prop-used-by = Utilisée par
viewer-prop-match = Noms qui la désignent
viewer-prev-step = Étape précédente
viewer-before-this = Avant cette partie
viewer-next-step = Étape suivante
viewer-after-this = Après cette partie
viewer-reach = Portée
viewer-reach-sub = tracée le long des données et du contrôle
viewer-how-to-change = Comment le modifier
viewer-goals-label = Objectifs
viewer-note-placeholder = Ce qui ne va pas et ce que cela doit devenir (vous pouvez laisser vide et compléter après la copie)
viewer-change-order = Ordre de modification
viewer-goals-pick = Objectifs (plusieurs possibles)
viewer-note = Note
viewer-copy-order-tip = Copier pour votre agent
viewer-add-to-list-later = En réunir plusieurs et les transmettre ensemble
viewer-preview = Aperçu
viewer-copied-order = Ordre de modification copié ; collez-le à votre agent.
viewer-added-to-list = Ajouté à la liste de modifications ({ $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}). Copiez tout depuis Modifications.
viewer-copied-list = Liste de modifications copiée en entier ({ $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}).
viewer-open-functions = Voir ses fonctions
viewer-trace-down = Tracer l'aval
viewer-trace-up = Tracer l'amont
viewer-add-to-change-list = Ajouter à la liste de modifications
viewer-copy-ids = Copier les identifiants
viewer-copied = Copié : { $text }
viewer-copy-code-locations = Copier les emplacements de code
viewer-copied-code-locations = Emplacements de code copiés
viewer-copy-code-location = Copier l'emplacement du code
viewer-copy-x = Copier { $text }
viewer-show-in-flow = Afficher dans Flux
viewer-show-in-modules = Afficher dans Interfaces
viewer-show-in-graph = Afficher sur la Carte
viewer-select-whole-stage = Sélectionner toute la section
viewer-key-esc = Effacer la recherche, le traçage et la sélection ; fermer les menus
viewer-key-move = Passer d'une étape à l'autre
viewer-key-range-keys = Maj+flèches / Maj+clic
viewer-key-range = Sélectionner une suite d'étapes
viewer-key-add-keys = Ctrl+clic / Ctrl+Espace
viewer-key-add = Ajouter un par un
viewer-key-trace = Tracer l'aval / l'amont
viewer-copy-whole-change-list = Copier toute la liste de modifications
viewer-key-f6 = Passer entre navigation, contenu et volet des propriétés
viewer-key-menu-keys = Maj+F10 / touche Menu
viewer-key-menu = Menu contextuel
viewer-key-pan-keys = Carte : glisser / molette
viewer-key-pan = Se déplacer
viewer-key-zoom-keys = Carte : Ctrl+molette, + / -, 0
viewer-key-zoom = Zoomer, ajuster à la fenêtre
viewer-key-drill-in-keys = Double-clic sur une étape
viewer-key-drill-in = Voir les fonctions de l'étape
viewer-key-drill-up = Remonter d'un niveau dans la vue des fonctions
viewer-drill-inferred = déduit du code
viewer-drill-near = beaucoup de fonctions : cette page ne contient que celles de la carte et leurs appelants et appelées les plus proches
viewer-drill-path = Position dans la vue des fonctions
viewer-crumb-map = Carte
viewer-back = Niveau supérieur
viewer-copy-location = Copier l'emplacement
viewer-called-from-n = { $count ->
    [one] Appelée depuis { $count } endroit
   *[other] Appelée depuis { $count } endroits
}
viewer-calls-n = { $count ->
    [one] appelle { $count } fonction
   *[other] appelle { $count } fonctions
}
viewer-shared-helpers = { $count ->
    [one] { $count } fonction utilitaire partagée
   *[other] { $count } fonctions utilitaires partagées
} : appelées de beaucoup d’endroits, donc repliées
viewer-show-more = Afficher { $count } de plus
viewer-not-in-page = { $count ->
    [one] { $count } autre n'est pas dans cette page
   *[other] { $count } autres ne sont pas dans cette page
}
viewer-more-not-drawn = { $count } de plus non dessinées.
viewer-stage-more = Cette section a { $count ->
    [one] { $count } fonction de plus non dessinée
   *[other] { $count } fonctions de plus non dessinées
} ; entrez dans une de ses étapes pour voir toutes ses fonctions.
viewer-step-no-functions = Cette étape n'a pas d'emplacement de code jusqu'à une fonction.
viewer-whole-file = Fichier entier
viewer-whole-file-n = Fichier entier · { $count ->
    [one] { $count } fonction
   *[other] { $count } fonctions
}
viewer-file-more = Ce fichier a { $count ->
    [one] { $count } fonction de plus non dessinée
   *[other] { $count } fonctions de plus non dessinées
} ; vous pouvez les atteindre depuis les fonctions qui les appellent.
viewer-function-gone = Cette page ne contient pas cet emplacement ; le code a peut-être changé.
viewer-belongs-to = Ses étapes
viewer-copy-fn-order-tip = Copier un ordre de modification pour cette fonction, à coller à votre agent
viewer-lines-note = Les lignes sont des appels déduits du code ; personne ne les a relus.
viewer-open-step-functions = Voir les fonctions de cette étape
viewer-first-n = les { $count } premières affichées
viewer-drill-landing = Choisissez une section ou une étape pour voir ses fonctions
viewer-drill-landing-hint = Vous pouvez aussi double-cliquer sur une étape dans Flux, ou taper un nom de fonction dans la recherche.

## Command line: MCP in any project, connecting agents
mcp-open-a-project = Coevon n'a aucun projet à regarder : { $folder } est votre dossier personnel ou la racine d'un disque, que Coevon ne dessine pas. Ouvrez votre agent dans un dossier de projet, ou ajoutez --repo et le dossier du projet à coevon mcp dans ses réglages MCP.
mcp-folder-missing = Le dossier du projet à ouvrir est introuvable : { $folder }
mcp-task-elsewhere = Cet agent travaille sur une tâche et ne peut consulter que le worktree de cette tâche, mais --repo désigne { $folder }.
mcp-draft-note = Cette carte vient d'être dessinée à partir du code. Elle n'est pas enregistrée et, dans cette session, elle peut seulement être consultée. Lancez coevon map dans le projet pour l'enregistrer et l'ouvrir dans votre navigateur.
mcp-draft-tools = (Ce projet n'a pas encore de carte : le premier appel en dessine une à partir du code, ce qui prend de quelques secondes à une minute ; cette session peut seulement la consulter.)
mcp-draft-read-only = Ce projet n'a pas de carte enregistrée : cette session peut seulement consulter, sans suivi, questions ni propositions. Lancez coevon map dans le projet pour enregistrer la carte, puis reconnectez Coevon.
mcp-draft-no-place = Aucun endroit où garder la carte dessinée à partir du code : { $problem }
mcp-config-scope-unsupported = Seul --scope user (vos propres réglages d'utilisateur) est pris en charge pour l'instant, pas { $scope }.
mcp-config-no-program = Coevon ne sait pas où se trouve son propre programme : impossible de l'inscrire dans les réglages.
mcp-config-not-utf8 = Le chemin du programme coevon, { $path }, contient des caractères que les fichiers de réglages ne peuvent pas contenir.
mcp-config-plan-set = Coevon sera connecté à ces agents :
mcp-config-plan-remove = Coevon sera retiré de ces agents :
mcp-config-missing = Introuvable sur cet ordinateur ; ignoré
mcp-config-same = Déjà connecté ; rien à changer
mcp-config-nothing-to-remove = Aucune entrée coevon ; rien à retirer
mcp-config-file = Fichier : { $path }
mcp-config-runs = Exécute : { $command }
mcp-config-manual = Coevon ne peut pas lancer ses commandes à votre place. Lancez-les dans un terminal :
mcp-config-now = Actuellement : { $entry }
mcp-config-now-none = Actuellement : aucune entrée coevon
mcp-config-now-unknown = Actuellement : ses réglages sont illisibles
mcp-config-becomes = Devient : { $entry }
mcp-config-becomes-none = Devient : aucune entrée coevon
mcp-config-codex-no-folder = Le dossier de réglages de Codex { $path } n'existe pas encore. Lancez Codex une fois, puis relancez coevon mcp-config.
mcp-config-not-json = { $path } n'est pas du JSON strict (il contient peut-être des commentaires) : Coevon le laisse tel quel. Ajoutez vous-même l'entrée coevon dans mcpServers.
mcp-config-not-object = { $path } ne ressemble pas aux réglages de Cursor (le niveau supérieur et mcpServers doivent être des objets JSON) : Coevon le laisse tel quel.
mcp-config-not-toml = { $path } n'est pas du TOML que Coevon sait lire (ou son mcp_servers n'est pas une table) : Coevon le laisse tel quel. Corrigez-le d'abord, ou ajoutez vous-même la section coevon.
mcp-config-cannot-read = Impossible de lire { $path } : { $problem }
mcp-config-cannot-write = Impossible d'écrire { $path } : { $problem }
mcp-config-not-text = ce n'est pas un fichier texte
mcp-config-broken-link = { $path } est un lien vers un fichier qui n'existe pas : Coevon le laisse tel quel.
mcp-config-ask = Appliquer ces changements ? [Y/n]
mcp-config-nothing-changed = Rien n'a été changé.
mcp-config-not-terminal = Il n'y a pas de terminal pour confirmer, donc rien n'a été changé. Pour appliquer les changements, relancez avec --yes, ou ajoutez vous-même les réglages ci-dessus.
mcp-config-done = { $client } : connecté.
mcp-config-done-same = { $client } : déjà connecté ; rien n'a changé.
mcp-config-removed = { $client } : coevon retiré.
mcp-config-removed-none = { $client } : aucune entrée coevon ; rien à retirer.
mcp-config-skipped = { $client } : introuvable sur cet ordinateur ; ignoré.
mcp-config-do-yourself = { $client } : Coevon ne peut pas lancer ses commandes à votre place. Lancez-les dans un terminal :
mcp-config-left = { $client } : { $why }
mcp-config-claude-failed = Claude Code n'a pas accepté le réglage : { $problem }
mcp-config-backup = L'ancien fichier est sauvegardé dans { $path }
mcp-config-restart = Redémarrez ces agents (ou ouvrez une nouvelle session) pour utiliser Coevon dans n'importe quel projet.
mcp-config-none-found = Ni Claude Code, ni Codex, ni Cursor n'ont été trouvés sur cet ordinateur. Lancez coevon mcp-config --print et ajoutez vous-même ce qu'il affiche.
mcp-config-some-failed = Les réglages de certains agents n'ont pas pu être modifiés ; voir ci-dessus.
mcp-config-legacy-hint = Ci-dessus, la configuration MCP de la carte de ce projet. Pour connecter Claude Code, Codex et Cursor à Coevon, lancez : coevon mcp-config --client all

## Command line: pages that go down to functions
build-drill-unavailable = Impossible de lire les fonctions et les appels : cette page s'arrête donc aux étapes. { $problem }
build-drill-included = La page contient { $count ->
    [one] { $count } fonction
   *[other] { $count } fonctions
} et leurs appels : on peut descendre d’une étape jusqu’à n’importe quelle fonction.

## Ligne de commande : d’un dossier à sa carte en une commande (coevon map)
oneshot-unknown-language = Il n’y a pas de langue d’interface « { $lang } ». Choisissez parmi : zh-CN, en, fr, es, ru, ar.
oneshot-not-a-folder = Le dossier { $path } n’existe pas. Pour cartographier un dossier, indiquez-le : coevon map chemin/vers/projet. Pour les autres commandes, voir coevon --help.
oneshot-too-broad = { $path } est votre dossier personnel, un dossier au-dessus de lui ou la racine d’un disque : il contient bien plus qu’un projet. Cartographiez plutôt le dossier d’un projet, par exemple : coevon map chemin/vers/projet. Pour le cartographier quand même, ajoutez --full.
oneshot-out-not-folder = { $path } est un fichier ; --out attend un dossier.
oneshot-no-place = Coevon ne sait pas où conserver la carte. { $problem }Indiquez un dossier avec --out <dossier>.
oneshot-place-in-repo = Le dossier de la carte, { $path }, recoupe ce dépôt, et Coevon n’écrit jamais dans un dépôt. Faites pointer COEVON_MAPS vers un dossier hors du dépôt, ou indiquez-en un avec --out <dossier>.
oneshot-out-in-repo = { $path } se trouve dans ce dépôt, et Coevon n’écrit jamais dans un dépôt. Indiquez avec --out un dossier hors du dépôt, ou omettez --out pour utiliser le dossier où Coevon conserve les cartes.
oneshot-kept-unreadable = La carte conservée pour ce dossier, { $path }, est illisible. Ajoutez --refresh pour en dessiner une nouvelle ; l’ancien fichier reste à côté.
oneshot-map-unreadable = La carte { $path } est illisible : { $problem }
oneshot-map-code-elsewhere = D’après la carte, son code se trouve dans { $root }, qui n’est pas dans { $folder } : la page montre donc la carte telle quelle, sans lire ni vérifier le code.
oneshot-using-repo-map = Utilisation de la carte du dépôt, docs/arch-map.json
oneshot-repo-map-not-redrawn = La carte propre d’un dépôt n’est jamais redessinée : --refresh ne s’y applique pas, elle a été utilisée telle quelle.
oneshot-using-kept-map = Utilisation de la carte conservée pour ce dossier : elle peut contenir des modifications d’une personne ou d’un agent. Pour la redessiner à partir du code, ajoutez --refresh (la carte actuelle reste à côté).
oneshot-kept-backup = L’ancienne carte a été conservée sous { $path }.
oneshot-large = Ce dépôt est trop grand pour lire tout son code d’un coup : la carte est donc une vue d’ensemble des dossiers. Pour voir une partie en détail, cartographiez un sous-dossier, par exemple : coevon map { $example }. Pour tout lire, ajoutez --full.
oneshot-large-no-drill = Ce dépôt est trop grand pour lire toutes ses fonctions d’un coup : la page s’arrête donc aux étapes. Ajoutez --full pour les inclure.
oneshot-no-reader = Le lecteur de code est inutilisable : la carte est donc une vue d’ensemble des dossiers, sans fonctions. { $problem }
oneshot-no-code = Rien ici n’a pu être placé sur une carte sous forme de fonctions (ce ne sont peut-être que des tests, des exemples ou un langage que le lecteur de code ne connaît pas) : la carte est donc une vue d’ensemble des dossiers.
oneshot-problems = La carte et le code divergent { $count ->
    [one] à { $count } endroit
   *[other] à { $count } endroits
} ; la page montre la carte telle quelle :
oneshot-problems-more = …et { $count } de plus
oneshot-stage-counting = Comptage des fichiers
oneshot-stage-page = Création de la page
oneshot-done = { $project } : { $stages ->
    [one] { $stages } section
   *[other] { $stages } sections
}, { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}, { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}, { $seconds } s. Page : { $path }
oneshot-done-overview = Vue d’ensemble des dossiers de { $project } : { $stages ->
    [one] { $stages } section
   *[other] { $stages } sections
}, { $steps ->
    [one] { $steps } étape
   *[other] { $steps } étapes
}, { $files ->
    [one] { $files } fichier
   *[other] { $files } fichiers
}, { $seconds } s. Page : { $path }
oneshot-page-drawing = Dessin de la carte de { $project }…
oneshot-page-drawing-note = Cette page se transforme en carte dès qu’elle est prête.
oneshot-page-stopped = Le dessin de la carte de { $project } a été arrêté
oneshot-page-stopped-note = Relancez coevon map pour la dessiner.
oneshot-page-failed = La carte de { $project } n’a pas pu être dessinée

## coevon trace, coevon report
trace-need = Indiquez le problème entre guillemets : coevon trace "le message d’erreur ou l’URL". Pour une pile ou un journal, passez-le sur l’entrée standard, par exemple : coevon trace - < error.log
trace-brief-title = Problème dans { $project } :
trace-brief-ask = Lisez d’abord ces endroits au lieu de parcourir tout le projet. Ils viennent d’une analyse statique : confirmez la cause dans le code avant toute modification. Faites ensuite la plus petite correction possible, puis dites ce que vous avez changé et comment le vérifier.
viewer-found = Localiser
viewer-found-sub = Du problème au code concerné
viewer-found-start = À regarder en premier
viewer-found-next = Code lié
viewer-found-links = Comment tout est relié
viewer-found-none = Rien dans le code ne correspond.
viewer-found-none-how = Essayez le texte exact de l’erreur, un chemin d’URL ou les lignes de la pile qui citent vos fichiers.
viewer-found-mount = Trouvé en ignorant { $prefix }, qui semble être le préfixe de l’application.
viewer-found-template = Correspond à un message dont les parties variables sont remplies à l’exécution.
viewer-found-limited = Tous les fichiers et liens n’ont pas été vérifiés. Il peut y en avoir d’autres.
viewer-found-static = Trouvé en lisant le code. Rien n’a été exécuté : confirmez la cause avant de modifier quoi que ce soit.
viewer-found-step = Sur la carte : { $step }
viewer-found-near = Même fichier que { $step }
viewer-found-recent = { $count ->
    [one] { $count } commit récent
    [many] { $count } commits récents
   *[other] { $count } commits récents
}
viewer-found-uncommitted = Modifié, non commité
viewer-found-together = { $changed } a été modifié. { $missing } change d’habitude avec lui, mais pas cette fois.
viewer-found-calls = Appelle
viewer-found-copy = Copier pour un outil d’IA
viewer-found-copied = Copié. Collez-le dans votre outil d’IA.
viewer-found-show = Voir sur la carte
report-title = Rapport de modification de { $project }, par rapport à { $base }
report-nothing = Rien n’a changé depuis { $base }. Pour des commits déjà faits, indiquez-en un plus ancien, par exemple : coevon report --since HEAD~1
report-no-git = Un rapport de modification exige un dépôt Git : c’est Git qui indique ce qui a changé.
report-no-first-commit = Ce projet n’a encore aucun commit, il n’y a donc rien à comparer. Faites un premier commit, et les modifications suivantes pourront être décrites.
report-no-commit = Il n’y a pas de commit { $commit } ici.
report-allow-outside = { $path } n’est pas dans le projet. Donnez à --allow un chemin depuis le dossier du projet.
report-testing = Exécution de votre test : { $command }
report-test-not-started = Le test n’a pas pu démarrer. { $problem }
viewer-report = Rapport
viewer-report-sub = Ce qui a changé, ce qui peut être touché et ce qui a été vérifié
viewer-report-ok = Seuls des fichiers autorisés ont changé, et votre test a réussi.
viewer-report-look = Vérifiez avant d’accepter. Des questions restent ouvertes ci-dessous.
viewer-report-stop = N’acceptez pas encore. Voyez les points signalés ci-dessous.
viewer-report-what = Ce qui a changé
viewer-report-file-changed = Modifié
viewer-report-file-new = Nouveau
viewer-report-file-deleted = Supprimé
viewer-report-affects = Ce qui peut être touché
viewer-report-uses = utilise { $name }
viewer-report-affects-none = Aucune autre fonction appelant ce code n’a été trouvée. Les appels décidés à l’exécution peuvent manquer.
viewer-report-unread = Les fonctions n’ont pas pu être lues : l’effet est inconnu.
viewer-report-scope = Les limites ont-elles été respectées ?
viewer-report-scope-in = { $count ->
    [one] Oui. Le fichier modifié est autorisé.
    [many] Oui. Les { $count } fichiers modifiés sont autorisés.
   *[other] Oui. Les { $count } fichiers modifiés sont autorisés.
}
viewer-report-scope-out = { $count ->
    [one] Non. { $count } fichier hors limite a été modifié :
    [many] Non. { $count } fichiers hors limite ont été modifiés :
   *[other] Non. { $count } fichiers hors limite ont été modifiés :
}
viewer-report-scope-none = Aucune limite n’a été fixée : impossible d’en juger. Ajoutez --allow avec un fichier ou un dossier.
viewer-report-scope-stale = La limite enregistrée ne correspond plus à la carte : impossible d’en juger. Choisissez à nouveau les fonctionnalités autorisées.
viewer-report-split-index = La version indexée de ces fichiers diffère de la copie de travail. Les tests utilisent la copie de travail. Vérifiez l’index avant de créer le commit.
viewer-report-test = Le test a-t-il réussi ?
viewer-report-test-none = Aucun test n’a été exécuté : rien ne montre que cela fonctionne. Ajoutez --test "votre commande de test".
viewer-report-test-ok = Réussi : { $command } ({ $seconds } s)
viewer-report-test-bad = Échec : { $command } (code de sortie { $code })
viewer-report-try = Essayez vous-même
viewer-report-try-routes = Ces adresses exécutent du code modifié. Ouvrez la page qui les utilise et refaites l’action une fois :
viewer-report-try-none = Ouvrez l’application et refaites une fois ce que vous avez demandé. Actualisez ensuite et vérifiez que le résultat tient.
viewer-report-static = Établi à partir de Git et du code, sans modèle d’IA. Il ne juge pas si la modification fait ce que vous vouliez.
viewer-report-copy = Copier le rapport
viewer-report-copied = Rapport copié.
viewer-report-scope-setup = La configuration de Coevon ajoute des instructions, des hooks et une carte. Si vous venez de la faire, commitez ces fichiers et ils ne seront plus signalés.
guard-blocked = Bloqué. Cette modification n’est pas autorisée.
guard-locked = Fichier verrouillé : { $file }
guard-allowed = Autorisé uniquement : { $scope }
guard-protected = Les fichiers de règles et la carte ne peuvent pas être déverrouillés
guard-unreadable = Impossible de lire la liste des fichiers autorisés
guard-changed = La carte ou le projet a changé. Choisissez à nouveau ce qui peut être modifié.
guard-patch = Tous les chemins du correctif n’ont pas pu être vérifiés
guard-only-edit = Seuls les fichiers choisis peuvent être modifiés. Créer, supprimer ou déplacer des fichiers n’est pas autorisé.
guard-event = L’outil et le fichier n’ont pas pu être vérifiés
guard-outside = Le chemin est en dehors de cet espace de travail
guard-none = Rien n’a encore été choisi comme modifiable
commit-blocked = { $count ->
    [one] Ce commit a été arrêté. { $count } fichier est hors de la limite :
   *[other] Ce commit a été arrêté. { $count } fichiers sont hors de la limite :
}
commit-how = Demandez à l’outil d’IA de rétablir ces fichiers, ou choisissez vous-même à nouveau ce qui peut changer : coevon init --agents --allow
commit-no-map = La carte Coevon a disparu : ce commit n’a pas été vérifié.
finish-title = Rapport Coevon : { $verdict }
finish-files = { $count ->
    [one] { $count } fichier modifié.
   *[other] { $count } fichiers modifiés.
}
finish-test = Votre test : { $result }
finish-no-test = Aucun test n’a été lancé.
finish-during-test = Ces fichiers ont changé pendant le test. Les modifications encore présentes seront examinées au prochain arrêt.
finish-page = Rapport complet : { $path }
finish-failed = Coevon n’a pas pu écrire le rapport : { $problem }
finish-too-long = c’était trop long pour ce projet. Lancez coevon report vous-même.
guide-agent-commit-taken = Ce projet a déjà sa propre vérification des commits ({ $path }). Coevon n’y a pas touché. Pour ajouter celle-ci, placez-y la ligne ci-dessous et relancez la commande sans --commits :
    { $line }
finish-in = Tous sont autorisés.
finish-out = { $count ->
    [one] { $count } fichier est hors de la limite :
   *[other] { $count } fichiers sont hors de la limite :
}
viewer-blocked-connected = Bloqué, mais relié aux fichiers autorisés : la limite est peut-être trop étroite
viewer-blocked-other = Bloqué, sans lien direct avec les fichiers autorisés : l’outil s’est peut-être égaré
viewer-blocked-edit = Modifier
viewer-blocked-create = Créer
viewer-blocked-delete = Supprimer
viewer-blocked-move = Déplacer
viewer-blocked-times = Tentatives : { $count }
viewer-blocked-via = Relié par { $name }
viewer-blocked-note = La protection note quel fichier l’outil a voulu modifier. L’outil ne dit pas pourquoi. Les liens viennent du code et de la carte : vérifiez le fichier avant de l’autoriser.
viewer-report-no-change = Aucun fichier n’a été modifié.
blocked-title = Modifications bloquées
blocked-files = Fichiers : { $count }. Reliés aux fichiers autorisés : { $connected }
blocked-allow = Autoriser ce fichier
blocked-allow-tip = Ajoute seulement ce fichier, dès la prochaine modification de l’outil. Il reste autorisé jusqu’à ce que vous choisissiez à nouveau les fonctions modifiables.
blocked-allowed = { $file } peut maintenant être modifié.
viewer-widened-title = Fichiers explicitement autorisés
blocked-reason-placeholder = Motif de l’autorisation (facultatif, visible dans les rapports)
blocked-reason-invalid = Saisissez une ligne de 240 caractères au maximum ou omettez le motif.
blocked-source-cli = Ligne de commande
blocked-source-desktop = Application de bureau
blocked-actor = Compte local { $name }
blocked-prior-edits = Modifications bloquées avant l’autorisation : { $count } ({ $tools })
blocked-reason = Motif : { $reason }
finish-widened = Fichiers explicitement autorisés : { $count }
blocked-audit-damaged = Des autorisations manquent ou sont illisibles. Les nouvelles autorisations sont suspendues. Sauvegardez widened.jsonl et choisissez à nouveau les fonctions modifiables.
blocked-audit-missing = Fichiers du périmètre actuel sans autorisation correspondante enregistrée : { $count }.
blocked-audit-legacy = Ancien relevé, peut-être lié à un périmètre précédent
blocked-offer-changed = Le périmètre, le fichier ou les modifications bloquées ont changé. Vérifiez la liste avant de réessayer.
blocked-read-failed = Impossible de lire les relevés locaux. Vérifiez le périmètre enregistré et rouvrez la page des modifications.
guide-commit-in-use = Ce hook de commit a été modifié ou appartient à un autre arbre de travail ou à une autre carte. Coevon l’a conservé. Vérifiez { $path } avant d’activer le contrôle.
finish-state-unreadable = L’état du rapport est illisible ou trop volumineux. Le test automatique a été ignoré. Vérifiez finish-state.json ou reconfigurez les rapports automatiques.
finish-config-unreadable = Impossible de lire finish.json. Aucun test automatique n’a été lancé. Vérifiez les paramètres du rapport et réessayez.
viewer-blocked-unavailable = Modification impossible. Vérifiez si le fichier est absent, lié ou situé ailleurs.
blocked-log-damaged = Certains refus sont illisibles. Les autorisations sont suspendues. Sauvegardez blocked.jsonl, effacez les refus et réessayez la modification.
map-project-docs-unsafe = Impossible de créer la carte ici. Vérifiez que docs est un répertoire ordinaire et que la destination n’a pas été redirigée.
blocked-clear = Effacer les relevés
blocked-clear-tip = Oublie ces modifications bloquées. La limite ne change pas.
blocked-not-offered = Ce fichier ne peut pas être autorisé séparément : { $file }. Choisissez à nouveau les fonctions modifiables.
finish-blocked = Fichiers dont la modification a été bloquée : { $count }. Reliés aux fichiers autorisés : { $connected }

## 各系统自己的说法 · What each system calls things

menu-reveal-files = Afficher dans le dossier
menu-reveal-finder = Afficher dans le Finder
tasks-open-in-files = Ouvrir dans le gestionnaire de fichiers
tasks-open-in-finder = Ouvrir dans le Finder
tasks-tests-can-only-run-unix = Les tests lancent directement un seul programme, sans shell. Pour une commande avec des tubes ou &&, mettez-la dans un fichier de script et indiquez-le ici.
engine-installation-incomplete-unix = L'installation est incomplète : le programme coevon est absent. Réinstallez.
host-installation-incomplete-unix = L'installation est incomplète : le programme coevon-host est absent. Réinstallez.
mac-menu-file = Fichier
mac-menu-edit = Édition
mac-menu-view = Présentation
mac-menu-project = Projet
mac-menu-window = Fenêtre
mac-menu-help = Aide
mac-menu-about = À propos de Coevon
mac-menu-services = Services
mac-menu-hide = Masquer Coevon
mac-menu-others = Masquer les autres
mac-menu-all = Tout afficher
mac-menu-quit = Quitter Coevon
mac-menu-close = Fermer la fenêtre
mac-menu-undo = Annuler
mac-menu-redo = Rétablir
mac-menu-cut = Couper
mac-menu-copy = Copier
mac-menu-paste = Coller
mac-menu-delete = Supprimer
mac-menu-select = Tout sélectionner
mac-menu-minimize = Placer dans le Dock
mac-menu-zoom = Réduire/agrandir
mac-language-again = Rouvrez Coevon pour inverser aussi la disposition de la fenêtre
mac-menu-front = Tout ramener au premier plan
mac-menu-sidebar = Afficher ou masquer la barre latérale
mac-menu-decisions = Ce qui vous attend
first-map-drafted = Première carte ébauchée. Phases : { $stages }, étapes : { $steps }, fichiers source : { $files }, atteints depuis une étape : { $covered }, sans fonction : { $without }. { $seconds } s
first-map-overviewed = Vue des dossiers créée. Phases : { $stages }, étapes : { $steps }, dossiers : { $folders }, fichiers : { $files }. { $seconds } s
setup-name-the-map = Indiquez d’abord la carte du projet avec --map <fichier>
setup-not-in-a-task = La connexion aux outils de code ne peut pas être modifiée depuis une tâche
setup-path-unsafe = Le chemin contient des caractères qu’une commande ne peut pas contenir sans risque ; la protection des modifications ne peut pas être installée
setup-windsurf-apart = Windsurf garde ses réglages par personne. Lancez séparément : coevon connect --client windsurf --apply
