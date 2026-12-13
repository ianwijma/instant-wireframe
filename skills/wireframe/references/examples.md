# Examples

Eleven complete screens. Each source is also a file in `../examples/` and renders with no warnings.
Copy the closest one, then change text and numbers. Render with:

```sh
wf -f ../examples/login.wf -o login.png -x 0.75
```

Patterns used throughout: 16 or 24 px side margins, 48 px fields, rows stepped by a fixed height, muted small text (`.m .13`) under bold titles, docked bars without numbers.

| Example | Size | Shows |
|---|---|---|
| [login](#login) | phone | form, centred title, divider with text, secondary buttons |
| [list](#list) | phone | docked bars, search, `seg`, hand-built rows, `badge` |
| [detail](#detail) | phone | hero `i`, price, `p`, `chip`, two buttons side by side |
| [settings](#settings) | phone | `tog`, `seg`, `slider`, `sel`, `chk`, section labels |
| [dashboard](#dashboard) | desktop, grid | `g 24 15`, `side`, stat cards, `chart`, `list`, `table` |
| [modal-blur](#modal-blur) | phone | `blur`, `dim`, `modal` with explicit box |
| [sheet](#sheet) | phone | `sheet` plus content, `dim` over a map |
| [onboarding](#onboarding) | phone | illustration, page dots, one primary action |
| [empty-state](#empty-state) | phone | centred icon, headline, help line, two actions |
| [table](#table) | laptop | `side`, toolbar of inputs and chips, `table`, pagination |
| [tablet-split](#tablet-split) | tablet | master list and detail pane in one screen |

## login

![login](../assets/login.png)

```wf
# Login screen. Phone, 24 px side margins, 48 px tall fields, 16 px between fields.
phone
status
ico 171 90 219 138
h 195 160 Welcome back .c
t 195 198 Sign in to continue .c .m

in 24 250 366 298 Email
in 24 314 366 362 Password
chk 24 382 200 402 Remember me
t 366 384 Forgot password? .r .m .13

btn 24 430 366 478 Sign in

l 24 520 165 520
t 195 512 or .c .m
l 225 520 366 520

btn 24 548 366 596 Continue with Google .s
btn 24 612 366 660 Continue with Apple .s

t 195 700 No account yet? Sign up .c .b
```

## list

![list](../assets/list.png)

```wf
# List screen: docked bars, search, segmented filter, repeating rows 72 px apart.
phone
status
nav Projects | Back | New
search 16 108 374 148 Search projects
seg 16 160 374 192 *All|Active|Archived

# row 1
av 16 212 60 256 WR
t 76 214 Website redesign .b
t 76 236 Due Friday, 6 tasks left .m .13
badge 336 218 366 236 3
l 16 280 374 280

# row 2
av 16 292 60 336 MA
t 76 294 Mobile app .b
t 76 316 Due next week, 12 tasks left .m .13
badge 336 298 366 316 8
l 16 360 374 360

# row 3
av 16 372 60 416 API
t 76 374 API documentation .b
t 76 396 Due in 3 weeks, 2 tasks left .m .13
l 16 440 374 440

# row 4
av 16 452 60 496 OB
t 76 454 Onboarding flow .b
t 76 476 No due date .m .13
l 16 520 374 520

# row 5
av 16 532 60 576 BL
t 76 534 Billing cleanup .b
t 76 556 Due in 2 months .m .13

tabs *Projects|Tasks|Inbox|Profile
```

## detail

![detail](../assets/detail.png)

```wf
# Detail screen: hero image under the nav bar, text block, action buttons pinned to the bottom.
phone
status
nav Product | Back | Share
i 0 96 390 376 Product photo

h 16 396 Linen armchair
t 16 436 $249.00 .b .20
t 16 468 4.6 stars, 128 reviews .m .13
l 16 498 374 498

t 16 514 Description .b
p 16 540 374 616

t 16 636 Colour .b
chip 16 662 76 690 Oak .f
chip 86 662 166 690 Walnut
chip 176 662 246 690 Black

btn 16 744 270 792 Add to cart
btn 286 744 374 792 Save .s
```

## settings

![settings](../assets/settings.png)

```wf
# Settings: grouped rows of controls, 48 px per row, small muted section titles.
phone
status
nav Settings | Back

av 16 112 64 160 AS
t 80 116 Alex Smith .b
t 80 140 alex@example.com .m .13
btn 270 120 374 152 Edit .s

t 16 188 NOTIFICATIONS .m .12
tog 16 212 374 260 *Push notifications
l 16 260 374 260
tog 16 260 374 308 Email digest
l 16 308 374 308
tog 16 308 374 356 *Sound

t 16 384 APPEARANCE .m .12
seg 16 408 374 444 *Light|Dark|Auto
t 16 468 Text size
slider 16 496 374 516 .60
sel 16 536 374 580 Language: English

t 16 608 PRIVACY .m .12
chk 16 632 374 656 *Share usage data
chk 16 668 374 692 Personalised tips

btn 16 736 374 784 Sign out .s
```

## dashboard

Desktop on a 24 x 15 grid: 1 unit = 60 px. Text sizes stay in pixels.

![dashboard](../assets/dashboard.png)

```wf
# Desktop dashboard on a 24 x 15 grid (1 unit = 60 px). Everything is in grid units except text sizes.
desktop
g 24 15
side 0 0 4 15 *Overview|Reports|Customers|Billing|Settings
h 4.5 0.4 Overview
search 15 0.35 21.4 1.1 Search
av 22.5 0.3 23.4 1.2 AS

# four stat cards: 4.5 wide, 0.3 gap
b 4.5 1.6 9 3.4 .o
t 4.8 1.8 Revenue .m .13
t 4.8 2.2 $48,200 .b .28
t 4.8 2.85 +12% this week .m .12
b 9.3 1.6 13.8 3.4 .o
t 9.6 1.8 Orders .m .13
t 9.6 2.2 1,284 .b .28
t 9.6 2.85 +4% this week .m .12
b 14.1 1.6 18.6 3.4 .o
t 14.4 1.8 Visitors .m .13
t 14.4 2.2 32,910 .b .28
t 14.4 2.85 -2% this week .m .12
b 18.9 1.6 23.4 3.4 .o
t 19.2 1.8 Conversion .m .13
t 19.2 2.2 3.9% .b .28
t 19.2 2.85 +0.3% this week .m .12

t 4.5 3.8 Revenue by month .b
chart 4.5 4.4 16.5 9.4 .12
t 16.9 3.8 Top products .b
list 16.9 4.4 23.4 9.4 Linen armchair|Oak table|Wool rug|Floor lamp|Side table

t 4.5 9.8 Recent orders .b
table 4.5 10.4 23.4 14.6 Order|Customer|Status|Total .5
```

## modal-blur

Paint order matters: screen, `blur`, `dim`, then the modal.

![modal over blur](../assets/modal-blur.png)

```wf
# Confirm dialog over a blurred screen. Paint order: screen, blur, dim, modal.
# blur and dim act on everything above them in the file; the modal comes last so it stays sharp.
phone
status
nav Files | Back | Select

search 16 108 374 148 Search files
av 16 168 60 212 PD
t 76 170 report-final.pdf .b
t 76 192 2.4 MB, edited today .m .13
l 16 232 374 232
av 16 244 60 288 XL
t 76 246 budget-2026.xlsx .b
t 76 268 640 KB, edited yesterday .m .13
l 16 308 374 308
av 16 320 60 364 DOC
t 76 322 meeting-notes.docx .b
t 76 344 88 KB, edited last week .m .13
l 16 384 374 384
av 16 396 60 440 ZIP
t 76 398 assets.zip .b
t 76 420 18 MB, edited last month .m .13

tabs *Files|Recent|Shared|Account

blur 3
dim 40
# explicit box (x1 y1 x2 y2) so the dialog is only as tall as its content
modal 35 340 355 480 Delete file? | report-final.pdf will be removed for good. | Cancel | *Delete
```

## sheet

![bottom sheet](../assets/sheet.png)

```wf
# Bottom sheet over a map. The docked sheet fills the lower 45 percent of the screen.
# Content placed after the sheet in the file paints on top of it.
phone
status
i 0 44 390 844 Map
chip 16 60 96 88 Cafes .f
chip 106 60 196 88 Parks
chip 206 60 306 88 Museums
dim 35
sheet Share this place

# people, y 520 to 600 (sheet starts at y 464)
av 24 516 72 564 AB
av 106 516 154 564 JD
av 188 516 236 564 MK
av 270 516 318 564 +
t 48 574 Anna .c .13
t 130 574 Jesse .c .13
t 212 574 Mila .c .13
t 294 574 More .c .13

l 24 612 366 612
t 24 632 Copy link
t 366 632 Copied .r .m
l 24 668 366 668
t 24 688 Send as message

btn 24 744 366 792 Done
```

## onboarding

![onboarding](../assets/onboarding.png)

```wf
# Onboarding page 1 of 3: one illustration, one message, page dots, one primary action.
phone
status
t 366 60 Skip .r .m

i 40 110 350 430 Illustration

h 195 470 Plan trips together .c
t 195 516 Share a list of places with friends .c .m .14
t 195 538 and vote on where to go next. .c .m .14

# page dots: active one is a wide badge, others are small ellipses
badge 168 600 192 608
o 202 600 210 608 .f
o 220 600 228 608 .f

btn 24 700 366 748 Next
btn 24 760 366 800 Sign in .s
```

## empty-state

![empty state](../assets/empty-state.png)

```wf
# Empty state: icon, headline, one line of help, one clear action. Centred on x = 195.
phone
status
nav Messages | | Edit
search 16 108 374 148 Search messages

ico 145 250 245 350
h 195 386 No messages yet .c
t 195 430 When you get a message it will show up here. .c .m .14
btn 85 480 305 528 Write a message
btn 85 544 305 592 Invite friends .s

tabs *Inbox|Sent|Drafts|More
```

## table

![table](../assets/table.png)

```wf
# Admin table on a laptop screen: sidebar, toolbar (filters left, action right), table, pagination.
laptop
side 0 0 220 800 *Users|Teams|Roles|Audit log|Settings

h 252 28 Users
btn 1072 24 1248 68 Add user
in 252 92 612 136 Search by name or email
sel 628 92 808 136 Role: All
sel 824 92 1004 136 Status: Any
chip 252 156 332 184 Admins .f
chip 342 156 422 184 Staff
chip 432 156 532 184 Guests

table 252 204 1248 660 Name|Email|Role|Status|Last active .8

t 252 690 Showing 1 to 8 of 42 .m
btn 1000 676 1112 720 Previous .s
btn 1136 676 1248 720 Next .s
```

## tablet-split

![tablet split view](../assets/tablet-split.png)

```wf
# Tablet split view: list pane on the left (320 px), detail pane on the right.
tablet
status

# left pane
h 20 64 Mail
search 20 108 300 148 Search
list 0 164 320 524 *Anna Bakker|Jesse de Vries|Mila Kovac|Tom Berg|Sara Lind|Noor Aziz

# divider between panes
l 320 44 320 1180

# right pane
h 352 64 Trip photos
t 352 104 From Anna Bakker, today 09:41 .m .14
btn 696 60 800 100 Reply .s
l 352 136 800 136
p 352 160 800 280
i 352 304 568 464 Photo 1
i 584 304 800 464 Photo 2
p 352 488 800 568
chk 352 600 800 624 *Mark as read
btn 352 1080 800 1132 Send reply
```
