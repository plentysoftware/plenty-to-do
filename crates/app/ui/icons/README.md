# Plenty To Do's own icons

`archive`, `cart`, `done`, `grid`, `lists`, `palette`, `pin`, `pin_outline`, `rows` and `today` are made from 0.20.4's
`app/src/main/res/drawable/td_ic_*.xml` by Plenty Core's converter, never edited by hand:

```
python3 -I plenty-core/tools/icons/convert.py --from app/src/main/res/drawable td_ic_ crates/app/ui/icons
```

`pencil`, `repeat`, `list`, `calendar` and `fold` are drawn here in the family's line style (white, 2px strokes;
plenty-ui colours them in) until a design chat draws Plenty Core's set (handover §15). `add` and `close` are Plenty
Clock's.
