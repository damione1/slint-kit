---
layout: base.njk
locale: en
title: "Themes and accessibility"
translationKey: "guides/themes/"
permalink: "{{ 'guides/themes/' | localeUrl(locale) }}index.html"
---

# Themes and accessibility


A theme is a `KitTheme` value. Pass it to each composed component; the public defaults are `KitThemes.light` and `KitThemes.dark`. Use the same value for the window background and text colors.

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

## Semantic colors

Custom themes provide canvas, surface, raised surface and inset surface (`surface-inset`, the well of `SurfaceLevel.inset`); primary, secondary and placeholder text; accent, on-accent, accent hover and pressed, subtle accent and text selection; danger with its hover and pressed tones, success, warning and information with their subtle backgrounds; subtle and strong borders; the rest fill and edge of secondary controls (`control-fill`, `control-border`) and the fill and ink of selection marks (`choice-fill`, `on-choice-fill`: checked boxes, radio dots and on switches), the off switch thumb (`choice-thumb`) and the fill of editable fields (`field-background`); hover, pressed and disabled colors; scrim; `reduced-motion` and `text-scale`. Beyond colors, a theme carries typed token groups: `shape` (radii by role for controls, containers, overlays and pills, plus border widths), `elevation` (a level per role, and a key and an ambient shadow layer per level), `focus` (ring style, width, offset and colors), `typography` (family, weights, sizes from caption to display), `spacing` (a base unit and the height and paddings of each `ControlSize`) and `motion` (fast, base and slow durations, plus `repeat-delay` and `repeat-interval` for press-and-hold repetition). Slint has no spread syntax and an omitted struct field silently becomes zero or transparent, so write a custom theme as a complete literal, or copy a shipped theme and change fields from Rust. The [public theme declarations](https://github.com/damione1/slint-kit/blob/main/crates/kit-slint/ui/theme.slint) define the complete contract.

Themed scroll containers reserve a stable gutter for each scrollbar axis whose policy is not `always-off`, including when an `as-needed` bar is hidden. Bind width-sensitive content to `visible-width` and height-sensitive content to `visible-height`; these exclude the reserved space. `KitScrollArea.overlay-scrollbars: true` opts back into bars over content and requires the caller to protect control edges.

Keyboard scrolling is opt-in. `KitScrollArea.focusable: true` makes the viewport a tab stop with the theme's inset focus ring; give it a `label`. Arrows, Page Up/Down, Space (Shift+Space reverses), Home and End scroll it, and keys left unhandled by focused content scroll it too. Set `axes` to `ScrollAxes.horizontal` or `.both` for horizontal or two-axis content, `scroll-to-end()` to jump to the end, and read `at-start`, `at-end` and `edge-reached(ScrollEdge)` for infinite loading or scroll shadows.

Each component defaults to `KitThemeContext.current`, initially `KitThemes.light`. Assign it once for the window's default presentation. An explicit `theme` overrides that component and its internal controls. `KitAlert`, `KitToast` and `KitToastHost` have no `theme` property: they draw the [component styles](#component-styles) of the window. Children supplied by the application through `@children` keep their own defaults: pass the parent theme explicitly when composing a themed region. To switch the window default from Rust, re-export `KitThemeContext` from the main Slint file, then call `KitThemeContext::get(&window).set_current(theme)`.

`ButtonIntent` has `primary`, `secondary`, `outline`, `quiet`, `destructive`, `success`, `warning`, `information` and `link` variants. `secondary` is a filled neutral surface, `outline` a transparent bordered control and `quiet` a borderless one. Feedback uses semantic severity and tone enums. Choose a state by meaning, then let the theme supply its color. Avoid conveying an error solely through a red border; keep the message and field label available.

Each `AlertSeverity` takes its own subtle background, border and mark from the `information`, `success`, `warning` and `danger` tokens and their `*-subtle` backgrounds, so alerts stay distinguishable without reading their titles. Kit scroll containers, lists and tables draw their bars with [KitScrollBar](/components/scroll-bar/), which follows the theme. A std-widgets `ScrollView` or `ListView` in application code keeps the Slint style and `Palette.color-scheme`.

## Built-in Tailwind presentation

The kit ships one Tailwind-inspired visual system, with light and dark modes. `KitThemes.light` and `.dark` supply its slate surfaces, indigo actions, semantic feedback colors, typography, spacing, focus rings, elevation and Lucide icons. The standard `slint_kit_build::compile("ui/app.slint")` integration registers everything needed for the components.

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
        KitButton { text: "Continue"; }
    }
}
```

**Inter is an optional font.** Import `{ InterFont } from "@kit-fonts/inter.slint"` and set `default-font-family: InterFont.family` on the window to use it, as the documentation examples do. Without this import, the theme uses the application's font. The four static weights total about 1.6 MB of source files; embedded applications can choose a font appropriate to the device.

For application library aliases, start with `slint_kit_build::config_with_libraries(...)`, then use `slint_kit_build::compile_with_config("ui/app.slint", config)`. The helper preserves application aliases and reserves `kit`. Component height stays intrinsic: content and padding can require more room than the nominal size.

The palette derives from Tailwind CSS under MIT, Inter is under the SIL Open Font License and Lucide carries ISC/MIT notices. Keep the [third-party notices](https://github.com/damione1/slint-kit/blob/main/THIRD-PARTY-NOTICES.md). Shadow support depends on the renderer; borders preserve surface boundaries when shadows are unavailable.

## Local changes and composed regions

Use the theme for shared identity, `control-size` for density, and local properties for an intentional exception. Their defaults remain bound to the active recipe; changing the corner radius or padding keeps hover, focus, disabled and validation behavior.

| Component | Local presentation |
| --- | --- |
| `KitButton`, `KitIconButton`, `KitPressable` | `corner-radius`, `padding-inline`, `padding-block`, `text-size`, `text-weight` |
| `KitTextField` and its derived field types | `corner-radius`, `padding-inline`, `padding-block`, `text-size`, `leading-icon`, `trailing-icon`, `decoration`, `underline-segments` |
| `KitCard`, `KitSurface` | `corner-radius`, `elevation`; existing inset and gap properties |
| `KitCheckbox`, `KitSwitch`, `KitOption`, `KitNavigationAction` | inherited Pressable settings on their label and surface; indicator geometry still follows the family recipe |
| `KitAlert` | `corner-radius`, `inset` (length); severity keeps resolving its colors |

Composite groups, selects, tabs and menus retain their theme, size and composition contracts; the table does not imply the same local properties exist on every container. Field labels and helper/error messages keep their typography roles rather than inheriting the editor’s `text-size`.

```slint
import { KitButton, ButtonIntent, KitThemeContext } from "@kit";
import { LucideIcons } from "@kit-icons/all.slint";

component ExportAction inherits KitButton {
    text: "Export";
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

`text-size` is a rendered length. Its default includes the theme's text scale; bind a custom text size to `theme.text-scale` too when it must follow that preference. A full `recipe` replacement is an advanced override: preserve every field and the state logic it owns instead of constructing a partial struct literal.

A local region needs explicit bindings for application-supplied children:

```slint
import { KitCard, KitButton, KitThemes } from "@kit";

component DarkPanel inherits KitCard {
    theme: KitThemes.dark;
    KitButton { theme: root.theme; text: "Continue"; }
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

A neighboring control without an explicit theme still uses the window context. This is an explicit composition contract, not a CSS ancestor cascade.

## Icons

`KitIcon` and `KitIconButton` paint an `IconGlyph`. The kit's own glyphs are `KitGlyphs` (`KitGlyphs.check()`, `KitGlyphs.chevron-down()`…). Every [Lucide](https://lucide.dev) 1.64.0 icon is also available: `@kit-icons/all.slint` exports `LucideIcons`, and each Lucide category has its own file with the same glyphs, for example `LucideArrows` in `@kit-icons/arrows.slint`. Each icon is a named function, so a misspelt name fails at compile time, and only the icons an application calls reach its binary.

[Browse all Lucide icons and copy their integration](/components/icon/).

```slint
import { KitIcon, KitIconButton, IconPurpose } from "@kit";
import { LucideIcons } from "@kit-icons/all.slint";

component Toolbar inherits HorizontalLayout {
    spacing: 8px;
    KitIconButton { glyph: LucideIcons.trash(); accessible-name: "Delete"; }
    KitIcon { glyph: LucideIcons.cloud-check(); purpose: IconPurpose.informative; label: "Saved"; }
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

Icon size follows `control-size` (14, 16 or 20 px) multiplied by the theme's `text-scale`. Icons inside controls use their host's size: `KitIconButton`, field actions, select and combobox chevrons and check marks, and number stepper buttons; a field's clear or reveal button grows with its icon at 200% text. The stroke width comes from the theme's `shape.icon-stroke` token, 2 in every shipped theme. With the default `stroke-mode: IconStroke.scaled` the token is in grid units and scales with the icon, as in SVG: Lucide's 2 units on 24 draw 1.33 px at 16 px and 2.67 px at 200% text. With `IconStroke.absolute` the stroke stays 2 px at every size. An `IconGlyph` has a `stroke` layer and a `fill` layer (empty for most icons): a few Lucide icons, such as `tag` or `palette`, have filled dots, painted with the same `ink`. Pass `ink` from the surrounding recipe. An icon is decorative by default and stays out of the accessibility tree; when it carries meaning that no nearby text gives, set `purpose: IconPurpose.informative` and a `label`, and it is announced as an image.

Built-in control icons read semantic roles from `theme.icons`, a `KitIconSet`. The built-in theme supplies Lucide glyphs for those roles. Override a role in a copied theme to change its consumers, or use a control’s explicit glyph property where available. Selects, comboboxes, disclosure rows and sorted table headers turn their chevron when they open, close or change direction, over the theme's `motion.fast` duration or at once with `reduced-motion`. At rest the chevron is drawn unrotated, so it points the right way under every renderer. Chips mark removal with the close glyph.


The Lucide files are generated from a vendored release and never edited by hand. Lucide is under the ISC license, and the icons it derives from Feather are also under the MIT license; both notices are in [THIRD-PARTY-NOTICES.md](https://github.com/damione1/slint-kit/blob/main/THIRD-PARTY-NOTICES.md) and ship with the crate.

## When the focus ring shows

Kit controls follow the web `:focus-visible` rule. A pointer press moves focus without painting a ring. Tab and arrow navigation paint it. Focus moved from code, such as returning it to the button that opened a panel, shows the ring only if the latest input was the keyboard, which is also the state before any input. This applies to buttons, tabs, menus, lists, tables, calendars, choices, sliders, the color wheel, the keypad and scroll areas, and to any row painted through `focus-indicated`. Text editors keep their focus edge however they were focused.

The window-level `KitInputModality` global holds the latest input. Kit controls update it. If your own `TouchArea` handles a press and then moves focus from code, call `KitInputModality.note-pointer()` first. If your own `FocusScope` consumes the keys that move focus, call `KitInputModality.note-key(event)`, for example from `capture-key-pressed`, and return `reject`. Control, Alt and Meta shortcuts do not count as keyboard navigation. `KitRouter`, `KitDialog`, `KitForm` and `KitFocusBackground` already report the keys pressed inside them. If you override `capture-key-pressed` on one of these, report the key yourself.

## Size and layout

`ControlSize` is `compact`, `medium` or `comfortable`. `ControlWidth.intrinsic` preserves the component's content width; `fill` asks it to use the space allocated by its layout. Most component heights are intrinsic. Set a finite viewport for [virtualized data components](/components/#data), and keep their model identity stable while scrolling.

`LayoutSpace` provides shared inset and gap values. `KitCard` and `KitHero` accept these values. Prefer [KitStack](/components/stack/), [KitInline](/components/inline/) and the other layout wrappers when their shared spacing contract suits the application.

## Runtime theming

Let the user choose light, dark or the system appearance, and change theme tokens while the application runs. The choice is the `ThemeMode` enum (`light`, `dark`, `system`), never a string. `KitThemes.resolve(mode, system)` returns `KitThemes.light` or `KitThemes.dark`; `KitThemes.is-dark(mode, system)` answers the same question as a `bool`. `system` is the `ColorScheme` that the operating system reports. It selects the dark theme only when it is `ColorScheme.dark`: a platform that reports `ColorScheme.unknown` shows the light theme.

Read the system scheme from `Palette.color-scheme` (`std-widgets.slint`). Read it once, before the window writes to it: a write to `Palette.color-scheme` replaces the system value. Keep the value in your own property.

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
            text: root.dark ? "Dark" : "Light";
            activated => { root.mode = root.mode == ThemeMode.light ? ThemeMode.dark : root.mode == ThemeMode.dark ? ThemeMode.system : ThemeMode.light; }
        }
    }
}
```

If the window also drives std-widgets controls, assign `Palette.color-scheme` from `dark` after you have stored the system value, as the showcase does. The showcase theme button cycles light, dark and system, and can be tried natively (`cargo run -p kit-showcase`) and in the browser preview.

**Override tokens at runtime.** A theme is a plain value. Copy a shipped theme, change the tokens you need and assign the result to `KitThemeContext.current` (or to the `theme` property of a subtree). A brand accent changes `accent`, its hover and pressed tones, and the focus ring color. Apply the override again whenever the mode changes, because `resolve` returns the shipped theme without it. An application that also overrides [component styles](#component-styles) changes its tokens through its own synchronous theme function instead.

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

**Persist the choice in the host.** The kit stores nothing. Convert the enum to a stable name with an explicit `match` that lists every variant, and parse the stored text once, when the application starts.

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

Fall back to `ThemeMode::System` when nothing is stored or `parse_mode` returns `None`. The kit does not observe the operating system after startup in this flow: a live change of the system appearance reaches an application only when its Slint backend reports it through `Palette.color-scheme`, and only while the application has not written that property.

<h2 id="component-styles">Component styles</h2>

`KitAlert`, `KitToast` and `KitToastHost` have no `theme` property. Each draws every value from a style: a struct built from three shared atoms, `KitPaint` (`fill`, `ink`, `border`), `KitTextStyle` (`family`, `size`, `weight`) and `KitBox` (`padding-inline`, `padding-block`, `gap`, `radius`, `border-width`, `min-height`). The window-level global `KitStyleContext` holds them: `alert` is a `KitAlertStyles` and `toast` a `KitToastStyle`. Their defaults come from the tokens of `KitThemeContext.current`, through `KitStyles.alert-styles(theme)` and `KitStyles.toast-style(theme)`. The other components keep their `theme` property and their recipes.

| Style | Fields |
| --- | --- |
| `KitStyleContext.alert.base` | `box`, `paint` and `glyph` (information severity), `dismiss-glyph`, `title`, `message`, `title-ink`, `message-ink`, `copy-gap`, `actions-gap`, `inline-copy-minimum` |
| `KitStyleContext.alert.success`, `.warning`, `.error` | `paint` (`fill` tints the alert, `border` is its edge, `ink` tints the mark) and `glyph` |
| `KitStyleContext.toast` | `box`, `paint` (`ink` is the title ink), `shadow`, `dismiss-glyph`, `title`, `message`, `error-ink`, `message-ink`, `copy-gap`, `stack-gap` (between the toasts of a host) |

Start from the kit value and assign the fields you want to change. Do not write a complete style literal: a field added by a later release would be zero.

```slint
import { KitStyleContext, KitThemeContext, KitThemes, KitAlert, KitButton, AlertSeverity } from "@kit";

export component Example inherits Window {
    preferred-width: 420px;
    preferred-height: 220px;
    in-out property <bool> dark;
    // The one place that changes the theme: tokens first, then the overrides.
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
        KitAlert { severity: AlertSeverity.error; title: "Upload failed"; message: "The connection was lost."; }
        KitButton { text: root.dark ? "Light" : "Dark"; activated => { root.show(!root.dark); } }
    }
}
```

**Change the theme in one synchronous function.** A style follows the tokens until one of its fields is assigned. From then on it keeps its values, so a later change of `KitThemeContext.current` does not reach it. `KitStyleContext.reset()` recomputes every style from the current tokens and drops the overrides; `KitStyleContext.use-theme(theme)` sets the tokens and resets in one step. Both assign the styles, so the styles do not follow the tokens again afterwards: once an application has called either, every later theme change goes through `use-theme`. Write one public function that calls `use-theme` and then assigns your overrides, and call it from a callback or from Rust each time the theme, the text scale or a token changes. Do not do this in a `changed` handler: Slint runs it later, and a frame drawn before it shows the new tokens with the previous styles. An application that overrides no style and never calls `reset()` or `use-theme` needs none of this: assigning `KitThemeContext.current` is enough.

**From Rust**, call that function (`app.invoke_show(true)`), or read and write a whole style after re-exporting the global from your main Slint file with `export { KitStyleContext }`. A field named `box` is `r#box` in Rust.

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

These three components always draw the window styles: an explicit `theme` on a parent region does not reach an alert or a toast placed inside it.

<h2 id="text-scaling-and-motion">Text scaling and motion</h2>

For 200% text, copy a theme value and set its `text-scale` to `2`. Let text and control heights grow instead of clipping them inside fixed-height content.

`KitTheme.reduced-motion` remains the application override. Set it to `true` to disable kit `animate` transitions, park progress marks and stop the decorative spinner/pulse timers. Keep it connected to an application preference or a host integration; Slint 1.19 exposes no public Slint or Rust getter for the system motion preference.

| Platform / effect | Slint 1.19 behavior |
| --- | --- |
| Windows with winit; Android | Reads the system preference automatically for `animate` blocks and SDK scrolling: smooth reveals, wheel movement, flinging and edge snap-back. Direct pointer panning still works. |
| macOS, Linux, iOS, Web; other backends | Does not read the system preference. The application must set `theme.reduced-motion` for kit effects and use `KitThemes.scroll-behavior(theme)` for custom native reveals. |
| `Timer` and `animation-tick()` effects, on **every** platform | The system preference does not stop them. Button busy marks, `KitSpinner`, `KitSkeleton` pulses and indeterminate progress still require the application flag, including on Windows and Android. |

The flag cannot re-enable an animation suppressed by the system. A system preference change affects animations started afterwards; an already running animation finishes at its own pace. The flag is not a global SDK scrolling preference: the kit guards its reveal helpers, but applications must configure their own scrolling and inertia where needed. Functional timers for focus, validation, held actions and deferred placement keep running. Public choice and scrollbar recipe `transition` values still become zero with the application flag; custom nonzero recipe durations remain honored when motion is allowed. See [Slint 1.19 reduced motion](https://releases.slint.dev/1.19.0/docs/slint/reference/language/animations/#reduced-motion).

```rust
let mut theme = window.get_theme();
theme.reduced_motion = true;
window.set_theme(theme);
```

## Verify the native experience

Check light and dark themes, 200% text, keyboard navigation, focus visibility and disabled actions in the actual application. Preserve the native text editor for caret, selection, undo and IME. Provide meaningful accessible names, particularly for icon buttons, custom pressables and focus targets.

The site includes browser previews and native captures; their captions identify the rendering environment. A rendered example does not certify a screen reader, IME behavior, external file dropping or another backend. Native device and assistive-technology qualification belongs to the consuming application's target platforms. [Announced and qualified targets](/guides/getting-started/) names the OS, backend and renderer behind each proof the kit publishes, and what no proof covers. [Slint accessibility documentation](https://docs.slint.dev/latest/docs/slint/guide/development/best-practices/#accessibility) describes accessibility properties and native inspection practices.

Use `KitAvatar` with `AvatarInteraction.action` for profile navigation: supply an action name and handle `activated`. Static avatars remain images. `KitBadge` and `KitStat` accept optional `leading-icon` glyphs; keep the accompanying status and value readable. Underlined OTP fields still use one native editor. Match visual `slots` with the host’s accepted code length. Tooltips on Kit buttons should bind `target-focused` to `focus-visible`, preserving hover help without turning a pointer click into a keyboard popup.

Custom `KitTypography` values must include `family-monospace`, used by code entry fields. The shipped themes embed and register JetBrains Mono Regular (OFL 1.1) through `@kit-fonts/monospace.slint`, so digits, wide letters and password dots keep equal advances in native and WebAssembly builds. A generic system `monospace` name is not sufficient on all backends. A custom code font must be registered, genuinely monospaced and cover the input alphabet and mask glyphs. `KitTextField.text-cell-width` measures the actual zero glyph for skins that align code cells.

For sliders in a scrollable modal, opt into `KitScrollArea.pan-policy: children-first`. Interactive children keep a press through release; begin a drag on background or text to scroll. Background panning is direct, without inertia. Wheel scrolling, bars and focus reveal keep working. The default `native` policy preserves Slint arbitration.

For a custom solid selected control, `KitThemes.selected-inset-focus(theme)` uses the theme’s `on-accent` ink with the shared inside-ring geometry. `KitThemes.inset-focus(theme)` keeps the regular focus color on neutral surfaces.

Button busy marks use `theme.motion.fast` and remain static when `theme.reduced-motion` is true. Set `busy-label` to the localized explanation of pending work; it becomes the button’s accessible description while busy.

Buttons accept `ButtonIntent.success`, `.warning` and `.information`. Their palettes include base/hover/pressed colors and independent `on-success`, `on-warning` and `on-information` inks. Destructive actions read `on-danger`; they do not inherit `on-accent`. When authoring a complete `KitTheme` literal, supply every new palette field; copying a shipped theme and changing named fields avoids zero defaults.

`ButtonIntent.link` is an inline text action with accent ink, underline and transparent hover/pressed/disabled fills. It retains button semantics and native activation: your activated handler chooses any navigation. Slint1.18.1 provides no separate accessible link role. `ButtonRecipe.underline` is a recipe decoration field; complete custom recipe literals must set it.

`KitTheme.geometry` owns icon/choice size scales, scrollbar thickness/insets/thumb limits, content-width presets, busy marks, avatar defaults, step markers and drop-zone bounds. These values retain the default presentation while custom themes can change them. `KitIcon`, `KitScrollBar`, `KitSurface` and `KitCard` expose complete `recipe` inputs; cards also expose `level`, and containers expose `max-content-width`. Prefer a recipe returned by KitThemes and change named fields. The surface/card key shadow follows its recipe unless an explicit elevation selects another theme shadow.

When migrating a complete theme literal, add every `KitGeometry` field in both modes. `KitThemes.choice-box-size(theme, size)` and `KitLayoutMetrics.width-limit(theme, value)` now take the theme explicitly so local themes are honored.

`KitSurface` and `KitCard` retain their inherited Rectangle painting. Their `SurfaceRecipe` applies fill, border, radius and elevation, and only `shadow.offset-y`, `shadow.blur` and `shadow.color`. `ambient-shadow` and `shadow.spread` are not painted by these two components. An explicit `elevation` different from `recipe.elevation` selects the main shadow from the theme. `KitDialogPanel` uses the elevated composition, which paints both recipe shadow layers with their spreads.

Avatar explicit `size` is exact and its initials follow the diameter. Use `AvatarSize.compact/medium/large` for text-scaled presets; their dimensions and initials ratio live in geometry. An empty avatar uses theme.icons.avatar and a localizable fallback label. Status decorations enter through @children.

Avatar `tone` selects the existing neutral/accent/status palette while its default remains accent. Status tones use subtle fills and readable foregrounds.


`KitSteps.orientation` supports vertical and horizontal arrangements, with optional connectors and per-step descriptions. Enable interaction explicitly and give the group an accessible name. `KitTimeline` uses the semantic row tone for its marker or decorative glyph; neutral is the default. Labels must carry status meaning independently of color or icons.


KitSteps retains spacing as a public input; its Rectangle container uses internal horizontal/vertical layouts. Move former inherited layout padding to a surrounding layout.


## Right-to-left presentation

Set `theme.direction: ChoiceFlow.right-to-left` for logical leading/trailing icons, badge labels, scrollbar gutters and chat start/end sides. Step markers follow the same direction. Choices inherit it as their default `flow`, which still accepts a local override. The shipped themes default to left-to-right; complete custom `KitTheme` literals must include direction.

Slint 1.18.1 has no general layout-direction or automatic layout mirroring property. This setting mirrors kit-positioned chrome; it does not rewrite your `@children` layouts, reverse data order, change horizontal scroll coordinates, or transform supplied glyphs. Arrange application layouts explicitly and use appropriate directional icons. Native text shaping, selection, caret and bidirectional behavior remain Slint’s; qualify Arabic/Hebrew editing and assistive technology on the target backend.

Theme direction does not add a general Slint mirroring service: native text and focus traversal keep engine behavior, caller child layouts remain explicit, and scroll coordinates retain the documented positive-content/negative-offset convention.


`ScrollFrame` is a public `@kit` composition primitive for a finite two-axis viewport. Supply `content-width` and `content-height`; its children retain native editing. Observe negative `content-x/y`, `visible-width/height` and the relative physical `viewport-x` to align external headers. It supplies themed gutters, policies and `scrolled`, with no viewport keyboard role. `enabled` gates bars/direct panning, while native wheel scrolling remains available. `KitScrollArea` remains the complete vertical wrapper. RTL table headers and cell reveal use this same measured viewport origin.

`KitButtonGroup` names related commands and supports orientation and optional wrapping. `attached: true` styles model-backed actions as a single non-wrapping strip with a shared outline, separators and inside focus; it ignores spacing/wrap. Custom children keep their explicit styling. The container now uses a Rectangle and an internal FlexboxLayout; spacing/alignment remain public, while former inherited HorizontalLayout padding properties move to the surrounding layout.

`KitColorWheel` reads its minimum, preferred diameter and marker dimensions from `KitTheme.geometry.color-wheel-*`, scaled by `text-scale`. Complete geometry literals must include `color-wheel-minimum`, `color-wheel-diameter`, `color-wheel-indicator-size` and `color-wheel-indicator-border-width`. The spectrum represents user color data and is independent of the theme. Filled slider solid paints preserve rounded track corners on the software renderer; gradient paints keep their partial-fill coordinate space and its documented upstream clipping limit.

KitButton keeps its single-line elided label by default. Set `text-wrap: word-wrap` (or `char-wrap`) for a multiline action, then constrain the available width with the surrounding layout or `control-width: ControlWidth.fill`. Leave the height intrinsic so enlarged text and explicit line breaks can grow the action. Leading/trailing icons remain centered beside the text block; busy and disabled states retain its geometry. All lines activate the same action and keep one accessible name.

Use `KitAvatarGroup` for bounded overlapping members. Supply `AvatarEntry` through `KeyedModel<K, AvatarEntry>`, resolve tokens/generations with `accept`, and handle the separate overflow action. Set `max-visible`, `overlap`, a preset or exact size; only the visible entries mount. `KitStrings` supplies group/overflow names, and instance text overrides allow custom count formats.

Compose intrinsic icons inside a row-height wrapper and center the icon within that wrapper; assigning a fixed icon size does not center its cell. Multi-select and tag-input chips measure their wrapping height at the available width, retaining native editors as models change. Menu bars and breadcrumbs reserve a stable horizontal scrollbar gutter in addition to their full row height. Unavailable steps keep their action transparent and use the theme’s disabled text; choice rows retain their own disabled fill. A virtual text view should fill a parent frame that fills available space; use an explicit finite viewport only when the caller wants that fixed size.

## Calendar focus and picker help

KitCalendar uses one native keyboard scope with list semantics. Accessible focus delegates to the active day, carrying its selected, disabled and read-only state. Calendar-slot positions stay stable when adjacent-month days are hidden and when geometry is RTL. Slint 1.18.1 has no grid/row/cell roles; this list representation does not qualify VoiceOver or NVDA. KitDatePicker exposes its calendar button’s expanded state and guards its accessible expand action. Its description is associated with the native editor and remains visible below the field. For composed text fields, show-description:false hides only the helper row; description still reaches the native editor.

### Text, images and layered content

Use `KitText.role` for titles, body copy and captions. A semantic `tone` accompanies a written status. Set `font: monospace` for an identifier. Text wraps by default. For a single-line list caption, constrain the width and set `wrap: no-wrap; overflow: elide;`. The accessible label keeps the full string.

For a two-ended header, put the leading and trailing groups in `KitInline { alignment: space-between; }`. Put a `KitDivider { orientation: vertical; }` between items in a row of finite height. Use `KitImage.source` for a host-supplied bitmap or vector logo. Set both box dimensions to contain the entire image. A decorative image beside a title needs no label. Set `purpose: informative` and `label` for a standalone logo.

Place overlapping children in declaration order inside `KitFocusBackground` when unused space should release an editor's focus. Controls stay above the click surface. Set the matching `modal-layer` inside a modal. For navigation between screens, use the route and transition contracts of `KitRouter` and `KitScreen`.
