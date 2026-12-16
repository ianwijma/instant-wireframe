# Examples

Thirteen complete files in `../examples/`, each with a rendered image in `../assets/`. Every one renders with no warning and passes `wf -f FILE --check --no-config` with no findings ([scripts/check-skill.sh](https://github.com/ianwijma/instant-wireframe/blob/main/scripts/check-skill.sh) in the repository checks both). Open the closest `.wf` file with your file tools, copy it, change text and numbers. Do not view all the images: pick one.

```sh
wf -f ../examples/login.wf --check --no-config     # exit 0, no findings
wf -f ../examples/login.wf -o login.png -x 0.75    # small PNG
```

Patterns used throughout: 16 or 24 px side margins, 44 to 48 px fields, rows stepped by a fixed height, muted small text (`.m .13`) under bold titles, docked bars without numbers, colour flags for error and status.

| File | Size | Shows |
|---|---|---|
| [login](../examples/login.wf) | phone | form, error state (`.red` outline and note), divider with text, secondary buttons |
| [list](../examples/list.wf) | phone | docked bars, search, `seg`, hand-built rows, status `badge` in `.red` and `.green` |
| [detail](../examples/detail.wf) | phone | hero `i`, price, `p`, `chip`, two buttons side by side |
| [settings](../examples/settings.wf) | phone | `tog`, `seg`, `slider .pN`, `sel`, `chk`, section labels, a `.red` sign-out |
| [dashboard](../examples/dashboard.wf) | desktop, grid | `g 24 15`, `side`, stat cards with `.green` and `.red` deltas, `chart .nN`, `list`, `table .nN` |
| [modal-blur](../examples/modal-blur.wf) | phone | `blur`, `dim`, `modal` with an explicit box |
| [sheet](../examples/sheet.wf) | phone | `sheet` plus content, `dim` over a map |
| [onboarding](../examples/onboarding.wf) | phone | illustration, page dots, one primary action |
| [empty-state](../examples/empty-state.wf) | phone | centred icon, headline, help line, two actions |
| [table](../examples/table.wf) | laptop | `side`, toolbar of inputs and chips, `table .n8`, pagination |
| [tablet-split](../examples/tablet-split.wf) | tablet | list pane and detail pane in one screen |
| [gallery](../examples/gallery.wf) | custom | every widget once, with its command named above it |
| [style-demo](../examples/style-demo.wf) | custom | small screen for `-s all` |

## Images

![login](../assets/login.png)
![list](../assets/list.png)
![detail](../assets/detail.png)
![settings](../assets/settings.png)
![dashboard](../assets/dashboard.png)
![modal-blur](../assets/modal-blur.png)
![sheet](../assets/sheet.png)
![onboarding](../assets/onboarding.png)
![empty-state](../assets/empty-state.png)
![table](../assets/table.png)
![tablet-split](../assets/tablet-split.png)

The gallery is in [commands.md](commands.md) and the style demo in [styles.md](styles.md).

## Recipes in the spec

More worked, warning-free recipes are in [docs/wf-language.md](https://github.com/ianwijma/instant-wireframe/blob/main/docs/wf-language.md) section 10: text fitting (10.1), safe content area (10.2), grid divisors (10.3), dialog and sheet over a page (10.4), several screens in one image (10.5), annotations and error states (10.6), repeated structures such as a calendar (10.7), which component for what (10.8).
