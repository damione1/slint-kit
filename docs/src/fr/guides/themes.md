---
layout: base.njk
locale: fr
title: "Thèmes et accessibilité"
translationKey: "guides/themes/"
permalink: "{{ 'guides/themes/' | localeUrl(locale) }}index.html"
---

# Thèmes et accessibilité


Un thème est une valeur `KitTheme`. Transmettez-la à chaque composant composé ; les valeurs publiques par défaut sont `KitThemes.light` et `KitThemes.dark`. Utilisez le même thème pour le fond et le texte de la fenêtre.

```slint
import { KitTheme, KitThemes, KitButton, ControlSize, ControlWidth } from "@kit";

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 180px;
    in-out property <KitTheme> theme: KitThemes.dark;
    background: root.theme.canvas;
    VerticalLayout {
        padding: 24px;
        alignment: start;
        KitButton {
            theme: root.theme;
            text: "Continue";
            control-size: ControlSize.comfortable;
            control-width: ControlWidth.fill;
        }
    }
}
```

## Couleurs sémantiques

Un thème personnalisé fournit canevas, surfaces normale, élevée et en creux (`surface-inset`, la cuvette de `SurfaceLevel.inset`) ; textes primaire, secondaire et indicatif ; accent, texte sur accent, accent survolé et pressé, accent atténué et sélection de texte ; danger avec ses tons survolé et pressé, succès, avertissement et information avec leurs fonds atténués ; bordures légère et marquée ; fond et bord au repos des contrôles secondaires (`control-fill`, `control-border`) et fond et encre des marques de sélection (`choice-fill`, `on-choice-fill` : cases cochées, points radio et interrupteurs activés), la pastille d'un interrupteur éteint (`choice-thumb`) et le fond des champs éditables (`field-background`) ; survol, pression et désactivation ; voile modal ; `reduced-motion` et `text-scale`. Au-delà des couleurs, un thème porte des groupes de jetons typés : `shape` (rayons par rôle pour les contrôles, conteneurs, surcouches et pastilles, et épaisseurs de bordure), `elevation` (un niveau par rôle, et une couche d’ombre principale et une couche ambiante par niveau), `focus` (style, épaisseur, décalage et couleurs de l’anneau), `typography` (famille, graisses, tailles de la légende à l’affichage), `spacing` (une unité de base, et la hauteur et les marges de chaque `ControlSize`) et `motion` (durées rapide, de base et lente, plus `repeat-delay` et `repeat-interval` pour la répétition par maintien). Slint n’a pas de syntaxe de décomposition et un champ de struct omis vaut silencieusement zéro ou transparent : écrivez donc un thème personnalisé en littéral complet, ou copiez un thème livré et modifiez ses champs depuis Rust. Les [déclarations publiques du thème](https://github.com/damione1/slint-kit/blob/main/crates/kit-slint/ui/theme.slint) définissent ce contrat.

Les conteneurs de défilement thémés réservent un espace stable sur chaque axe dont la politique de barre n’est pas `always-off`, même quand `as-needed` masque la barre. Liez les contenus sensibles à la largeur à `visible-width`, et ceux sensibles à la hauteur à `visible-height` : ces dimensions excluent l’espace réservé. `KitScrollArea.overlay-scrollbars: true` rétablit les barres sur le contenu et impose au composant appelant de protéger les bords des contrôles.

Le défilement au clavier est optionnel. `KitScrollArea.focusable: true` fait du viewport un arrêt de tabulation avec l’anneau de focus encastré du thème ; donnez-lui un `label`. Flèches, Page précédente/suivante, Espace (Maj+Espace inverse), Début et Fin le font défiler, tout comme les touches que le contenu focalisé ne traite pas. Choisissez `axes: ScrollAxes.horizontal` ou `.both` pour un contenu horizontal ou à deux axes, `scroll-to-end()` pour aller à la fin, et lisez `at-start`, `at-end` et `edge-reached(ScrollEdge)` pour le chargement infini ou les ombres de défilement.

Chaque composant prend par défaut `KitThemeContext.current`, initialisé à `KitThemes.light`. Affectez-le une fois pour définir la présentation de la fenêtre. Un `theme` explicite remplace celui du composant et de ses contrôles internes. `KitAlert`, `KitToast` et `KitToastHost` n’ont pas de propriété `theme` : ils dessinent les [styles de composant](#styles-de-composant) de la fenêtre. Les enfants fournis par l’application via `@children` gardent leurs propres valeurs par défaut : transmettez le thème du parent lors de leur composition. Pour changer le défaut depuis Rust, réexportez `KitThemeContext` du fichier Slint principal, puis appelez `KitThemeContext::get(&window).set_current(theme)`.

`ButtonIntent` propose `primary`, `secondary`, `outline`, `quiet`, `destructive`, `success`, `warning`, `information` et `link`. `secondary` est une surface neutre remplie, `outline` un contrôle transparent bordé et `quiet` un contrôle sans bordure. Le retour utilisateur utilise des enums de sévérité et de ton. Choisissez l’état selon son sens, puis laissez le thème fournir la couleur. Accompagnez une bordure d’erreur d’un message et d’un libellé accessibles.

Chaque `AlertSeverity` reçoit son propre fond atténué, sa bordure et sa marque à partir des jetons `information`, `success`, `warning` et `danger` et de leurs fonds `*-subtle` : les alertes restent distinctes sans lire leur titre. Les conteneurs défilants, listes et tableaux du kit dessinent leurs barres avec [KitScrollBar](/fr/components/scroll-bar/), qui suit le thème. Un `ScrollView` ou un `ListView` std-widgets dans le code de l’application conserve le style Slint et `Palette.color-scheme`.

## Présentation Tailwind intégrée

Le kit fournit un seul système visuel inspiré de Tailwind, en modes clair et sombre. `KitThemes.light` et `.dark` définissent les surfaces ardoise, les actions indigo, les couleurs sémantiques, la typographie, les espacements, le focus, les élévations et les icônes Lucide. L’intégration standard `slint_kit_build::compile("ui/app.slint")` enregistre tout le nécessaire aux composants.

```slint
import { KitThemes, KitThemeContext, KitButton } from "@kit";

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 180px;
    in property <bool> dark;
    init => { KitThemeContext.current = root.dark ? KitThemes.dark : KitThemes.light; }
    changed dark => { KitThemeContext.current = root.dark ? KitThemes.dark : KitThemes.light; }
    background: KitThemeContext.current.canvas;
    VerticalLayout {
        padding: 24px;
        alignment: start;
        KitButton { text: "Continuer"; }
    }
}
```

**Inter est une police optionnelle.** Importez `{ InterFont } from "@kit-fonts/inter.slint"`, puis réglez `default-font-family: InterFont.family` sur la fenêtre, comme les exemples documentaires. Sans cet import, le thème utilise la police de l’application. Les quatre graisses statiques totalisent environ 1,6 Mo de fichiers sources ; une application embarquée peut choisir une police adaptée à son périphérique.

Pour ajouter des alias de bibliothèques applicatives, partez de `slint_kit_build::config_with_libraries(...)`, puis utilisez `slint_kit_build::compile_with_config("ui/app.slint", config)`. Le helper préserve les alias de l’application et réserve `kit`. La hauteur des composants reste intrinsèque : contenu et padding peuvent demander davantage que la taille nominale.

La palette dérive de Tailwind CSS sous MIT, Inter est sous SIL Open Font License et Lucide conserve les notices ISC/MIT. Préservez les [notices tierces](https://github.com/damione1/slint-kit/blob/main/THIRD-PARTY-NOTICES.md). Le rendu des ombres dépend du renderer ; les bordures conservent les limites des surfaces lorsqu’elles sont indisponibles.

## Réglages locaux et régions composées

Utilisez le thème pour l’identité partagée, `control-size` pour la densité et les propriétés locales pour une exception voulue. Leurs défauts suivent la recette active ; modifier le rayon ou le padding conserve hover, focus, désactivation et validation.

| Composant | Présentation locale |
| --- | --- |
| `KitButton`, `KitIconButton`, `KitPressable` | `corner-radius`, `padding-inline`, `padding-block`, `text-size`, `text-weight` |
| `KitTextField` et ses types dérivés | `corner-radius`, `padding-inline`, `padding-block`, `text-size`, `leading-icon`, `trailing-icon`, `decoration`, `underline-segments` |
| `KitCard`, `KitSurface` | `corner-radius`, `elevation` ; propriétés existantes d’inset et de gap |
| `KitCheckbox`, `KitSwitch`, `KitOption`, `KitNavigationAction` | réglages hérités de Pressable sur le libellé et la surface ; géométrie de l’indicateur issue de la recette de famille |
| `KitAlert` | `corner-radius`, `inset` (longueur) ; couleurs toujours résolues par la sévérité |

Les groupes composés, sélecteurs, onglets et menus conservent leurs contrats de thème, taille et composition ; ce tableau ne promet pas les mêmes propriétés locales sur chaque conteneur. Les libellés, aides et erreurs gardent leurs rôles typographiques et ne prennent pas le `text-size` de l’éditeur.

```slint
import { KitButton, ButtonIntent, KitThemeContext } from "@kit";
import { LucideIcons } from "@kit-icons/all.slint";

component ExportAction inherits KitButton {
    text: "Exporter";
    intent: ButtonIntent.primary;
    leading-icon: LucideIcons.download();
    corner-radius: 10px;
    padding-inline: KitThemeContext.current.spacing.unit * 5;
}

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 180px;
    VerticalLayout {
        padding: 24px;
        alignment: start;
        ExportAction { }
    }
}
```

`text-size` est une longueur de rendu. Son défaut inclut l’échelle du texte ; reliez aussi une taille personnalisée à `theme.text-scale` si elle doit suivre cette préférence. Remplacer entièrement une `recipe` est une surcharge avancée : préservez tous ses champs et les états qu’elle résout, plutôt qu’un littéral partiel.

Une région locale nécessite une transmission explicite aux enfants applicatifs :

```slint
import { KitCard, KitButton, KitThemes } from "@kit";

component DarkPanel inherits KitCard {
    theme: KitThemes.dark;
    KitButton { theme: root.theme; text: "Continuer"; }
}

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 180px;
    VerticalLayout {
        padding: 24px;
        alignment: start;
        DarkPanel { }
    }
}
```

Un contrôle voisin sans thème explicite continue d’utiliser le contexte de la fenêtre. Ce contrat de composition n’est pas une cascade CSS d’ancêtres.

## Icônes

`KitIcon` et `KitIconButton` peignent un `IconGlyph`. Les glyphes propres au kit sont dans `KitGlyphs` (`KitGlyphs.check()`, `KitGlyphs.chevron-down()`…). Toutes les icônes de [Lucide](https://lucide.dev) 1.64.0 sont aussi disponibles : `@kit-icons/all.slint` exporte `LucideIcons`, et chaque catégorie Lucide a son propre fichier avec les mêmes glyphes, par exemple `LucideArrows` dans `@kit-icons/arrows.slint`. Chaque icône est une fonction nommée : un nom mal orthographié échoue à la compilation, et seules les icônes appelées par l’application arrivent dans son binaire.

[Parcourir toutes les icônes Lucide et copier leur intégration](/fr/components/icon/).

```slint
import { KitIcon, KitIconButton, IconPurpose } from "@kit";
import { LucideIcons } from "@kit-icons/all.slint";

component Toolbar inherits HorizontalLayout {
    spacing: 8px;
    KitIconButton { glyph: LucideIcons.trash(); accessible-name: "Supprimer"; }
    KitIcon { glyph: LucideIcons.cloud-check(); purpose: IconPurpose.informative; label: "Enregistré"; }
}

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 180px;
    VerticalLayout {
        padding: 24px;
        alignment: start;
        Toolbar { }
    }
}
```

La taille d’une icône suit `control-size` (14, 16 ou 20 px) multiplié par le `text-scale` du thème. Les icônes dans les contrôles prennent la taille de leur hôte : `KitIconButton`, actions des champs, chevrons et coches des sélecteurs et combobox, boutons du champ numérique ; le bouton d’effacement ou d’affichage d’un champ grandit avec son icône à 200 %. L’épaisseur du trait vient du jeton `shape.icon-stroke` du thème, 2 dans tous les thèmes fournis. Avec `stroke-mode: IconStroke.scaled`, la valeur par défaut, le jeton est en unités de grille et suit la taille de l’icône, comme en SVG : les 2 unités sur 24 de Lucide font 1,33 px à 16 px et 2,67 px avec un texte à 200 %. Avec `IconStroke.absolute`, le trait reste à 2 px quelle que soit la taille. Un `IconGlyph` a une couche `stroke` (tracée) et une couche `fill` (remplie, vide pour la plupart des icônes) : quelques icônes Lucide, comme `tag` ou `palette`, ont des points pleins, peints avec le même `ink`. Transmettez `ink` depuis la recette du composant qui l’entoure. Une icône est décorative par défaut et reste hors de l’arbre d’accessibilité ; quand elle porte un sens qu’aucun texte voisin ne donne, réglez `purpose: IconPurpose.informative` et un `label` : elle est alors annoncée comme une image.

Les icônes intégrées aux contrôles lisent les rôles sémantiques de `theme.icons`, un `KitIconSet`. Le thème intégré fournit des glyphes Lucide pour ces rôles. Surchargez un rôle dans une copie du thème pour modifier ses consommateurs, ou utilisez la propriété de glyphe explicite du contrôle lorsqu’elle existe. Les listes déroulantes, les combobox, les lignes dépliables et les en-têtes de tableau triés font tourner leur chevron quand ils s’ouvrent, se ferment ou changent de sens, pendant la durée `motion.fast` du thème, ou immédiatement avec `reduced-motion`. Au repos, le chevron est dessiné sans rotation : il pointe donc dans le bon sens avec tous les moteurs de rendu. Les puces signalent leur retrait par le glyphe de fermeture.


Les fichiers Lucide sont générés à partir d’une version recopiée dans le dépôt et ne sont jamais modifiés à la main. Lucide est sous licence ISC, et les icônes dérivées de Feather sont aussi sous licence MIT ; les deux notices figurent dans [THIRD-PARTY-NOTICES.md](https://github.com/damione1/slint-kit/blob/main/THIRD-PARTY-NOTICES.md) et sont livrées avec la crate.

## Quand l’anneau de focus s’affiche

Les contrôles du kit suivent la règle web `:focus-visible`. Un clic déplace le focus sans dessiner d’anneau. La navigation par Tab ou par les flèches le dessine. Un focus déplacé par le code, par exemple rendu au bouton qui a ouvert un panneau, n’affiche l’anneau que si la dernière saisie venait du clavier, ce qui est aussi l’état avant toute saisie. La règle s’applique aux boutons, onglets, menus, listes, tableaux, calendriers, choix, curseurs, roue chromatique, pavé numérique et zones défilantes, ainsi qu’à toute ligne dessinée avec `focus-indicated`. Les éditeurs de texte gardent leur contour de focus quelle que soit son origine.

Le global de fenêtre `KitInputModality` retient la dernière saisie. Les contrôles du kit le mettent à jour. Si votre propre `TouchArea` traite un clic puis déplace le focus par le code, appelez d’abord `KitInputModality.note-pointer()`. Si votre propre `FocusScope` consomme les touches qui déplacent le focus, appelez `KitInputModality.note-key(event)`, par exemple depuis `capture-key-pressed`, puis renvoyez `reject`. Les raccourcis avec Control, Alt ou Meta ne comptent pas comme navigation au clavier. `KitRouter`, `KitDialog`, `KitForm` et `KitFocusBackground` signalent déjà les touches saisies à l’intérieur. Si vous redéfinissez `capture-key-pressed` sur l’un d’eux, signalez la touche vous-même.

## Taille et mise en page

`ControlSize` vaut `compact`, `medium` ou `comfortable`. `ControlWidth.intrinsic` conserve la largeur du contenu ; `fill` utilise l’espace attribué par la mise en page. La hauteur est généralement intrinsèque. Donnez un viewport fini aux [composants de données virtualisées](/fr/components/#data) et conservez l’identité du modèle pendant le défilement.

`LayoutSpace` fournit les valeurs partagées de marges internes et d’espacement, notamment pour `KitCard` et `KitHero`. Utilisez [KitStack](/fr/components/stack/), [KitInline](/fr/components/inline/) et les autres conteneurs lorsque leur contrat d’espacement convient à l’application.

## Thème à l’exécution

Laissez l’utilisateur choisir l’apparence claire, sombre ou celle du système, et modifiez les jetons du thème pendant l’exécution de l’application. Le choix est l’énumération `ThemeMode` (`light`, `dark`, `system`), jamais une chaîne. `KitThemes.resolve(mode, system)` renvoie `KitThemes.light` ou `KitThemes.dark` ; `KitThemes.is-dark(mode, system)` répond à la même question sous forme de `bool`. `system` est le `ColorScheme` que le système d’exploitation signale. Il choisit le thème sombre seulement s’il vaut `ColorScheme.dark` : une plateforme qui signale `ColorScheme.unknown` affiche le thème clair.

Lisez le schéma du système dans `Palette.color-scheme` (`std-widgets.slint`). Lisez-le une seule fois, avant que la fenêtre y écrive : une écriture dans `Palette.color-scheme` remplace la valeur du système. Conservez la valeur dans votre propre propriété.

```slint
import { Palette } from "std-widgets.slint";
import { KitThemes, KitThemeContext, ThemeMode, KitButton } from "@kit";

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 180px;
    in-out property <ThemeMode> mode: ThemeMode.system;
    private property <ColorScheme> os-scheme;
    private property <bool> dark: KitThemes.is-dark(root.mode, root.os-scheme);
    init => {
        root.os-scheme = Palette.color-scheme;
        KitThemeContext.current = KitThemes.resolve(root.mode, root.os-scheme);
    }
    changed mode => { KitThemeContext.current = KitThemes.resolve(root.mode, root.os-scheme); }
    background: KitThemeContext.current.canvas;
    VerticalLayout {
        padding: 24px;
        alignment: start;
        KitButton {
            text: root.dark ? "Sombre" : "Clair";
            activated => { root.mode = root.mode == ThemeMode.light ? ThemeMode.dark : root.mode == ThemeMode.dark ? ThemeMode.system : ThemeMode.light; }
        }
    }
}
```

Si la fenêtre pilote aussi des contrôles std-widgets, affectez `Palette.color-scheme` à partir de `dark` après avoir mémorisé la valeur du système, comme le fait la vitrine. Le bouton de thème de la vitrine alterne clair, sombre et système ; essayez-le en natif (`cargo run -p kit-showcase`) et dans l’aperçu navigateur.

**Remplacer des jetons à l’exécution.** Un thème est une simple valeur. Copiez un thème fourni, changez les jetons voulus et affectez le résultat à `KitThemeContext.current` (ou à la propriété `theme` d’un sous-arbre). Une couleur d’accent de marque change `accent`, ses tons de survol et d’appui, et la couleur de l’anneau de focus. Appliquez de nouveau le remplacement à chaque changement de mode, car `resolve` renvoie le thème fourni sans lui. Une application qui surcharge aussi des [styles de composant](#styles-de-composant) change plutôt ses jetons par sa propre fonction de thème synchrone.

```rust
use slint_kit::ui::{KitThemeContext, KitThemes, ThemeMode};

fn apply_theme(app: &App, mode: ThemeMode, system_dark: bool) {
    let shipped = app.global::<KitThemes>();
    let dark = match mode {
        ThemeMode::Light => false,
        ThemeMode::Dark => true,
        ThemeMode::System => system_dark,
    };
    let mut theme = if dark {
        shipped.get_dark()
    } else {
        shipped.get_light()
    };
    let brand = slint::Color::from_rgb_u8(0x0d, 0x94, 0x88);
    theme.accent = brand;
    theme.accent_hover = brand.darker(0.12);
    theme.accent_pressed = brand.darker(0.24);
    theme.focus.color = brand;
    KitThemeContext::get(app).set_current(theme);
}
```

**Conserver le choix côté hôte.** Le kit ne stocke rien. Convertissez l’énumération en nom stable avec un `match` explicite qui liste chaque variante, et lisez le texte stocké une seule fois, au démarrage de l’application.

```rust
fn mode_name(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::System => "system",
    }
}

fn parse_mode(name: &str) -> Option<ThemeMode> {
    match name {
        "light" => Some(ThemeMode::Light),
        "dark" => Some(ThemeMode::Dark),
        "system" => Some(ThemeMode::System),
        _ => None,
    }
}
```

Utilisez `ThemeMode::System` quand rien n’est stocké ou que `parse_mode` renvoie `None`. Dans ce flux, le kit n’observe pas le système après le démarrage : un changement en direct de l’apparence du système n’atteint l’application que si son backend Slint le signale par `Palette.color-scheme`, et seulement tant que l’application n’a pas écrit cette propriété.

<span id="text-scaling-and-motion"></span>
<h2 id="styles-de-composant">Styles de composant</h2>

`KitAlert`, `KitToast` et `KitToastHost` n’ont pas de propriété `theme`. Chacun lit toutes les valeurs qu’il dessine dans un style : une structure construite à partir de trois atomes partagés, `KitPaint` (`fill`, `ink`, `border`), `KitTextStyle` (`family`, `size`, `weight`) et `KitBox` (`padding-inline`, `padding-block`, `gap`, `radius`, `border-width`, `min-height`). Le global de fenêtre `KitStyleContext` les contient : `alert` est un `KitAlertStyles` et `toast` un `KitToastStyle`. Leurs valeurs par défaut viennent des jetons de `KitThemeContext.current`, par `KitStyles.alert-styles(theme)` et `KitStyles.toast-style(theme)`. Les autres composants gardent leur propriété `theme` et leurs recettes.

| Style | Champs |
| --- | --- |
| `KitStyleContext.alert.base` | `box`, `paint` et `glyph` (sévérité information), `dismiss-glyph`, `title`, `message`, `title-ink`, `message-ink`, `copy-gap`, `actions-gap`, `inline-copy-minimum` |
| `KitStyleContext.alert.success`, `.warning`, `.error` | `paint` (`fill` teinte l’alerte, `border` est son bord, `ink` teinte la marque) et `glyph` |
| `KitStyleContext.toast` | `box`, `paint` (`ink` est l’encre du titre), `shadow`, `dismiss-glyph`, `title`, `message`, `error-ink`, `message-ink`, `copy-gap`, `stack-gap` (entre les toasts d’un hôte) |

Partez de la valeur du kit et affectez les champs à changer. N’écrivez pas un littéral de style complet : un champ ajouté par une version ultérieure vaudrait zéro.

```slint
import { KitStyleContext, KitThemeContext, KitThemes, KitAlert, KitButton, AlertSeverity } from "@kit";

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 220px;
    in-out property <bool> dark;
    // Le seul endroit qui change le thème : les jetons d’abord, puis les surcharges.
    public function show(dark: bool) {
        root.dark = dark;
        KitStyleContext.use-theme(dark ? KitThemes.dark : KitThemes.light);
        KitStyleContext.alert.base.box.radius = 12px;
        KitStyleContext.alert.base.box.border-width = 2px;
        KitStyleContext.alert.error.paint.border = KitThemeContext.current.text-primary;
    }
    init => { root.show(root.dark); }
    background: KitThemeContext.current.canvas;
    VerticalLayout {
        padding: 24px;
        spacing: 16px;
        alignment: start;
        KitAlert { severity: AlertSeverity.error; title: "Échec du téléversement"; message: "La connexion a été perdue."; }
        KitButton { text: root.dark ? "Clair" : "Sombre"; activated => { root.show(!root.dark); } }
    }
}
```

**Changez de thème dans une seule fonction synchrone.** Un style suit les jetons jusqu’à ce qu’un de ses champs soit affecté. Il garde ensuite ses valeurs : un changement ultérieur de `KitThemeContext.current` ne l’atteint plus. `KitStyleContext.reset()` recalcule tous les styles à partir des jetons courants et abandonne les surcharges ; `KitStyleContext.use-theme(theme)` règle les jetons et réinitialise en une étape. Les deux affectent les styles, qui ne suivent donc plus les jetons ensuite : dès qu’une application a appelé l’une ou l’autre, chaque changement de thème ultérieur passe par `use-theme`. Écrivez une fonction publique qui appelle `use-theme` puis affecte vos surcharges, et appelez-la depuis un rappel ou depuis Rust à chaque changement de thème, d’échelle du texte ou de jeton. Ne le faites pas dans un gestionnaire `changed` : Slint l’exécute plus tard, et une image dessinée avant lui montre les nouveaux jetons avec les styles précédents. Une application qui ne surcharge aucun style et n’appelle jamais `reset()` ni `use-theme` n’a besoin de rien de tout cela : affecter `KitThemeContext.current` suffit.

**Depuis Rust**, appelez cette fonction (`app.invoke_show(true)`), ou lisez et écrivez un style entier après avoir réexporté le global depuis votre fichier Slint principal avec `export { KitStyleContext }`. Un champ nommé `box` s’écrit `r#box` en Rust.

```rust
use slint::ComponentHandle;
use slint_kit::ui::KitStyleContext;

fn round_alerts(app: &App) {
    let context = app.global::<KitStyleContext>();
    let mut alert = context.get_alert();
    alert.base.r#box.radius = 12.0;
    context.set_alert(alert);
}
```

Ces trois composants dessinent toujours les styles de la fenêtre : un `theme` explicite sur une région parente n’atteint pas une alerte ou un toast placé à l’intérieur.

<h2 id="agrandissement-du-texte-et-mouvement">Agrandissement du texte et mouvement</h2>

Pour un texte à 200 %, copiez un thème et réglez `text-scale` sur `2`. Laissez grandir le texte et les contrôles plutôt que de les couper dans un contenu de hauteur fixe.

`KitTheme.reduced-motion` reste le réglage applicatif. Réglez-le sur `true` pour désactiver les transitions `animate` du kit, immobiliser les indicateurs de progression et arrêter les timers décoratifs de rotation/pulsation. Reliez-le à une préférence applicative ou à une intégration hôte ; Slint 1.19 ne fournit aucun accesseur public Slint ou Rust pour lire la préférence système de mouvement.

| Plateforme / effet | Comportement de Slint 1.19 |
| --- | --- |
| Windows avec winit ; Android | Lit automatiquement la préférence système pour les blocs `animate` et le défilement SDK : révélations animées, molette, inertie et retour depuis un bord. Le déplacement direct au pointeur reste disponible. |
| macOS, Linux, iOS, Web ; autres backends | Ne lit pas la préférence système. L’application doit renseigner `theme.reduced-motion` pour les effets du kit et utiliser `KitThemes.scroll-behavior(theme)` pour ses révélations natives personnalisées. |
| Effets `Timer` et `animation-tick()`, sur **toutes** les plateformes | La préférence système ne les arrête pas. Les indicateurs d’attente des boutons, `KitSpinner`, les pulsations de `KitSkeleton` et la progression indéterminée requièrent toujours le flag applicatif, y compris sous Windows et Android. |

Le flag ne peut pas réactiver une animation supprimée par le système. Une modification de la préférence système concerne les animations démarrées ensuite ; une animation déjà en cours se termine à son rythme. Le flag n’est pas une préférence globale de défilement SDK : le kit protège ses fonctions de révélation, mais l’application doit configurer ses propres défilements et inerties si nécessaire. Les timers fonctionnels de focus, validation, actions maintenues et placement différé continuent. Les valeurs publiques `transition` des recettes de choix et de barre de défilement restent nulles avec le flag applicatif ; les durées personnalisées non nulles restent respectées lorsque le mouvement est autorisé. Voir la [réduction des animations dans Slint 1.19](https://releases.slint.dev/1.19.0/docs/slint/reference/language/animations/#reduced-motion).

```rust
let mut theme = window.get_theme();
theme.reduced_motion = true;
window.set_theme(theme);
```

## Vérifier l’expérience native

Examinez les thèmes clair et sombre, le texte à 200 %, la navigation clavier, le focus visible et les actions désactivées dans l’application réelle. Préservez l’éditeur natif pour curseur, sélection, annulation et IME. Donnez un nom accessible pertinent aux boutons d’icône, surfaces pressables et cibles de focus.

Ce site propose des previews navigateur et des captures natives ; leurs légendes indiquent l’environnement de rendu. Un exemple rendu ne qualifie ni lecteur d’écran, ni IME, ni dépôt de fichiers externe, ni autre backend. La qualification des périphériques et technologies d’assistance relève des plateformes ciblées par l’application. [Cibles annoncées et cibles qualifiées](/fr/guides/getting-started/) nomme le système, le backend et le moteur de rendu de chaque preuve publiée par le kit, et ce qu’aucune preuve ne couvre. La [documentation d’accessibilité de Slint](https://docs.slint.dev/latest/docs/slint/guide/development/best-practices/#accessibility) décrit les propriétés et les outils d’inspection native.

Utilisez `KitAvatar` avec `AvatarInteraction.action` pour accéder à un profil : fournissez un nom d’action et traitez `activated`. Les avatars statiques restent des images. `KitBadge` et `KitStat` acceptent des glyphes `leading-icon` optionnels ; gardez le statut et la valeur lisibles. Les champs OTP soulignés utilisent toujours un seul éditeur natif. Alignez les `slots` visuels sur la longueur de code acceptée par l’hôte. Pour les infobulles des boutons Kit, liez `target-focused` à `focus-visible` afin de garder l’aide au survol sans ouvrir une projection clavier après un clic.

Les valeurs `KitTypography` personnalisées doivent fournir `family-monospace`, utilisé pour la saisie de codes. Les thèmes fournis embarquent et enregistrent JetBrains Mono Regular (OFL 1.1) via `@kit-fonts/monospace.slint`, afin que chiffres, lettres larges et points de masquage gardent la même chasse en natif et en WebAssembly. Le nom système générique `monospace` ne suffit pas sur tous les backends. Une police de code personnalisée doit être enregistrée, réellement à chasse fixe et couvrir l’alphabet ainsi que les glyphes de masquage. `KitTextField.text-cell-width` mesure le glyphe zéro réel pour aligner les emplacements de code.

Pour des sliders dans une modale défilante, activez `KitScrollArea.pan-policy: children-first`. Un enfant interactif conserve son appui jusqu’au relâchement ; démarrez sur le fond ou le texte pour défiler. Ce déplacement est direct, sans inertie. Molette, barres et révélation du focus restent actives. La politique `native` par défaut conserve l’arbitrage Slint.

Pour un contrôle sélectionné à fond accentué personnalisé, `KitThemes.selected-inset-focus(theme)` utilise la couleur `on-accent` du thème avec la géométrie partagée d’anneau intérieur. `KitThemes.inset-focus(theme)` conserve la couleur de focus habituelle sur les surfaces neutres.

Les indicateurs d’attente des boutons suivent `theme.motion.fast` et restent fixes si `theme.reduced-motion` vaut true. Donnez à `busy-label` une explication localisée du travail en cours ; elle devient la description accessible du bouton occupé.

Les boutons acceptent `ButtonIntent.success`, `.warning` et `.information`. Chaque palette comprend repos/survol/appui et les encres indépendantes `on-success`, `on-warning`, `on-information`. Les actions destructives lisent `on-danger`, sans hériter de `on-accent`. Fournissez chaque champ de palette dans un littéral `KitTheme` complet ; copier un thème livré puis modifier ses champs évite les valeurs nulles implicites.

`ButtonIntent.link` est une action textuelle avec encre accentuée, soulignement et fonds hover/pressed/disabled transparents. La sémantique et l’activation restent celles d’un bouton : votre handler activated décide de toute navigation. Slint1.18.1 ne fournit pas de rôle accessible link distinct. `ButtonRecipe.underline` est un champ de décoration de recette ; les recettes personnalisées complètes doivent le définir.

`KitTheme.geometry` possède les tailles d’icônes/choix, épaisseurs/marges/limites des barres, plafonds de contenu, indicateurs occupés, taille d’avatar, marqueurs d’étape et bornes de dépôt. Les valeurs conservent la présentation par défaut et deviennent personnalisables. `KitIcon`, `KitScrollBar`, `KitSurface` et `KitCard` exposent des entrées `recipe` complètes ; les cartes ajoutent `level`, les conteneurs `max-content-width`. Partez de KitThemes puis modifiez les champs voulus. L’ombre principale suit la recette, sauf si une élévation explicite choisit une autre ombre du thème.

Lors de la migration d’un littéral de thème complet, ajoutez chaque champ `KitGeometry` dans les deux modes. `KitThemes.choice-box-size(theme, size)` et `KitLayoutMetrics.width-limit(theme, value)` prennent désormais le thème explicitement pour respecter les thèmes locaux.

`KitSurface` et `KitCard` conservent la peinture de leur Rectangle hérité. Leur `SurfaceRecipe` applique le fond, la bordure, le rayon et l’élévation, puis seulement `shadow.offset-y`, `shadow.blur` et `shadow.color`. Ces deux composants ne peignent ni `ambient-shadow` ni `shadow.spread`. Une valeur explicite de `elevation` différente de `recipe.elevation` choisit l’ombre principale dans le thème. `KitDialogPanel` utilise la composition élevée qui peint les deux couches d’ombre et leurs spreads.

La `size` explicite de l’avatar est exacte et les initiales suivent son diamètre. Les préréglages `AvatarSize.compact/medium/large` suivent le texte ; leurs tailles et le ratio des initiales appartiennent à geometry. Un avatar vide lit theme.icons.avatar avec un nom de repli localisable. Les décorations de statut utilisent @children.

Le `tone` de l’avatar choisit une palette neutre/accent/statut, avec accent par défaut. Les tons de statut combinent fonds subtils et encres lisibles.


`KitSteps.orientation` propose des dispositions verticales et horizontales, avec liaisons facultatives et descriptions par étape. Activez explicitement l’interaction et nommez le groupe. `KitTimeline` utilise le ton sémantique de la ligne pour son repère ou glyphe décoratif ; le ton par défaut est neutre. Les textes doivent porter le sens indépendamment des couleurs ou icônes.


KitSteps conserve spacing comme entrée publique ; son conteneur Rectangle utilise des dispositions horizontale/verticale internes. Déplacez l’ancien padding hérité vers une disposition parente.


## Présentation de droite à gauche

Définissez `theme.direction: ChoiceFlow.right-to-left` pour les icônes leading/trailing, les badges, les gouttières de défilement et les côtés start/end du chat. Les repères d’étapes suivent cette direction. Les choix en héritent comme `flow` par défaut, toujours remplaçable localement. Les thèmes fournis restent de gauche à droite ; les littéraux complets de `KitTheme` doivent inclure direction.

Slint 1.18.1 ne propose pas de direction générale ni de reflet automatique des dispositions. Ce réglage reflète les éléments positionnés par le kit ; il ne réécrit pas les dispositions de vos `@children`, n’inverse pas les données, ne modifie pas les coordonnées du défilement horizontal et ne transforme pas les glyphes fournis. Disposez les enfants explicitement et choisissez des icônes directionnelles adaptées. La composition, la sélection, le curseur et le comportement bidirectionnel des textes natifs restent ceux de Slint ; qualifiez la saisie arabe/hébraïque et les technologies d’assistance sur le backend cible.

La direction du thème n’ajoute pas de service général de reflet Slint : textes et parcours de focus natifs conservent le comportement du moteur, les dispositions enfants restent explicites et les coordonnées de défilement gardent la convention contenu positif/décalage négatif documentée.


`ScrollFrame` est une primitive publique `@kit` pour composer un viewport fini à deux axes. Fournissez `content-width` et `content-height` ; les enfants gardent leur édition native. Observez `content-x/y` négatifs, `visible-width/height` et l’origine physique relative `viewport-x` pour aligner les en-têtes externes. Elle fournit gouttières, politiques et `scrolled`, sans rôle clavier de viewport. `enabled` contrôle barres et déplacement direct ; la molette native reste disponible. `KitScrollArea` reste le conteneur vertical complet. Les en-têtes et la révélation des cellules du tableau RTL utilisent cette même origine mesurée.

`KitButtonGroup` nomme les commandes apparentées, avec orientation et retour à la ligne facultatif. `attached: true` présente les actions du modèle dans une bande sans retour à la ligne, avec contour partagé, séparateurs et focus intérieur ; spacing/wrap sont ignorés. Les enfants personnalisés gardent leur style explicite. Le conteneur utilise désormais un Rectangle et un FlexboxLayout interne ; spacing/alignment restent publics, tandis que l’ancien padding hérité de HorizontalLayout doit passer à la disposition parente.

`KitColorWheel` lit son minimum, son diamètre préféré et les dimensions du marqueur dans `KitTheme.geometry.color-wheel-*`, multipliés par `text-scale`. Les littéraux complets doivent inclure `color-wheel-minimum`, `color-wheel-diameter`, `color-wheel-indicator-size` et `color-wheel-indicator-border-width`. Le spectre représente les données couleur et ne dépend pas du thème. Les remplissages unis des sliders conservent leurs coins arrondis sur le moteur logiciel ; les dégradés gardent leur espace de remplissage partiel et sa limite de clipping amont documentée.

KitButton conserve par défaut son libellé monoligne élidé. Définissez `text-wrap: word-wrap` (ou `char-wrap`) pour une action multiligne, puis bornez la largeur avec la disposition ou `control-width: ControlWidth.fill`. Gardez une hauteur intrinsèque pour que le texte agrandi et les sauts de ligne explicites puissent agrandir l’action. Les icônes restent centrées de chaque côté du bloc de texte ; les états occupé et désactivé conservent cette géométrie. Toutes les lignes activent la même action et gardent un seul nom accessible.

Utilisez `KitAvatarGroup` pour un nombre borné de membres superposés. Fournissez `AvatarEntry` via `KeyedModel<K, AvatarEntry>`, résolvez jetons/générations avec `accept` et traitez l’action du compteur séparément. Réglez `max-visible`, `overlap` et la taille ; seules les entrées visibles sont montées. `KitStrings` nomme le groupe/compteur et les surcharges d’instance permettent un format personnalisé.

Composez les icônes intrinsèques dans un conteneur de la hauteur de ligne et centrez-les dans ce conteneur ; fixer leur taille ne centre pas leur cellule. Les chips de multi-select et tag-input mesurent leur hauteur de retour à la largeur disponible, en conservant les éditeurs natifs lorsque les modèles changent. Menu-bar et breadcrumbs réservent une gouttière stable de défilement horizontal en plus de leur hauteur de ligne complète. Les étapes indisponibles gardent une action transparente et le texte désactivé du thème ; les lignes de choix conservent leur propre fond désactivé. Une vue de texte virtuelle devrait remplir un cadre parent qui remplit l’espace disponible ; n’imposez un viewport fini explicite que pour obtenir cette taille fixe.

## Focus du calendrier et aide du sélecteur

KitCalendar utilise un seul focus clavier natif avec le rôle liste. Le focus accessible est délégué au jour actif, avec ses états sélectionné, désactivé et lecture seule. Les indices des cases restent stables quand les jours des mois adjacents sont masqués ou en géométrie RTL. Slint 1.18.1 ne fournit pas les rôles grille/ligne/cellule ; cette liste ne qualifie pas VoiceOver ou NVDA. KitDatePicker expose l’état ouvert de son bouton calendrier et protège son action accessible d’ouverture. Sa description est associée à l’éditeur natif et reste visible sous le champ. Pour les champs composés, show-description:false masque seulement la ligne d’aide ; description parvient toujours à l’éditeur natif.

### Texte, images et superposition

Utilisez `KitText.role` pour les titres, le corps et les légendes. Une couleur sémantique `tone` accompagne un état formulé en toutes lettres. Choisissez `font: monospace` pour un identifiant. Le texte revient à la ligne par défaut. Pour une légende de liste sur une seule ligne, bornez sa largeur et utilisez `wrap: no-wrap; overflow: elide;`. Le nom accessible conserve la chaîne entière.

Pour un en-tête à deux extrémités, placez les deux groupes dans `KitInline { alignment: space-between; }`. Insérez `KitDivider { orientation: vertical; }` entre les éléments d’une rangée de hauteur bornée. Fournissez votre logo bitmap ou vectoriel à `KitImage.source`. Donnez les deux dimensions du cadre pour y faire tenir l’image entière. À côté d’un titre, une image décorative se passe de nom. Pour un logo autonome, définissez `purpose: informative` et `label`.

Si un clic sur le fond doit retirer le focus d’un éditeur, superposez les enfants de `KitFocusBackground` dans leur ordre de déclaration. Les contrôles restent devant la surface de clic. Dans une modale, renseignez le `modal-layer` correspondant. Pour naviguer entre écrans, utilisez les routes et les transitions de `KitRouter` et `KitScreen`.
