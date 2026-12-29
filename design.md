# Design language

- **Feel** — A compact Windows library that puts local cover art first.
- **Surface** — Solid neutral fills separate navigation, controls and content. Shadows belong to floating menus and dialogs.
- **Shape** — Use 10 px corners, 5 px for small controls, and round switch knobs. Inset controls subtract their parent's padding.
- **Colour** — Near-black canvas, cool grey layers, white labels and a sage default accent. Reserve the accent for selected items, favorites and the primary action.
- **Type** — Bundled DM Sans Variable, 14 px body, 12.5 px metadata, 18 px section headings and 32 px page title. Its open counters keep compact names legible.
- **Motion** — Controls fade over 160 ms, covers zoom slightly on hover and the sidebar slides over 220 ms. Reduced motion uses a short fade.
- **Signature** — The cut-out square and a five-column gallery at the default window size. Each cover has a title and a platform.
- **Never** — No marketing copy, decorative gradients, extra panel outlines or synthetic games.

Tokens live in `src/theme.css` and `src/layout.css`. The dark palette uses #111216, #17181e, #202229, #2c2e36, #f6f7fb, #a3a6b1 and #9bb9a8. The light theme uses the same semantic roles. Use a spacing scale of 4, 8, 12, 16, 24 and 32 px. Page content keeps --pad on both sides, with --gutter reserved for the scrollbar. Cards use 16 px padding and 12 or 16 px gaps. Settings and Essentials share --subnav. Game art keeps its original colors. Use a dark overlay for controls on art. The playing card on Home uses the game's wide art, a scrim behind its title and --live green for the session time. Titles and platform labels are passive. Play, Open and Install are separate controls with keyboard focus.


Use subtle backdrop blur on floating menus, dialogs, toasts and cover controls. Omit count badges. Search uses a fill change on focus. Play actions respond to current hover or visible keyboard focus and reset on launch.
The glass layer in src/glass.css uses translucent panels over a uniform neutral canvas or a user-selected image. Keep contrast with a veil behind the interface. Use the same theme for Square Command and desktop widgets.

