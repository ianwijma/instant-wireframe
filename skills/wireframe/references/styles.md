# Styles

Eleven built-in styles. Pick with `-s NAME`, or set a file default with a `style NAME` line (`-s` wins).
Same source, every style (rendered from `../examples/style-demo.wf`, numbered in this order):

![All styles](../assets/style-demo.png)

```sh
wf -f screen.wf -s all -o all.png -x 0.5          # every style on one sheet
wf -f screen.wf -s clean,sketch,dark -o cmp.png   # a chosen few, in the order given
wf -f screen.wf -s blocks -o screen.png           # one style
```

Look at a comparison sheet once, then render the chosen style alone. An unknown name warns `unknown style "x"; valid: ...` and is skipped (the file's `style` line, else `clean`, is used when no valid name is left). Precedence: `-s`, then the file's last `style` line, then the config file default (skipped by `--no-config`), then `clean`. `style` takes the raw rest of the line: `style dark`, never `style "dark"`. `wf validate` uses one style: the first valid name of `-s`.

| # | Style | Look | Use it for |
|---|---|---|---|
| 1 | `clean` | white, dark grey lines, sans font | default. Specs, handoff, anything that should look tidy |
| 2 | `sketch` | warm paper, wobbly double lines, hatching, hand font | early ideas, "this is a draft" feel, user interviews |
| 3 | `drawn` | like sketch, rounder, other hand font | friendly sketch alternative |
| 4 | `blueprint` | blue background with grid, white mono capitals | technical look, architecture and layout reviews |
| 5 | `dark` | dark grey surfaces, light text | dark mode screens |
| 6 | `whiteboard` | thick navy marker lines, marker font | workshops, brainstorming, slides |
| 7 | `notebook` | dotted paper, thin grey wobbly lines | design notes, journal feel |
| 8 | `terminal` | black with green mono text | CLI or dev-tool UIs |
| 9 | `blocks` | no outlines, text drawn as grey bars, grey shapes | judging layout and hierarchy without wording. Hides what the text says |
| 10 | `spec` | clean plus rulers every 50 px and an `x,y WxH` label on every box in pink | measuring and debugging positions |
| 11 | `bold` | heavy black outlines, black buttons, bold text | slides, presentations, high contrast |

## Notes

- Text size scales per style: sketch 1.15, drawn 1.12, notebook 1.05, bold 1.08, blueprint and terminal 0.92. Hand fonts are wider, so check long labels in the final style.
- `blueprint` upper-cases all text. `blocks` shows no text at all, so do not use it when the words matter.
- `spec` adds 38 px of margin for the rulers (other styles 20). Labels are small: render it at `-x 1`.
- `sketch`, `drawn`, `notebook`, `whiteboard` are hand-wobbled: `--seed N` gives another wobble, same seed gives the same picture. `chart` bar heights and `table` cell bars also depend on the seed.
- Dim strength is part of the style (0.45 clean, 0.55 blueprint, 0.6 dark and terminal), so a bare `dim` looks right in each.
- No style adds colour by itself: primary and selected elements use ink or a neutral fill, colour comes only from flags. Styles whose base colours are not neutral: `terminal` (green ink), `blueprint` (blue paper), `whiteboard` (navy ink). `spec` keeps its pink rulers and labels.
- Colour flags `.red .green .blue .orange .gray` work in every style: each style has its own shade, always readable on its background (spec section 7.1). In `blocks` they colour the bars and fills.
- Planning width for text is characters x 0.6 x size in every style. Hand-drawn and mono styles are a little narrower, bold is wider, so the same rule holds with 10 percent slack.
- SVG output (`-o x.svg`) uses the style's font names; PNG output embeds the fonts, so prefer PNG for sharing.
