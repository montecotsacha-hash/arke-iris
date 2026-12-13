<p align="center">
  <img src="docs/screenshots/mark.png" width="88" alt="Le logo Arke Iris : un carré arrondi dégradé lavande avec un A iris sombre">
</p>

<h1 align="center">Arke Iris</h1>

<p align="center">
  <b>Une version non officielle d'Arke, avec une palette iris, une teinte adaptée au fond d'écran, des animations fluides et un logo plus discret.</b><br>
  Basée sur <a href="https://github.com/Koimsurai/Arke">Arke 0.12.3</a> · Windows 10 et 11 · Rust et GPUI
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="Windows 10 et 11">
  <img src="https://img.shields.io/badge/Rust-GPUI-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="Rust et GPUI">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="AGPL-3.0">
  <img src="https://img.shields.io/badge/status-unofficial-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="Version non officielle">
</p>

<p align="center"><a href="README.md">English</a> · <b>Français</b></p>

<p align="center">
  <img src="docs/screenshots/hero.png" alt="Arke Iris avec le dossier Captures, une image sélectionnée et le volet d'aperçu">
</p>

> [!IMPORTANT]
> **Cette version est une personnalisation non officielle, pas une version officielle d'Arke.** Le moteur, l'intégration Windows et la majeure partie de l'interface sont le travail de [Koimsurai](https://github.com/Koimsurai) et des contributeurs d'Arke. Pour l'utilisation normale, les téléchargements et le support, utilisez le [projet d'origine](https://github.com/Koimsurai/Arke). Cette version n'est ni affiliée ni approuvée par les auteurs d'origine.

## Téléchargement

| Version | Fichier | Remarques |
| --- | --- | --- |
| **Installateur** (recommandé) | [arke-setup.exe](https://github.com/montecotsacha-hash/arke-iris/releases/latest/download/arke-setup.exe) | Windows 10 ou 11, x64. S'installe pour l'utilisateur courant, sans droits d'administrateur. |
| **Portable** | [arke.exe](https://github.com/montecotsacha-hash/arke-iris/releases/latest/download/arke.exe) | Aucune installation. Lancez le fichier depuis n'importe quel dossier. |

Toutes les versions : [page des versions](https://github.com/montecotsacha-hash/arke-iris/releases). Chaque fichier a une somme `.sha256` à côté.

Le programme n'est pas signé : Windows SmartScreen peut afficher un avertissement au premier lancement. Choisissez **Informations complémentaires**, puis **Exécuter quand même**. Cette version ne cherche pas les mises à jour ; téléchargez une version plus récente quand elle paraît.

## Ce que change cette version

| Changement | Effet |
| --- | --- |
| **Palette iris** | Un fond nuit, un accent lavande et des surfaces douces et superposées, en thème sombre comme en thème clair. |
| **Teinte du fond d'écran** | Le cadre, le papier, les couches flottantes et le fond Mica reprennent la teinte dominante du fond d'écran. C'est le réglage par défaut ; l'accent sert de repli. Le contraste du texte est préservé. |
| **Animations** | La fenêtre apparaît en fondu, les menus entrent en douceur, les onglets s'éclairent et dessinent leur rail d'accent, et le sélecteur de vue confirme le nouveau choix. Le réglage Windows « Effets d'animation » est respecté. |
| **Un logo plus discret** | Un A à sommet plat, tracé d'un seul geste, remplace le logo détaillé en forme de dossier. Le logo suit l'accent, et l'icône de la barre des tâches est une tuile lavande dégradée avec un A iris sombre. |

## En bref

| Détail | Valeur |
| --- | --- |
| **Base** | Arke 0.12.3 |
| **Plateforme** | Windows 10 et 11 |
| **Technologies** | Rust, GPUI, DirectX |
| **Licence** | AGPL-3.0 |
| **Statut** | Version personnelle non officielle |

## Apparence

<p align="center">
  <img src="docs/screenshots/appearance.png" width="880" alt="Réglages d'apparence d'Arke Iris avec l'accent iris et la teinte du fond d'écran">
  <br>
  <sub>L'accent iris et la teinte du fond d'écran sont les réglages par défaut. Le cadre reprend la teinte du fond d'écran.</sub>
</p>

Le fond d'écran est échantillonné sur un fil d'arrière-plan : aucune image n'attend le décodage. L'échantillonneur lit l'image active via Windows, la décode d'après son contenu (le fichier actuel est `TranscodedWallpaper`, sans extension), en garde une petite copie et choisit la teinte colorée la plus présente, pondérée par la saturation et les tons moyens. L'application applique ensuite cette teinte à la luminosité propre de chaque surface, avec une chroma bornée (OKLCH) : le contraste du texte reste inchangé. L'échantillon est repris au démarrage et quand Windows signale un nouveau fond d'écran : la teinte suit le bureau sans redémarrage.

Le fond d'écran de la machine utilisée pour ces captures est noir : le cadre est donc neutre sur les images. Un fond coloré teinte le cadre, le papier et le fond Mica avec sa teinte dominante ; en thème sombre, les menus et les infobulles prennent aussi cette teinte.

Plus de détails : [`docs/iris-changes.md`](docs/iris-changes.md).

## Notes de design

- **Surfaces.** `#0a0b0f` pour le cadre de la fenêtre, `#12141a` pour le papier et `#1e212a` pour les couches flottantes.
- **Accent.** Iris `#a78bfa` en thème sombre et `#5b46d9` en thème clair. La sélection, le focus, les onglets et les actions principales l'utilisent.
- **Animations.** 180 ms pour une surface qui entre ou se déplace, 100 ms pour un menu, 1600 ms pour l'éclat d'une copie. L'entrée de la fenêtre est stylée sur place avec un `Cue` : l'arbre en dessous n'est jamais remonté.
- **Logo.** Un A à sommet plat, de 16 unités, avec un trait de 1,6 unité. Il est dessiné comme un masque d'une seule couleur et teinté avec l'accent. L'icône de l'exécutable est générée à partir de la même forme.
- **Aucune nouvelle dépendance.** La teinte utilise la crate `image` déjà présente dans Arke.

## Compiler depuis les sources

**Prérequis**

- Windows 10 ou 11
- Rust (le dépôt fixe sa toolchain dans `rust-toolchain.toml`)
- Visual Studio Build Tools avec **Développement Desktop en C++** et un SDK Windows 10/11

```bash
cargo build --bin arke
cargo run --bin arke
```

La première compilation prend quelques minutes. L'exécutable de debug est `target\debug\arke.exe`.

## Statut

Arke Iris 0.12.3 est disponible en installateur x64 et en version portable sur la [page des versions](https://github.com/montecotsacha-hash/arke-iris/releases). Le code de ce dépôt correspond à cette version. Elle n'est pas signée, Windows peut donc afficher un avertissement au premier lancement, et elle ne cherche pas les mises à jour. Les installateurs et les versions portables officiels sont sur la [page des versions d'origine](https://github.com/Koimsurai/Arke/releases).

## Crédits

- **Arke**, par [Koimsurai](https://github.com/Koimsurai) et ses contributeurs. Le moteur, l'intégration Windows, le design d'origine et la majeure partie de l'interface sont leur travail.
- **GPUI**, par [Zed Industries](https://zed.dev), le framework d'interface GPU sur lequel Arke est construit.
- Les autres README traduits présents dans ce dépôt viennent d'Arke.

Les changements de ce dépôt sont la palette, la teinte du fond d'écran, les timings des animations et le logo, ainsi que cette documentation et les captures.

## Licence

Arke Iris est distribué sous la **GNU Affero General Public License, version 3 uniquement**. Voir [`LICENSE`](LICENSE) et conservez [`NOTICE`](NOTICE) avec toute copie.

Si vous distribuez une version modifiée, l'AGPL vous demande de publier son code source sous la même licence et d'indiquer que vous l'avez modifiée. Ce dépôt est la source de la version présentée ici.
