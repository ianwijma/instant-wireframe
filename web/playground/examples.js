// Examples for the strip and the gallery. Written in the language of docs/wf-language.md
// (recipes 10.1 to 10.7). Each one starts with a comment line that says what it shows and must
// render with no warning in all 11 styles and pass `wf validate --no-config`
// (scripts/check-playground-examples.mjs runs both).

export const EXAMPLES = [
  {
    id: "quick-start",
    name: "Quick start",
    src: String.raw`# The smallest useful screen: docked bars need no coordinates.
phone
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
    src: String.raw`# Login: avatar, two fields, a checkbox and a primary and a secondary button.
phone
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
    id: "signup",
    name: "Sign up",
    src: String.raw`# Sign-up form: three fields, a hint, terms and one action.
phone
status
nav Create account | Back
h 24 116 Join today
in 24 164 366 208 Full name
in 24 220 366 264 Email
in 24 276 366 320 Password
t 24 328 At least 8 characters .12 .m
chk 24 368 366 398 I accept the terms
btn 24 420 366 466 Create account
t 195 496 Already a member? Sign in .c .m
`,
  },
  {
    id: "inbox",
    name: "Inbox",
    src: String.raw`# A mail inbox: filter control, rows with avatar, name and preview lines.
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
av 16 354 60 398 MK
t 72 356 Mina Kato .b
p 72 378 330 406
l 16 414 374 414
card 16 430 187 600 Trip photos
card 203 430 374 600 Invoice
btn 16 628 374 676 Compose
tabs *Mail|Calendar|People|Settings
`,
  },
  {
    id: "chat",
    name: "Chat",
    src: String.raw`# A chat thread: bubbles are b plus t, sized by character count.
phone
status
nav Ana Bakker | Back | Info
t 195 112 Today 9:41 .c .m .12
b 16 136 262 176 .r16
t 28 149 Are we still on for lunch? .14
b 102 188 374 228 .r16 .o
t 116 201 Yes! 12:30 at the usual place .14
b 16 240 220 320 .r16
t 28 250 Your parcel has shipped. .14
t 28 270 It should arrive on .14
t 28 290 Thursday before noon. .14
in 16 770 296 814 Message
btn 306 770 374 814 Send
`,
  },
  {
    id: "settings",
    name: "Settings",
    src: String.raw`# Settings: toggles, a segmented control, a selector, a slider and a list.
phone
status
nav Settings | Back
t 16 112 NOTIFICATIONS .12 .m
tog 16 136 374 170 *Push notifications
tog 16 178 374 212 Email digest
tog 16 220 374 254 *Sound
t 16 276 APPEARANCE .12 .m
seg 16 300 374 340 *Light|Dark|Auto
sel 16 352 374 396 Language
t 16 416 Text size
slider 16 444 374 468 .p40
t 16 496 PRIVACY .12 .m
list 16 520 374 688 Blocked users|Data and storage|About
btn 16 708 374 752 Sign out .s .red
tabs Home|Search|*Settings
`,
  },
  {
    id: "profile",
    name: "Profile",
    src: String.raw`# Profile: big avatar, stats, interest chips and a list of destinations.
phone
status
nav Profile | | Edit
av 145 112 245 212 MC
h 195 228 Maya Chen .c
t 195 268 Product designer, Amsterdam .c .m .13
t 65 312 128 .b .c .18
t 65 340 Posts .c .m .12
t 195 312 4.2k .b .c .18
t 195 340 Followers .c .m .12
t 325 312 310 .b .c .18
t 325 340 Following .c .m .12
chip 16 384 90 412 Design .f
chip 100 384 166 412 Travel
chip 176 384 250 412 Coffee
btn 16 436 374 480 Follow
list 16 504 374 756 Saved|Activity|Settings|Help
tabs Home|Search|*Me
`,
  },
  {
    id: "dashboard",
    name: "Dashboard",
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
    id: "table",
    name: "Data table",
    src: String.raw`# A customer table with filters and paging, on a laptop canvas (1 unit = 10 px).
laptop
g 128 80
side 0 0 20 80 Orders|*Customers|Products|Reports|Settings
h 24 3 Customers
btn 108 3 124 7 Add customer
search 24 9 80 13 Search customers
chip 84 9.4 92 12.2 All .f
chip 93 9.4 103 12.2 Active
chip 104 9.4 116 12.2 Archived
table 24 15 124 68 Name|Email|Plan|Status|Last seen .n8
seg 24 71 60 75 Prev|*1|2|3|Next
`,
  },
  {
    id: "calendar",
    name: "Calendar",
    src: String.raw`# A month grid: one grid unit is one 60 px cell, days are small t labels.
s 420 360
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
  {
    id: "checkout",
    name: "Checkout",
    src: String.raw`# Checkout: order summary, payment choice, card fields and a pay button.
phone
status
nav Checkout | Back
t 16 112 Order summary .b
list 16 136 374 280 Linen shirt  $59|Canvas tote  $24|Shipping  $5
t 16 300 Payment .b
radio 16 324 374 356 *Card ending 4242
radio 16 360 374 392 PayPal
radio 16 396 374 428 Bank transfer
in 16 448 374 492 Card number
in 16 504 190 548 MM / YY
in 200 504 374 548 CVC
t 16 576 Total .b
t 374 576 $88.00 .b .r
btn 16 700 374 748 Pay $88.00
t 195 764 Secure payment .c .m .12
`,
  },
  {
    id: "product",
    name: "Product page",
    src: String.raw`# Product page: photo, title and price, size picker, add to cart.
phone
status
nav Shop | Back | Cart
i 0 96 390 440 Product photo
h 16 456 Linen shirt
t 16 492 Relaxed fit, washed linen .m
t 16 520 $59.00 .b .20
seg 16 560 374 600 S|*M|L|XL
btn 16 620 374 664 Add to cart
btn 16 676 374 720 Save for later .s
t 16 740 Free returns within 30 days .12 .m
`,
  },
  {
    id: "search",
    name: "Search results",
    src: String.raw`# Search results on a tablet: filter chips and a two-column card grid.
tablet
status
nav Results: lamp | Back | Filter
search 24 112 796 156 lamp
chip 24 172 90 200 All .f
chip 100 172 186 200 Under $50
chip 196 172 262 200 In stock
card 24 224 404 474 Oak desk lamp
card 416 224 796 474 Brass floor lamp
card 24 490 404 740 Paper lantern
card 416 490 796 740 Clamp lamp
card 24 756 404 1006 Glass pendant
card 416 756 796 1006 Reading light
t 24 1030 Showing 6 of 128 .m
tabs Home|*Search|Saved|Me
`,
  },
  {
    id: "onboarding",
    name: "Onboarding",
    src: String.raw`# Onboarding: one idea per screen, three dots show progress.
phone
status
i 40 120 350 480 Illustration
h 195 520 Plan together .c
t 195 568 Share lists and tick things off .c .m
t 195 592 as you go. .c .m
o 171 650 179 658 .f
o 191 650 199 658
o 211 650 219 658
btn 24 700 366 746 Next
btn 24 758 366 804 Skip .s
`,
  },
  {
    id: "empty",
    name: "Empty state",
    src: String.raw`# Empty state: an icon, one sentence and one action.
phone
status
nav Messages
ico 155 280 235 360
h 195 396 No messages yet .c
t 195 440 When someone writes to you, .c .m
t 195 462 it will show up here. .c .m
btn 75 504 315 548 Start a conversation
tabs *Mail|Calendar|People
`,
  },
  {
    id: "annotations",
    name: "Error state",
    src: String.raw`# An error state with numbered notes in the right gutter.
s 640 420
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
    id: "dialog",
    name: "Modal + blur",
    src: String.raw`# A modal over a blurred, dimmed page: later lines paint on top.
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
`,
  },
  {
    id: "sheet",
    name: "Bottom sheet",
    src: String.raw`# A share sheet drawn after dim, so only the page behind it is darkened.
phone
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
    id: "toast",
    name: "Toast",
    src: String.raw`# A toast written last docks above the tab bar.
phone
status
nav Profile | Back | Save
in 16 112 374 156 Display name
in 16 168 374 212 Email
sel 16 224 374 268 Time zone
tog 16 284 374 318 *Public profile
btn 16 340 374 384 Save changes
tabs Home|Search|*Me
toast Changes saved
`,
  },
  {
    id: "flow",
    name: "Three screens",
    src: String.raw`# Three screens side by side with arrows between them: a small user flow.
s 1020 640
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
    id: "colours",
    name: "Colour flags",
    src: String.raw`# The five colour flags on text, buttons, badges, checkboxes and outlines.
phone
t 20 20 Error in red .red
t 20 50 Saved in green .green .b
btn 20 90 200 134 Delete .red
btn 20 150 200 194 Retry .s .orange
badge 20 210 50 232 3 .blue
chk 20 250 200 280 Gray label .gray .on
b 20 300 200 360 Orange outline .orange .d
`,
  },
];
