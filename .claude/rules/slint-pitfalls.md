---
paths:
  - crates/tunebirch-ui/ui/**/*.slint
  - crates/tunebirch-views/src/ui/**/*.rs
  - crates/tunebirch/src/boot/**/*.rs
  - crates/tunebirch-core/src/themes/**/*.rs
  - crates/tunebirch-ui/build.rs
---

# Slint Pitfalls (battle-tested)

Tunebirch-specific, each paid for once already. General Slint patterns are in `slint.md`;
this file is what builds, looks right, and is wrong. Source paths are Slint 1.19's. The generated
`app-window.rs` (`target/*/build/tunebirch-ui/*/out/`) is what a construct compiled to: verify
there, never in the `.slint`.

## Layout

- **`visible: false` doesn't remove from layout**: the hidden child still claims stretch
  (slint#7377). Use `if !collapsed: …`.

- **A box collapsed with `clip: true` also cuts what its contents paint past it while open**: a
  focus swell, a shadow, a tooltip. Collapse through `visible`, which `passes/visible.rs` lowers to
  a `Clip` of `!visible` after layout lowering, so the element's own width still collapses it.

- **`parent` isn't reachable from a component's root binding.** Take the host metric as an
  `in property`.

- **An element passed into `@children` is drawn in the slot but resolves names where it was
  written**, so `parent` there is the mount, not the slot's container, and nothing warns. The
  container publishes its own metric (`EntityCard.tile-size`) and the host frames against that
  (`entity_card_overlay.rs`, which reads the mount's braces only).

- **`height: 100%` on a layout child under a fixed-height parent is unbounded**: the row swallows
  the body and a sibling `ListView` renders nothing. Pin fixed rows with `min-height` +
  `max-height` + `vertical-stretch: 0`; never `width`/`height: 100%` on a layout child.

- **A bound `width` on a component root is reported as both its `min` and its `max`**, and a
  `min-width` beside it is rejected. Animated, the window's floor rides it: an inward drag stutters
  and a breakpoint fires late or never. Spell `min-width` (constant) / `preferred-width` (animated)
  / `max-width`. Tell: `layout_info`'s `min` reading the root's own `width`. **An animated
  `height` takes the same split and owes a `clip`**, the element drawing shorter than its contents.

- **A `Rectangle`-rooted component folds every unpositioned child into its layout info, an `if` or
  `for` included** (`default_geometry::gen_layout_info_prop`, edition 1.19), a repeated one through
  `box_layout_info_ortho` over its instances. A child binding `x` or `y` is skipped, which is how
  one stays out of its host's size, where the same content in a centring layout folds its whole
  constraint set, animations included, into every host's layout. The fold runs on both axes and
  `layout_items` never shrinks a cell past its `min`, so a wrapper's `min-width` floors its host; an
  explicit `min-width` **replaces** the merged one. Tell: a missing `+ …layoutinfo_v` term, or a
  `+ …layoutinfo_h` term reaching an animated property.

- **A box layout clamps a stretched child to that child's own cross-axis `min`/`max`, and the std
  `ScrollView` (so `ListView`) floors itself at 50 px.** `clamp_cross_stretch_size`
  (`passes/lower_layout.rs`), so a std scroller overflows a narrower column, along with everything
  sized off its `content-width`. Set `min-width: 0px` at the mount. Tell: `. max (50f64`.

- **Centring one cell of a box layout moves the whole layout onto another solve.**
  `cross-axis-alignment: center`, or `cross-axis-self-alignment: center` on a cell, goes through
  `solve_box_layout_ortho` (`i-slint-core/layout.rs`): a stretched sibling is clamped to its
  implicit max (self-align only where every one is unbounded: a `Text`, a `Rectangle` of positioned
  children), an
  explicit `x`/`y` on a cell is a build error, and dropping an `alignment: start` wrapper can cap
  the row, whose cross max is its cells' least. A lone `Text` centres with `vertical-alignment` and
  a sized child of a plain `Rectangle` is already centred. Tell: `solve_box_layout_ortho`.

- **`VerticalLayout` divides surplus equally when every child has `vertical-stretch: 0`.** Append a
  `Rectangle { vertical-stretch: 1; }`, or `alignment: start`, which hands out none, a stretching
  child included. In a `GridLayout` one is mandatory, a row's shorter cell stretching to the taller.

- **A `GridLayout` can't do masonry**, cells top-aligning to the row's tallest. Make each cell a
  `VerticalLayout` column of contiguous halves, and give an item that must not fill an empty
  column a `max-width`. A flex can't stand in (Flexbox).

- **`GridLayout` reads a runtime `row`/`col` every layout pass**, so a grid can re-flow between
  side-by-side and stacked with every item mounted once. **Auto-numbering and a runtime expression
  may not mix for one property** (`Cannot mix auto-numbering and runtime expressions`,
  `passes/lower_layout.rs`): once one child spells `row`, every child does, a literal counting. A
  `for`'s items can place themselves, `add_element` following a repeated child's binding into its
  sub-component, where a mix is only a warning.

- **A binding loop through a `GridLayout`'s runtime `row` or `col` panics the compiler rather than
  being reported**: `RefCell already borrowed` in `GridLayout::visit_rowcol_named_references`
  (`layout.rs`), `OrganizeGridLayout`'s analysis re-entering a cell it holds
  (`passes/binding_analysis.rs`). A grid placing its cells off its own height is the shape; keep it
  out of its host's size, as `NpEmptyState` does by pinning `x`/`y`.

- **A `GridLayout` column starts at its cells' `preferred` width** (`layout_items` sizes to `pref`,
  then shares surplus by stretch), so equal stretch on unequal cards gives unequal columns. Pin
  every cell's `preferred-width` to one number, leaving `min-width` alone; never `width`.

- **A view root's bottom padding sits outside its scroller's viewport: a dead strip**, clipping the
  last row mid-glyph. Inset left, right and top only, with end clearance inside the viewport
  (`ui-patterns.md`'s track-list insets).

## Flexbox

- **A `FlexboxLayout` measures its items at a width it hasn't committed to, and only a layout- or
  `Text`-rooted item can answer.** taffy asks a height at a trial width through
  `layoutinfo-v-with-constraint`, synthesized on layout elements only (`passes/lower_layout.rs`;
  `is_height_for_width_cell`, `layout.rs`). A `Rectangle`-rooted item whose
  height follows its width is read at its drawn height, which waits on the solve: `Recursion
  detected` (`i-slint-core/properties.rs`) at run time on the first layout, the build and tests
  green. A `Text` reads the trial width as its `cross_axis_constraint` (`items/text.rs`). So a flex
  holds fixed-height, layout- or `Text`-rooted items, a body of cards stays box layouts, and a root
  whose `height` is its own flex's `preferred-height` can't sit in a flex either.

- **A flex reports no maximum height and stretches its lines into what it is given**
  (`cross-axis-line-alignment: stretch`). Bind the root's `height` to its `preferred-height`, set
  `cross-axis-line-alignment: start`, or hand it no surplus. **Its `preferred-width` is a
  near-square block** (`flexbox_layout_info_main_axis`), so a strip given only that wraps early.

- **A flex inside an `if` outside any layout reports its height at that near-square width, not the
  drawn one.** A box solve still places it (`layout_item_info_at_cross_width`); what breaks is
  anything reading the reported height. Make the flex a direct child, hidden through `visible`
  (`hero_chips_tests.rs`).

- **Behind an `if` or `for`, a root outside any layout measures its height at its own preferred
  width.** `get_root_layout_info_v` (`llr/lower_layout_expression.rs`) reads `min` and `max` at the
  root's `width` but `preferred` at its preferred width bounded by its own `preferred-`, `min-` and
  `max-width`, so wrapped text reports fewer lines than it draws until the root pins one. A layout
  cell measures at the width it's given, a flex item at its preferred width
  (`get_layout_info_v_constrained_for_repeated`). A `preferred-width` on a layout under a
  `Rectangle` root is never read, so it pins nothing.

## Bindings and animation

- **A component writing its own `in-out property` detaches a one-way `name: source` binding.** Use
  `<=>`, or a `manual: true` that only fires the callback (`ToggleSwitch`, `Dropdown`).

- **A component passes a child's writable property on as `x <=> child.y` on its root, never as
  `y <=> root.x` at the child.** The compiler learns that a property is written from the left side of
  a `<=>` alone (`propagate_is_set_on_aliases`, `passes/binding_analysis.rs`), so the second leaves
  the host property bound to `x` a constant, and the child's first write panics: "Const property
  marked as dirty". It builds and draws. Tell: the host's property in `CONSTANT_PROPERTIES`
  (`GroupFocus.last`).

- **`changed` takes no path on a global**: mirror it,
  `property <int> watched-nav-idx: Nav.selected-index; changed watched-nav-idx => {}`.

- **`TextInputInterface.text-input-focused` read in a global is a constant `false`**, and nothing
  warns: `lower_text_input_interface` runs before `collect_globals` lists the globals it would walk
  (`passes.rs`), so the read stays an unset property. Read it in a component and hand it on
  (`ShortcutScope`). Tell: no `text_input_focused ()` in the generated file.

- **A property both toggled and dragged may not ease the drag**, every micro-update taking the full
  curve. Gate it (`enabled: !Nav.sidebar-dragging`); a disabled animation lands at once.

- **An animated property with a binding restarts whenever a dependency is marked dirty, not when
  its value changes.** `AnimatedBindingCallable::mark_dirty`
  (`i-slint-core/properties/properties_animations.rs`) checks only `original_binding.dirty` and
  re-bases on the current frame, and dirt is structural, so a bool held `true` through a resize drag
  restarts on every width it reads and converges at the input rate. Cure: write the property
  (`Property::set_animated_value` replaces the binding), keeping the expression as the seed so
  mount lands in `NotAnimating`. **`states`/`transitions` half-fix it**:
  `StateInfoBinding::evaluate` compares values, so `change_time` survives while `from_value` is
  still re-based. That half cures a discrete late target, a transition ending at
  `change_time + duration` where `animate` restarts.

- **An animated property can't land on the frame that dirtied it, so it may not pair with a snapped
  sibling off the same flag.** `mark_dirty` only sets `ShouldStart` and the first `evaluate` runs on
  the next render, so the curve opens on the frame its partner finished. Snap both
  (`card_selection.rs`).

- **A shared component may not `animate` a brush its host hands it**: a host easing that brush
  re-dirties the leaf every frame, which then lands in one late rush, both ways. A
  `touch.has-hover ? fill : transparent` is no escape, the clicked tab being the hovered one. Ease a
  float and paint `fill.transparentize(1.0 - t)`, which multiplies alpha where `with-alpha` sets
  it. `mix()` has no brush overload (`color_mix(color: Color, other: Color, …)`), so crossing two
  host brushes is two identical layers with the bottom at full alpha, `t` over `1 - t` thinning to
  three-quarter coverage (`tab_bar_tests.rs`). **The mirror image bites the host**: a layer may not
  ease out of a value nothing was painting, so a held tier's idle value has to be honest
  (`detail-open ? <tier> : <idle token>`).

- **`Theme`'s palette brushes are written every frame of a Material You fade, so an `animate` that
  can read one carries `enabled: !Theme.recoloring`.** Slint can't animate a global, so
  `ui::appearance::theme_paint` writes a blend per frame: the entry above, window-wide. "Can read"
  includes a defaulted input, a brush a leaf eases defaulting to a `Theme` token. **No gate**: a
  float, a tier Rust writes once a solve (`np-*`, `HeroBackdrop`), a `states` transition. **One
  binding switching kinds gates on the switch** (`root.on-backdrop || !Theme.recoloring`), a host
  handing a leaf a tier setting its `on-backdrop`. A miss shows only mid-fade (`palette_fade.rs`).

- **Animating a binding derived from another animating property phase-lags.** Animate the source.

- **Concurrent `animate` blocks are each re-evaluated every frame.** A periodic visual takes one
  shared `Timer` and counter with derived bindings.

- **A `for` over a `pure callback`'s model rebuilds every instance whenever an input is dirtied**:
  `Repeater::model` (`i-slint-core/model/repeater.rs`) compares `ModelRc`s by pointer. Return the
  same `ModelRc` for the same answer, or keep the model flat and let a layout do the arithmetic.

## Scrolling

- **Nested `ScrollView` + `ListView` need `content-height: self.height` on the outer**
  (`content-width: self.width` the other way round).

- **A nested `ListView` swallows the wheel at its scroll edge** (`flickable.rs::process_wheel_event`
  returns `EventAccepted` in the capture window), and no pure-Slint interceptor works. Reach for
  tabs first. The composite views route the wheel through winit (`CompositeScroll`), and **every
  content-view switch owes `CompositeScroll.reset()`**, Slint giving no unmount hook. **A winit
  filter's write watched only by a `changed` handler owes `request_redraw()`**: handlers run from
  `new_events`, which `WindowRedrawTracker` schedules off what the render read, and after a posted
  closure, which a filter write is not (`winit_filter_tests.rs`).

- **A `Flickable`'s drag-pan steals a mouse drag, and the default is the style's.** A bare
  `Flickable` defaults `mouse-drag-pan-enabled` to `true`; every style's `ScrollView` (so
  `ListView`) pins it `false`, and with no style set `typeloader.rs` picks fluent. `interactive`
  alone decides a touch. Where the pan is on, `handle_mouse_grab` (`input.rs`) intercepts a press
  that moves `DISTANCE_THRESHOLD` (8 px) within `DURATION_THRESHOLD` (500 ms), sending what is
  below a `Cancel`: a `DragSource`'s 8 px, so the two compete intermittently. `list-view.slint` pins
  `false` for every list, and no mount binds it back (`playlists_tests.rs`, `scrollbars.rs`).
  **`!reorder-enabled` is the trap**, enabling the pan on every sort that retires the drag. Verify in
  the generated file.

- **A `<=>` on a `Flickable`'s `content-y` disables Slint's out-of-bounds correction**, which runs
  only when `!y.has_binding()` (`items/flickable.rs`). An imperative write leaves no binding, but
  `Property::link_two_way` survives one, so content shrinking under the offset paints blank. A
  two-way scroller re-clamps itself (`CompositeScrollbars`). Audit:
  `r#Flickable :: FIELD_OFFSETS . content_y ())`, every `link_two_way` hit unguarded.

## Pointer and hover

- **A grabbing item that unmounts mid-gesture hands its release to whatever is under the pointer as
  a fresh event**: `handle_mouse_grab` finds the grabber gone and `process_mouse_input` hit-tests
  the event again from the root, so any `TouchArea` there reading `PointerEventKind.up` sees a
  release for a press it never had. Hover-mounted controls that rewrite their host are the shape,
  and so is a notification card dropped mid-drag. Act on `clicked`, gated on the item's own
  `pressed` (`items/input_items.rs`); it carries no modifiers, so snapshot them on `Down`, and runs
  before `pointer-event(Up)` (`stray_release.rs`). A drag that commits on release wherever it ends
  clears its own flag there (`SliderPointer`).

- **`has-hover` isn't continuous, so a translucent fill may not read it raw.** `input_items.rs`
  drops it on a wheel event the `TouchArea` doesn't take, and `send_exit_events` compares stack
  index rather than membership. Each lasts a frame, hidden by an opaque fill. Arm on the raw flag,
  release on a latch (`pointer-inside || hover-held || has-focus`, a short `Timer` lowering
  `hover-held`), the raw flag kept since `changed` skips a first evaluation. **Where nothing takes
  the wheel, the flag stays down until the pointer moves**, so a control or sentinel that must keep
  its hover answers `accept` to every wheel event, an empty one included.

- **A row rebuilt under a still pointer stays unhovered until the pointer moves**: Slint hit-tests
  only on input, so a hover-mounted control takes a click to appear. Re-hover through
  `window_chrome::pointer::rehover`, whose doc says where it may run (`queue_panel/rows.rs`).

- **A `TouchArea` grabs on a press of any button; only `pressed` is left-only.** `mouse-x`/`y`
  follow a held right button, so a menu takes its anchor once (`show-at`), and a slider filters
  the button itself (`SliderPointer`).

- **A child with no `x`/`y` in a non-layout parent is centred**, Slint generating
  `(parent.width - self.width) / 2`. A zero-size wrapper meant as a coordinate frame pins
  `x: 0px; y: 0px` inside the component.

- **Drag handles inside a resized element need window-absolute coordinates**, the handle's frame
  moving with the panel (`EdgeResizeHandle`).

## Popups

- **`PopupWindow.y: -self.height - …` needs an explicit `width`/`height`**, `self.height` being 0
  before the first layout.

- **An open `PopupWindow` re-lays its content at once and moves a loop pass later**:
  `WindowInner::update_popup_properties` re-reads origin and box on the zero-delay timer its
  `PropertyTracker` schedules, after the frame is drawn. Keep the origin fixed (reserve the widest
  flyout, `ContextMenuMetrics`) or hold the content still while open (`Dropdown`'s `about-to-open`).
  **So a flyout lives inside its menu's one `PopupWindow`**, never a nested one (`OverflowMenu`).

- **A `PopupWindow` taller than the window is drawn past its edge**: `place_popup` shrinks it, but
  both callers in `i-slint-core/window.rs` keep only the origin. Use `PopupFit` and `PopupColumn`.

- **A press outside an open `PopupWindow` closes it and reaches nothing else**
  (`WindowInner::process_mouse_input`, for a non-`Menu` popup); the release does arrive. So a menu
  opens on the release (`ContextClick`), and a popup closed on a press hands its release onward
  (`PopupDismissCatcher`).

- **An open `PopupWindow` takes the hover and the keyboard from everything outside it.** Read its
  `is-open` beside the flag (`IconButton.force-bg`, `SingleLineInput.has-focus`).

- **`absolute-position` inside a `PopupWindow` is measured from the popup's corner**:
  `map_to_window` stops at popups (`StopAtPopups`) and no binding reaches `map_to_native_window`.
  Hence `Tooltip.in-popup`.

- **An entry that closes its popup before it acts reads its host as defaults.** An entry inside an
  `if` or `for` reaches the host's properties through the popup, `parent.upgrade()` per level
  falling back to `Default::default()`, and `close()` drops the popup, so the read answers `0` or
  `""` and nothing warns. Act, then close (`TrackContextMenu`'s `dismiss()`). Tell: `fn_dismiss ()`
  ahead of a `parent . upgrade ()` read in the entry's `clicked` handler.

- **A bare `@children` passed on to a component whose own `@children` sits in a `PopupWindow` never
  lands in it.** `inline_element` (`passes/inlining.rs`) follows the slot into the popup only for a
  mount with a child of its own, so the entries stack outside the layout and nothing warns. A
  component that takes entries spells its own popup (`PillOverflowMenu`).

## Keyboard

- **A flag a `focus-lost` clears outlives its item**: a destroyed one reports no loss, so the flag can
  stay stale until the next key puts the keyboard back (`keyboard_focus.rs`).

- **`focus()` on a disabled `FocusScope` is no no-op**: `move_focus` (`i-slint-core/window.rs`) walks
  on to the next item that takes a Tab, and leaves the keyboard nowhere if none does
  (`KeyboardAim`).

- **A `TextInput` takes every Tab while it is `enabled`**, having no `focus-on-tab-navigation`, and
  has no focus callback (`items/text.rs`), only `changed has-focus`, which runs later.

- **A `ListView` builds no row past its bottom edge** (`update_visible_instances`,
  `model/repeater.rs`), and Slint eases its scroll to what gains the focus, so a held arrow stepping
  by Tab outruns the rows and leaves the list. Scroll it from the row's `focus-gained`, at once and
  with a row to spare (`facet-chip.slint`).

- **What a `ListView` of our own holds beside its `for` takes its `y` against the viewport**, not the
  content (`create_content_element`, `passes/flickable.rs`). `list-view.slint` argues the name, which
  is what virtualizes it (`check_list_view_children`, `object_tree.rs`). Tell:
  `ensure_updated_listview`.

- **Writing `content-y` leaves a scroll Slint is easing running**, which then adds what it had left
  (`intercept_set`, `properties/properties_animations.rs`). `ensure-row-visible` and `ensure-visible`
  with `ScrollBehavior.instant` end it. The first moves its own list alone, by a row that needn't be
  built, the second every scroller round an element.

- **A `changed` handler can run before the `if` its own change mounts is built**: the event loop
  runs handlers ahead of the frame, where a key or a click builds first. Focusing into a branch from
  one lands in the old content or nowhere. Go through a `Timer` and `KeyboardFocus.build-due()`
  (`ModalCard`).

- **A constant `z` moves its element past its siblings in the tree, and Tab with it**
  (`reorder_static_z`, `passes/z_order.rs`), where one read from a property only repaints in that
  order. So an element declared first and drawn last takes its `z` from a property.

- **A handler written at a mount replaces the one its component gave the same callback**, so a
  component that answers a focus change takes `focus-changed-event` and leaves `focus-gained` and
  `focus-lost` to its hosts (`FocusStop`).

## Lifecycle: `changed`, `init`, `Timer`

- **`changed` doesn't fire when the first layout settles straight on the final value.** Pair the
  handler with a one-shot 1 ms `Timer` at mount; a `changed width => { self.w = self.width; }`
  mirror always owes it.

- **A `changed` handler inside an `if` outlives its branch, and whether that panics depends on what
  it watches.** The generated tracker holds a weak handle to its repeated component, which its
  evaluation expects alive (`properties/erased_bindings.rs`); `VRc` keeps the allocation for the
  weaks, so the tracker stays in `CHANGED_NODES`. One on a property driven inside the branch
  dies quietly; one on a layout property is re-dirtied by the parent re-flowing without it. So a
  branch with a layout-watching tracker drops only on a frame nothing re-dirtied that property:
  never on an animated predicate, nor on anything a `changed` handler writes, nor safely from a
  `Timer` or Rust callback. Symptom: a `change tracker on dropped component` panic, naming a
  component far from the edit. Tell: a `change_tracker_init_erased` whose eval reads a `_width`,
  `_height` or `_watched_cols`. Keep the
  tracker mounted and fade by brush alpha (`library_tab_band_tests.rs`).

- **A `Timer`'s `interval` may not reach a layout property, even transitively.** It is a
  `ChangeTracker` that for an `if` initializes in `Conditional::ensure_updated`, inside the parent's
  layout pass: `Recursion detected` (`properties.rs::access`) on the mounting frame. Keep its inputs
  plain and let the handler compute the layout-dependent half.

- **`init` runs after bindings resolve, so `shown: true` set there is the initial value and nothing
  eases.** Flip it from a one-shot 1 ms `Timer`, and read each animated property once in `init`: a
  branch is built eagerly, so the Timer can fire before an animated binding is first evaluated, and
  one evaluated after the flip has nothing to ease from. `Conditional::ensure_updated` runs `init`
  and builds nested `if`s in one call, so this covers layers below the Timer
  (`mount_fade_tests.rs`).

## Rendering cost

- **A rounded `clip: true` renders everything under it into a texture, and a clip on a rounded
  element is always rounded.** `passes/clip.rs` copies the radius, and `visit_clip` sends any
  non-zero one through `render_layer`: a texture at physical size, redrawn when anything inside
  changes and filled back through an antialiased path. A radius-less clip is a scissor, and a
  `border` never makes a layer (`draw_border_rectangle`). The texture softens text under a scale or
  rotation and re-renders a view on every scroll frame. Clip a radius-less element with the rounded
  fill a child at `x: 0; y: 0`, or mask corners with `RoundedFrame` over an opaque ground.

- **A rounded clip's layer sits at its children's bounds, rounded to whole device pixels, so a
  child animating past the clip hops the whole element.** `render_layer`
  (`i-slint-core/item_rendering.rs`) places the texture at `item_children_bounding_rect`, and
  `visit_clip` (`i-slint-renderer-femtovg/itemrenderer.rs`) draws it and the outline under
  `pixel_align_origin`: each frame moves the bounds a fraction of a pixel, and each flip of the
  rounding moves the outline a whole one. Cap the bounds with a radius-less `clip: true` child,
  which reports only its own geometry (`clips_children`), and zoom inside it through
  `transform-scale`: `pixel_align_origin` acts only on a translate-only canvas, so a resized image
  would step in its own snap (`ArtworkImage`).

- **`cache-rendering-hint: true` keeps an element in a texture that only what is read inside it
  redraws.** `visit_layer` goes through the same `render_layer`, and the element's own `x` and `y` sit
  on the `Layer` around it, so it moves for free while its width, colour or content redraws it: a
  drawing that holds still while the window repaints (`seek-bars-strip.slint`). **A width marked dirty
  counts at the same value**, so a sibling `Text` that is measured in the same row redraws it at every
  change of its string: give that text a box of fixed size (`seek-row.slint`'s `TimeLabel`). A
  `SLINT_DEBUG_PERFORMANCE` layer count can't show a redraw, a texture of the same size being reused
  uncounted (`create_layer_target`): break on `render_into_layer`. A plain clip cuts the texture on
  whole device pixels, femtovg copying it past the scissor's soft edge (`render_unclipped_image_blit`),
  so a clip moving by less than a pixel steps. Beside the hint an `opacity` has the `Layer` for a
  child, so below 1 it holds a second texture even on a `Path`, which `opacity_layers.rs` doesn't
  see. A change of its value redraws neither texture, where a change of the brush redraws the
  drawing: fade a small figure through its brush.

- **FemtoVG antialiases every rounded fill, stroke and clip on its own, and the coverages of one
  curve stack**, so a corner drawn twice reads harder than its radius: a `background` under a
  rounded clip filled to the edge, a border over a separately rounded fill, a stroke ending on a
  clip's edge. Cures: the fill a square child inside the clip; fill and border on one element,
  tucked under the stroke; `EdgeOutline` for a stroke inside a clip. **The tuck holds only under an
  opaque border** (`draw_border_rectangle`): a translucent one takes a `TuckedFill`, except over a
  drop shadow, which shows through a tucked rim.

- **A `background: transparent` written out costs a discarded path per element per frame.**
  `select_native_class` (`llr/native_class_selection.rs`) picks the native class by which
  properties are bound, so the element
  leaves `Empty`, and a plain `Rectangle`'s `draw_rectangle` builds its path before reading the
  paint. Delete it. **A plain fill only sometimes transparent pays the same**: put it behind an
  `if` on the eased float rather than its target, so it outlives the fade-out, carrying no
  layout-watching tracker. A rounded or bordered fill doesn't, `draw_border_rectangle` resolving
  its paints first.

- **A gradient stop inset from the extents drops FemtoVG off its two-stop path, at the cost of a
  slab of the GPU driver's pool.** `GradientColors::from_stops` answers `TwoStop` (uniforms, no
  texture) only for exactly two stops at or past `0` and `1`; else `MultiStop` builds a 256×1
  texture per stop set (`GradientStore`). Source predicts the trigger, not the size: the driver
  backs that kilobyte with a slab it keeps, billed while something animates over it
  (`aurora_backdrop_tests.rs`).

- **A drop shadow that changes over an animation leaves a texture per frame resident.**
  `BoxShadowCache` (`i-slint-core/graphics/boxshadowcache.rs`) keeps sixteen keyed by size, colour,
  blur, radius, spread and the caster's fill and border (`BoxShadowOptions`) after the animation
  ends. Switch a shadow rather than easing it or its caster's size or fill; only GPU memory shows
  the miss.

- **A flash-free image cross-fade is two slots, never cleared under a fade.** Rust writes the
  inactive slot and flips a `use-a` bool; a slot is cleared only where no fade can still read it.

## Text

- **Nothing that draws text may be cut to its layout box, which is a line box, not the ink.**
  Vazirmatn is patched to a ~1.05 em line box (`1650/-500`, `USE_TYPO_METRICS`) while its outlines
  reach `yMax 2163` / `yMin -1160`, so a crop removes Arabic marks no Latin review sees:
  - **`opacity` below 1, `0` included, renders the subtree into a texture sized to child
    geometry.** `Opacity::need_layer` (`i-slint-core/items.rs`) bails at 1.0 and on an element with
    no children; else `item_children_bounding_rect` sizes it, a `Text`'s `bounding_rect` being its
    line box. A fade crops while it runs, a dimmed state or a rest at `0` for as long as it lasts,
    and one whose bounds move is re-allocated every frame (`opacity_layers.rs`). Fold the alpha
    into the brush (`transparentize`, which multiplies where `with-alpha` sets), pass a `fade`
    float where there is none (`ArtworkImage`), or, where the brushes feed the component's own
    `animate`s, leave the faded element childless (`IconButton`). Verify by names in the enclosing
    struct's item fields, a sub-component having no `ITEM_TREE`. `view-transition.slint` has no
    cure, one of the layers `opacity_layers.rs` keeps.
  - **A `Text`'s default `overflow: clip` pushes a scissor at its box**
    (`textlayout/sharedparley.rs` → `combine_clip`). `overflow: elide` pushes one only where the
    first line overflows the box's height (`first_line_exceeds_height`), so user text wants elide,
    with slack in any fixed height. Elide also lowers the layout `min` to one `…`, so an
    over-packed row compresses and truncates.
  - **A `StyledText` clips at its box whatever it is given**, its `overflow` fixed at `clip`
    (`items/text.rs`), so its box carries the slack a fixed-height `Text` would
    (`lyrics-panel.slint`).

- **A `StyledText` is not a `Text` with spans.** It takes no `font-weight`, bold coming from
  `**…**`. A transparent `default-color` draws none of its spans, coloured ones included,
  `draw_text` returning on the fill brush before it shapes (`textlayout/sharedparley.rs`). It
  accepts every press, move and release (`items/text.rs`), so a `TouchArea` beneath it gets none.
  `@markdown` parses only its template, again on every evaluation (`parse_markdown`): an
  interpolated string draws as plain text, and a brush inside `<font color='…'>` converts to a
  colour (`passes/resolving.rs`).

- **A faked placeholder `Text` in a non-layout parent paints past its field, `overflow: elide`
  alone not stopping it.** `make_default_implicit` sizes it to `max(preferred, min)` of its
  untruncated `layout_info`, and `text_layout_info` lowers only `min`. Bound the width and elide; a
  locale bug in practice (`placeholder_tests.rs`).

- **A `Text`'s horizontal layout info is intrinsic to its string**, never read back from the width
  it was handed, so sizing a slot off it is a derivation, not a cycle.

- **A glyph the bundled faces lack pulls a fallback face whose taller metrics set the line box**,
  shifting the patched glyphs off-centre. Draw it as a sibling `MaterialIcon`.

- **Material Symbols need a collapsed line box**, `Text` defaulting to ~1.2× `font-size`: a fixed
  square (`MaterialIcon`).

## Paths and gradients

- **Generated `Path` geometry crosses as an SVG `commands` string, with an explicit viewbox and
  `fit: fill`.** `for` inside a `Path` is rejected (slint-ui/slint#754); without a viewbox Slint
  fits the path's own bounds every frame, and `contain` letterboxes. **Wind closed figures
  counter-clockwise on screen**: `draw_path` marks a negative area `Solidity::Hole`, and a concave
  fill's fringe falls outside it, stepping the edge. The sum skips the closing segment, so close
  along a vertical edge or one at `y = 0`.

- **A number turned into a string in `.slint` writes the running translation's decimal separator,
  so a `commands` string built with `+` breaks in every bundled locale but English.**
  `SlintContext::format_number` (`i-slint-core/context.rs`) swaps in the separator
  `select_bundled_translation` installs, and the path parser rejects `5,5`. Integers pass until a
  fraction lands. Use `.to-string-unlocalized()` on every number something parses; text a person
  reads keeps `+`, and Rust's `format!` is unaffected. Tell: `format_number (` in a
  `PathData :: Commands` binding.

- **A round cap on a 1 px stroke draws nothing at scale factor 1, and its two tips differ.**
  femtovg's `expand_stroke` (`path/cache.rs`) floors `curve_divisions` at two, so the round caps
  emit no area, and the hard edge through pixel centres is kept at one tip and dropped at the other.
  HiDPI hides it. Use `LineCap.square`, whose fringe fades both tips alike.

## Drag and drop

- **Slint's in-window drag goes round a list, never in a row, and a `DropArea` drawn over another
  takes its drops** (`drag_mounts.rs`):
  - **A `DragArea` in a row never hears its drag end**, the runtime holding the source weakly and a
    `ListView` destroying rows. `DragSource` is the one spelling.
  - **It drags from any left press it contains**, a touch included, so "the row last pressed"
    needs every press to clear it (`globals/drag.slint`).
  - **It accepts every left press its children don't**, so size it to its rows where something
    behind still wants the press.
  - **A release over no accepting `DropArea` ends as an `Exit`, not a `Drop`** (`window.rs`); the
    end every drag reaches is its source's `dragging` falling.
  - **A `Drop` goes to whatever the hit test finds**, and a `DropArea` takes any it receives
    (`items/drag_n_drop.rs`), so one in front eats a target's drops while refusing every move.

- **Stock Slint 1.19 + winit 0.30 have no OS file drop on Wayland, and no pointer during one
  anywhere**: `DragArea`/`DropArea` is in-process, with no `PathBuf`. The vendored fork reports the
  pointer and Rust routes the drop (`window_chrome::file_drop`); winit #4571 is the upstream fix.

## Accessibility

- **A `Text` is read unless told otherwise**, `apply_builtin` (`passes/lower_accessibility.rs`)
  giving every one a role and its own string as the name, and an `Image` a role with no name. So a
  ligature is spoken as written, and a control's own label is read once more inside it.

- **`accessible-role: none` hides an element and not its children**: `accessible_descendents`
  (`i-slint-core/accessibility.rs`) walks on through it. The role is a constant expression, so it
  can't switch on a property.

- **`accessible-role: none` at a mount doesn't silence a component that sets its own role.** The
  compiler ORs the two (`is_accessible |=`, `llr/lower_to_item_tree.rs`), so the element stays,
  with its label and press and no role: "Custom" on Windows. Another role does override. So a
  component read at some mounts and silent at others takes its role at the mount (`MetaChip`,
  `UpNextRow`), and `none` goes only on a builtin.

- **A component that inherits `Text` can't silence itself.** `apply_builtin` runs on each mount as well
  and hands it the string as its label, the role set inside counting as one
  (`lower_accessibility_properties`), so a screen reader finds an element with no role. Put the `Text`
  in a layout, `accessible-role: none` on it (`TrackTitle`, `PlayCount`).

- **A clip hides an element from a screen reader and transparency doesn't.** The winit backend marks
  hidden what `is_visible` (`i-slint-core/item_tree.rs`) finds outside the clips above it,
  `visible: false` being one such clip. Alpha, `fade` and `opacity` at 0 all stay exposed, which is
  what lets a hover-only card button be reached. One mounted by an `if` on the hover can't be: there
  is no element until the pointer is over it. So text that rests transparent is still read, and
  binds `visible` to its fade as well (`library-tab-band.slint`).

- **`accessible-expanded` says nothing on Linux and can't be undone from Windows.**
  `accesskit_atspi_common` has no mapping for it. On Windows it takes the plain press away
  (`is_invocable`, `accesskit_consumer`), leaving Expand and Collapse, and the backend's
  `handle_request` answers only Expand. An element that carries it anyway owes an
  `accessible-action-expand`.

- **`accessible-item-selectable` costs a list item something on each platform while it isn't
  selected.** Orca says "not selected" on every one (`speech_generator.py`), a tab excepted, and
  Windows takes the plain press away for a Select (`is_invocable`, `accesskit_consumer`). So a row
  binds it to the condition `accessible-item-selected` reads. On a selected one AccessKit drops a
  Select (`set_selected`, `accesskit_windows`), but Narrator sends RemoveFromSelection, which
  arrives as the plain press. For a client that sends only Select, a nav row whose press still does
  something isn't selected to a screen reader (`NavRow.spoken-selected`).

- **Narrator reads a list item's `accessible-description` only on Insert+0**, at every verbosity
  level, and a checkbox's or button's on landing. State a list item must be heard to have goes in
  its label (`TrackSpeech.row-label`).

- **A screen reader can focus a role, not an element.** The winit backend offers focus on every
  button, checkbox, combobox, list item, slider, spin box, tab and text input
  (`build_node_without_children`, `accesskit.rs`), and Narrator sends such a request at each move
  while it syncs its cursor with the focus. `control-focus.slint` says what happens to one
  nothing takes. On a control already focused it still runs `focus-lost` then `focus-gained`, so
  state a `focus-gained` resets is gone before the action behind it lands (`spoken-slider.slint`).

- **`accessible-delegate-focus` reaches no further than the next element with a role**
  (`accessible_descendents`, `i-slint-core/accessibility.rs`), so it goes on the list itself, the
  keyboard's holder inside it. On anything round a `ListView`, itself a `list`, it finds no row.

- **A screen reader's press reaches no `close-policy`**, which answers only the mouse and Escape
  (`WindowInner`, `i-slint-core/window.rs`), so a popup entry leaning on it acts and leaves its menu
  up. The entry closes the popup itself, a second `close()` doing nothing.

- **Orca speaks every change of the focused control's `accessible-description` and Narrator none.**
  So Orca reads a countdown bound there each second: freeze one that moves by itself
  (`OverflowMenu.spoken-sleep-left`). Bind there what a press should be heard to change, and show it
  in a `Text` that is a live region on Windows only, or Orca says it twice (`FlyoutStepper`).

- **Narrator says a slider's value as a percentage of its range**, 3 of 5 stars as "60%", whatever
  the unit.

- **An announcement is lost when it comes too close to another, or too early.** Orca drops one within
  0.1 s of the app's last (`_ignore_by_spam_filter`, `event_manager.py`), so what is said together is
  one live region's label (`notification-card.slint`), and what can land beside a notice waits it out
  (`live-announcer.slint`). Emptying a live region's label is itself announced, and leaves a nameless
  element to stop on, so hide the region while it is empty: it is announced when it reappears with
  words. And AccessKit announces nothing in the first tree a reader is handed (`register_tree`,
  `accesskit_atspi_common`'s `adapter.rs`), so what is up at launch changes its label later
  (`onboarding-overlay.slint`).

- **Narrator reads a focused control again when its `accessible-label` changes**, and Orca a
  list item but not a button. So a control newly named for what is playing writes
  `TrackSpeech.said-by-focus` when it has the focus, and `LiveAnnouncer` leaves those words out on
  Windows only.

- **A slider goes through `SpokenSlider`, its bounds and step whole**, as its header argues.

- **Nothing in a `Dropdown` but its value text is `accessible-item-selected`** (`dropdown.slint`).

- **An element with a role and children can leave visible ones unreachable on Linux as its page
  closes.** The winit backend hands a dropped component's id to the next one built
  (`free_component_ids`, `accesskit.rs`), and `remove_subtree` (`accesskit_atspi_common`'s
  `adapter.rs`) unregisters the old children of a container going hidden by id, one a visible
  element now holds included. That element stays listed and answers "Unknown object", which no
  screenshot or MCP query shows: walk the AT-SPI tree after a page change.
- **The root of an `if` takes no role when the nearest role above it is on the root of a row or of
  another branch**, the same id reuse swapping the two (`hover-button.slint` argues it): hide the
  inner one with `visible`, or silence it. A list behind an `if` puts its role on a child of the
  branch, its rows being roots too (`strip-panel.slint`).

## Filter boxes

- **A filter box binds `text <=> SomeGlobal.filter` and `blur-trigger: SomeGlobal.blur-search-tick`,
  a backdrop `TouchArea` bumping the tick, and clears both on nav-away**, debouncing through
  `FilterThrottle` and matching through `Needle` (`ui-patterns.md`'s Filtering). A box that settles
  a query property (Settings) clears input and query both, or it holds text nothing filters by.
