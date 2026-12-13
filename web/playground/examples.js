// Examples for the menu. Taken from examples/*.wf and the recipes in docs/wf-language.md
// (sections 1.1, 6.9, 10.4 to 10.7). Keep them in step when those change.

export const EXAMPLES = [
  {
    id: "quick-start",
    name: "Quick start",
    src: String.raw`phone
status
nav Inbox | Back | Edit
search 16 108 374 144 Find a message
list 16 160 374 340 Ana | *Ben | Cleo
btn 16 360 374 404 Compose
chip 16 420 90 448 Unread .f
tog 16 468 374 498 *Notifications
tabs Mail | *Chat | Me
`,
  },
  {
    id: "login",
    name: "Login",
    src: String.raw`phone
status
nav Welcome back
av 155 120 235 200 IW
h 195 224 Sign in .c
in 24 268 366 312 Email
in 24 328 366 372 Password
chk 24 392 250 422 *Remember me
btn 24 444 366 490 Sign in
btn 24 506 366 552 Continue with Google .s
t 195 584 Forgot your password? .c .m
n 195 700 No account yet? Create one .c
`,
  },
  {
    id: "inbox",
    name: "Inbox",
    src: String.raw`# A phone inbox screen. Docked parts (status, nav, tabs) need no coordinates.
phone
status
nav Inbox | Back | Edit
search 16 108 374 148 Search mail
seg 16 160 374 192 *All|Unread|Flagged
av 16 210 60 254 AB
t 72 212 Anna Bakker .b
p 72 234 330 262
badge 340 214 366 232 3
l 16 270 374 270
av 16 282 60 326 JD
t 72 284 Jesse de Vries .b
p 72 306 330 334
l 16 342 374 342
card 16 358 187 560 Trip photos
card 203 358 374 560 Invoice
tog 16 580 374 612 *Notifications
slider 16 628 374 648 .p65
btn 16 668 374 716 Compose
n 250 728 primary action
tabs *Mail|Calendar|People|Settings
`,
  },
  {
    id: "dialog",
    name: "Dialog over blur",
    src: String.raw`# Layering: later lines paint on top. "blur" and "dim" act on everything drawn before them.
phone
status
nav Photos | Albums | Select
i 16 112 187 283
i 203 112 374 283
i 16 299 187 470
i 203 299 374 470
i 16 486 187 657
i 203 486 374 657
tabs *Library|For You|Search
blur 3
dim
modal Delete 3 photos? | This cannot be undone. | Cancel | *Delete
toast Tip: hold to select more
`,
  },
  {
    id: "sheet",
    name: "Bottom sheet",
    src: String.raw`phone
status
nav Photos | | Select
i 16 112 374 400 Photo
t 16 416 Sunset .b
dim
# the sheet is written after dim, so it is not darkened
sheet Share
# content of the sheet: written after it, same layer
btn 16 560 374 604 Copy link
btn 16 620 374 664 Send to a contact .s
btn 16 680 374 724 Cancel .s
`,
  },
  {
    id: "dashboard",
    name: "Dashboard on a grid",
    src: String.raw`# Desktop dashboard on a 24 x 15 grid instead of pixels.
desktop
g 24 15
side 0 0 4 15 *Overview|Orders|Customers|Reports|Settings
h 4.6 0.5 Overview
search 16 0.4 21 1.1 Search
av 22.6 0.35 23.4 1.15 IW
b 4.6 1.8 10.6 4.3 Revenue .o
b 11 1.8 17 4.3 Orders .o
b 17.4 1.8 23.4 4.3 Visitors .o
chart 4.6 5 17 10 .n12
list 17.4 5 23.4 10 Top product|Second|Third|Fourth
table 4.6 10.6 23.4 14.5 Order|Customer|Status|Total .n5
`,
  },
  {
    id: "colours",
    name: "Colour flags",
    src: String.raw`phone
t 20 20 Error in red .red
t 20 50 Saved in green .green .b
btn 20 90 200 134 Delete .red
btn 20 150 200 194 Retry .s .orange
badge 20 210 50 232 3 .blue
chk 20 250 200 280 Gray label .gray .on
b 20 300 200 360 Orange outline .orange .d
`,
  },
  {
    id: "annotations",
    name: "Error state and notes",
    src: String.raw`s 640 420
# the screen sits in x 20..340; markers and notes live in the right gutter x 350..620
b 20 20 340 400 .r0
nav 20 20 340 72 Sign up | Back
in 36 96 324 140 Email
# error state: red dashed outline around the field, red note below, red badge at the right
b 32 92 328 144 .d .red
badge 296 108 316 128 ! .red
n 36 148 Enter a valid email address .12 .red
in 36 180 324 224 Password
btn 36 252 324 296 Create account
# markers: numbered discs in the gutter, an arrow from each to the element edge
av 356 107 380 131 1
a 356 119 328 119 .n
av 356 253 380 277 2
a 356 265 324 265 .n
n 392 113 1. Error state: field and message .12
n 392 259 2. Disabled until the form is valid .12
`,
  },
  {
    id: "flow",
    name: "Three-screen flow",
    src: String.raw`s 1020 640
# three screens, each 300 x 580, at x0 = 20, 360, 700; top y = 40; gutter x0+300 .. x0+340
n 20 14 1. Inbox
n 360 14 2. Message
n 700 14 3. Reply
# screen 1 (x0 = 20): status 40-84, nav 84-136, tabs 548-620
b 20 40 320 620 .r0 .o
status 20 40 320 84
nav 20 84 320 136 Inbox | | Edit
list 20 136 320 436 Ana | Ben | Cleo | Dan | Eva
tabs 20 548 320 620 Mail | *Chat | Me
# screen 2 (x0 = 360)
b 360 40 660 620 .r0 .o
status 360 40 660 84
nav 360 84 660 136 Ana | Back
p 376 156 644 256
btn 376 276 644 320 Reply
tabs 360 548 660 620 Mail | *Chat | Me
# screen 3 (x0 = 700)
b 700 40 1000 620 .r0 .o
status 700 40 1000 84
nav 700 84 1000 136 Reply | Cancel | Send
in 716 156 984 200 Write a message
kbd 700 360 1000 620
# arrows in the gutters, at the height of the tapped element
a 324 240 356 240 .n
a 664 298 696 298 .n
`,
  },
  {
    id: "calendar",
    name: "Calendar grid",
    src: String.raw`s 420 360
# 420 / 7 = 60 px columns, 360 / 6 = 60 px rows: one grid unit = one cell
g 7 6
table 0 0 7 6 Mon | Tue | Wed | Thu | Fri | Sat | Sun .n5
t 0.15 1.1 1 .12
t 1.15 1.1 2 .12
t 2.15 1.1 3 .12
t 3.15 1.1 4 .12
t 4.15 1.1 5 .12
t 5.15 1.1 6 .12
t 6.15 1.1 7 .12
t 0.15 2.1 8 .12
t 1.15 2.1 9 .12
# one highlighted cell: a rectangle exactly one cell large
b 3 2 4 3 .d
`,
  },
];
