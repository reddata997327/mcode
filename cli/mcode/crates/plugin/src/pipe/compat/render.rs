//! Rust counterpart of the TypeScript module `mcode/packages/cli-rs/crates/plugin/src/pipe/compat/render.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createRenderer } from "solid-js/universal"
//   import {
//   import { createTextAttributes, isStyledText, RGBA, TextAttributes } from "./core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Focus = String; // original interface had only unsupported members
pub type Scrolls = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
#[derive(Debug, Clone, Default)]
pub struct VNode {
}

impl VNode {
    pub fn new(_public_tag__string: String) -> Self {
        Default::default()
    }

    pub fn focused() {
        // focused() {
        //     return this.#focused[0]()
    }
    pub fn focused(_focused: bool) {
        // focused(focused: boolean) {
        //     this.#focused[1](focused)
    }
    pub fn requestRender() {
        // requestRender() {
        //     touch(this)
    }
    pub fn on(_name: String, _listener: Listener) {
        // on(name: string, listener: Listener) {
        //     this.listeners.set(name, [...(this.listeners.get(name) ?? []), listener])
        //     return this
    }
    pub fn addListener(_name: String, _listener: Listener) {
        // addListener(name: string, listener: Listener) {
        //     return this.on(name, listener)
    }
    pub fn prependListener(_name: String, _listener: Listener) {
        // prependListener(name: string, listener: Listener) {
        //     this.listeners.set(name, [listener, ...(this.listeners.get(name) ?? [])])
        //     return this
    }
    pub fn once(_name: String, _listener: Listener) {
        // once(name: string, listener: Listener) {
        //     const once = (...args: unknown[]) => {
        //       this.off(name, once)
        //       return listener(...args)
        //     }
        //     return this.on(name, once)
    }
    pub fn off(_name: String, _listener: Listener) {
        // off(name: string, listener: Listener) {
        //     const list = this.listeners.get(name) ?? []
        //     const index = list.indexOf(listener)
        //     if (index !== -1) this.listeners.set(name, list.toSpliced(index, 1))
        //     return this
    }
    pub fn removeListener(_name: String, _listener: Listener) {
        // removeListener(name: string, listener: Listener) {
        //     return this.off(name, listener)
    }
    pub fn removeAllListeners(_name: String) {
        // removeAllListeners(name?: string) {
        //     if (name === undefined) this.listeners.clear()
        //     else this.listeners.delete(name)
        //     return this
    }
    pub fn listenerCount(_name: String) {
        // listenerCount(name: string) {
        //     return this.listeners.get(name)?.length ?? 0
    }
    pub fn emit(_name: String, ____args__unknown__: String) {
        // emit(name: string, ...args: unknown[]) {
        //     const list = this.listeners.get(name) ?? []
        //     for (const listener of list) listener(...args)
        //     return list.length > 0
    }
    pub fn focus() {
        // focus() {
        //     const root = rootOf(this)
        //     if (root.owner) return root.owner.focus?.focus(this)
        //     const report = this.made && runWithOwner(this.made, () => useContext(ReportContext))
        //     if (FOCUSABLE.has(this.tag)) report?.(`focus() of an <${this.tag}> in no mount`)
    }
    pub fn blur() {
        // blur() {
        //     rootOf(this).owner?.focus?.blur(this)
    }
    pub fn scrollTop() {
        // scrollTop() {
        //     return rootOf(this).owner?.scrolls?.state(this)?.offset ?? 0
    }
    pub fn scrollHeight() {
        // scrollHeight() {
        //     return rootOf(this).owner?.scrolls?.state(this)?.extent ?? 0
    }
    pub fn viewport() {
        // viewport() {
        //     const state = rootOf(this).owner?.scrolls?.state(this)
        //     return { width: Number(this.props.width) || 0, height: state?.viewport ?? Infinity }
    }
    pub fn scrollTo(_to: String /* number | { y?: number } */) {
        // scrollTo(to: number | { y?: number
    }
    pub fn scrollBy(_by: String /* number | { y?: number } */) {
        // scrollBy(by: number | { y?: number
    }
    pub fn scrollChildIntoView(_id: String) {
        // scrollChildIntoView(id: string) {
        //     rootOf(this).owner?.scrolls?.into?.(this, id)
    }
    pub fn value() {
        // value() {
        //     return this.typed ?? String(this.props.value ?? this.props.initialValue ?? "")
    }
    pub fn value(_value: String) {
        // value(value: string) {
        //     this.typed = undefined
        //     this.props.value = value
        //     touch(this)
    }
    // Original TypeScript signature (returns Rect | undefined).
    pub fn measure() {
        // measure(): Rect | undefined {
        //     if (!this.measured) {
        //       this.measured = true
        //       touch(this)
        //     }
        //     // An unmeasured root can still use the room promised in its mount input.
        //     const rect = rootOf(this).owner?.scrolls?.rect?.(this)
        //     if (!rect || (rect.width === 0 && rect.height === 0)) return this.ahead()
        //     // A fixed width (or height) is what the host lays the node out at, as such a node does not shrink: it answers at
        //     // once, where the host's rect is of the tree before the plugin set it, a frame late. RomaTui's layout follows a
        //     // set size at once, so a plugin that sizes a node from its own size never sees the old one.
        //     const fixed = (value: unknown, laid: number) => (typeof value === "number" ? value : laid)
        //     return { ...rect, width: fixed(this.props.width, rect.width), height: fixed(this.props.height, rect.height) }
    }
    // Original TypeScript signature (returns Rect | undefined).
    pub fn ahead() {
        // private ahead(): Rect | undefined {
        //     const room = this.parent?.room
        //     if (!room || this.parent?.parent) return undefined
        //     const width = this.props.width === "100%" ? room.width : typeof this.props.width === "number" ? this.props.width : undefined
        //     const height = typeof this.props.height === "number" ? this.props.height : 0
        //     return width === undefined ? undefined : { x: 0, y: 0, width, height }
    }
    pub fn getLayout() {
        // getLayout() {
        //     const rect = this.measure()
        //     const node = this
        //     const [x, y, width, height] = [rect?.x ?? 0, rect?.y ?? 0, rect?.width ?? 0, rect?.height ?? 0]
        //     const parent = () => (node.parent?.parent ? node.parent.measure() : undefined)
        //     return {
        //       x,
        //       y,
        //       width,
        //       height,
        //       get left() {
        //         return x - (parent()?.x ?? 0)
        //       },
        //       get top() {
        //         return y - (parent()?.y ?? 0)
        //       },
        //       get right() {
        //         return x - (parent()?.x ?? 0) + width
        //       },
        //       get bottom() {
        //         return y - (parent()?.y ?? 0) + height
        //       },
        //     }
    }
    // Original TypeScript signature (returns undefined)
        return).
    pub fn measure() {
        // measure() : undefined)
        //     return {
        //       x,
        //       y,
        //       width,
        //       height,
        //       get left() {
        //         return x - (parent()?.x ?? 0)
        //       },
        //       get top() {
        //         return y - (parent()?.y ?? 0)
        //       },
        //       get right() {
        //         return x - (parent()?.x ?? 0) + width
        //       },
        //       get bottom() {
        //         return y - (parent()?.y ?? 0) + height
        //       },
    }
    pub fn left() {
        // left() {
        //         return x - (parent()?.x ?? 0)
    }
    pub fn top() {
        // top() {
        //         return y - (parent()?.y ?? 0)
    }
    pub fn right() {
        // right() {
        //         return x - (parent()?.x ?? 0) + width
    }
    pub fn bottom() {
        // bottom() {
        //         return y - (parent()?.y ?? 0) + height
    }
    pub fn focusChanged(_focused: bool) {
        // focusChanged(focused: boolean) {
        //     if (this.#focused[0]() === focused) return
        //     this.#focused[1](focused)
        //     this.emit(focused ? "focused" : "blurred")
    }
    pub fn getChildren() {
        // getChildren() {
        //     return [...this.children]
    }
    pub fn add(_child: VNode, _index: f64) {
        // add(child: VNode, index?: number) {
        //     if (!(child instanceof VNode)) return rootOf(this).owner?.report?.("a renderable built with new")
        //     insertNode(this, child, index === undefined ? undefined : this.children[index])
    }
    pub fn insertBefore(_child: VNode, _anchor: VNode) {
        // insertBefore(child: VNode, anchor?: VNode) {
        //     if (!(child instanceof VNode)) return rootOf(this).owner?.report?.("a renderable built with new")
        //     insertNode(this, child, anchor instanceof VNode ? anchor : undefined)
    }
    pub fn remove(_id: String) {
        // remove(id: string) {
        //     const child = this.children.find((node) => node.props.id === id)
        //     if (child) remove(this, child)
    }
    pub fn defineProperty(_VNode_prototype: String, _name: String, __________Prefer_measured_size_over_the_requested_layout_size______get_this__VNode: String) {
        // defineProperty(VNode.prototype, name, {
        //     // Prefer measured size over the requested layout size.
        //     get(this: VNode) {
        //       if (name !== "width" && name !== "height") return this.props[name]
        //       return this.measure()?.[name] ?? 0
        //     },
        //     set(this: VNode, value: unknown) {
        //       if (this.props[name] === value) return
        //       this.props[name] = value
        //       touch(this)
        //     },
    }
    pub fn set(_this: VNode, _value: String) {
        // set(this: VNode, value: unknown) {
        //       if (this.props[name] === value) return
        //       this.props[name] = value
        //       touch(this)
    }
    pub fn rootOf(_node: VNode) {
        // rootOf(node: VNode) {
        //   let at = node
        //   while (at.parent) at = at.parent
        //   return at
    }
    pub fn touch(_node: VNode) {
        // touch(node: VNode) {
        //   rootOf(node).owner?.invalidate()
    }
    pub fn textual(_node: VNode) {
        // textual(node: VNode) {
        //   return node.tag === "#text" || SPANS.has(node.tag)
    }
    pub fn insertNode(_parent: VNode, _node: VNode, _anchor: VNode) {
        //
    }
    // Original TypeScript signature (returns -1
      if (index === -1) parent.children.push(node)
      else parent.children.splice(index, 0, node)
      node.parent = parent
      touch(parent)
    }
    
    function remove(parent: VNode, node: VNode)).
    pub fn indexOf(_anchor: String) {
        // indexOf(anchor) : -1
        //   if (index === -1) parent.children.push(node)
        //   else parent.children.splice(index, 0, node)
        //   node.parent = parent
        //   touch(parent)
        // }
        //
        // function remove(parent: VNode, node: VNode) {
        //   const index = parent.children.indexOf(node)
        //   if (index !== -1) parent.children.splice(index, 1)
        //   node.parent = undefined
        //   touch(parent)
    }
    // Original TypeScript signature (returns string).
    pub fn plain(_node: VNode) {
        // plain(node: VNode): string {
        //   return node.tag === "#text" ? (node.text ?? "") : node.children.map(plain).join("")
    }
    pub fn createElement(_tag: String) {
        // createElement(tag) {
        //     if (UNSUPPORTED.has(tag)) throw new Error(`<${tag}> is not supported by mcode's JS host`)
        //     if (!ELEMENTS.has(tag)) throw new Error(`[Reconciler] Unknown component type: ${tag}`)
        //     const node = new VNode(tag)
        //     node.made = getOwner()
        //     return node
    }
    pub fn createTextNode(_value: String) {
        // createTextNode(value) {
        //     const node = new VNode("#text")
        //     node.text = String(value)
        //     return node
    }
    pub fn replaceText(_node: String, _value: String) {
        // replaceText(node, value) {
        //     node.text = value
        //     touch(node)
    }
    pub fn isTextNode(_node: String) {
        // isTextNode(node) {
        //     return node.tag === "#text"
    }
    pub fn setProperty(_node: String, _name: String, _value: String) {
        // setProperty(node, name, value) {
        //     const was = node.props.focused
        //     // A node other than a span takes each prop of a `style` as its own. A span is read by its `style` and `href` alone
        //     // (`inner`), as RomaTui's spans are.
        //     if (!SPANS.has(node.tag) && name === "style") Object.assign(node.props, value ?? {})
        //     else node.props[name === "text" ? "content" : name] = value
        //     touch(node)
        //     // A field's or a scroll box's `focused` focuses it as it turns true, also as it is created, and blurs it as it turns
        //     // false, as RomaTui's does; once it is in its mount, a microtask later (contract 2.x, `focus-input`). A focused
        //     // scroll box scrolls on the arrows and the page keys (sidebar-prompt's dialog).
        //     if (name === "focused" && FOCUSED.has(node.tag) && !!value !== !!was)
        //       queueMicrotask(() => (value ? node.focus() : node.blur()))
        //   },
        //   insertNode(parent, node, anchor) {
        //     if (!(node instanceof VNode)) return rootOf(parent).owner?.report?.("a renderable built with new")
        //     insertNode(parent, node, anchor instanceof VNode ? anchor : undefined)
        //   },
        //   removeNode(parent, node) {
        //     if (!(node instanceof VNode)) return
        //     // Solid removes a node here, and moves one with `insertNode`, which keeps its focus.
        //     rootOf(parent).owner?.focus?.detached?.(node)
        //     remove(parent, node)
        //   },
        //   getParentNode(node) {
        //     return node.parent
        //   },
        //   getFirstChild(node) {
        //     return node.children[0]
        //   },
        //   getNextSibling(node) {
        //     const siblings = node.parent?.children ?? []
        //     return siblings[siblings.indexOf(node) + 1]
        //   },
        // })
        //
        // export const {
        //   render,
        //   effect,
        //   memo,
        //   createElement,
        //   createTextNode,
        //   insert,
        //   spread,
        //   setProp,
        //   mergeProps,
        //   use,
        // } = renderer
        // export { createComponent, insertNode }
        //
        // export interface Screen {
        //   width(): number
        //   height(): number
        //   renderer: Record<string, unknown>
        // }
        //
        // export const ScreenContext = createContext<Screen>()
        // const ReportContext = createContext<((feature: string) => void) | undefined>()
        //
        // export function useRenderer() {
        //   return useContext(ScreenContext)?.renderer ?? {}
        // // ... (truncated 167 lines)
    }
    // Original TypeScript signature (returns node.blur()))
      },
      insertNode(parent, node, anchor)).
    pub fn focus() {
        // focus() : node.blur()))
        //   },
        //   insertNode(parent, node, anchor) {
        //     if (!(node instanceof VNode)) return rootOf(parent).owner?.report?.("a renderable built with new")
        //     insertNode(parent, node, anchor instanceof VNode ? anchor : undefined)
    }
    pub fn removeNode(_parent: String, _node: String) {
        // removeNode(parent, node) {
        //     if (!(node instanceof VNode)) return
        //     // Solid removes a node here, and moves one with `insertNode`, which keeps its focus.
        //     rootOf(parent).owner?.focus?.detached?.(node)
        //     remove(parent, node)
    }
    pub fn getParentNode(_node: String) {
        // getParentNode(node) {
        //     return node.parent
    }
    pub fn getFirstChild(_node: String) {
        // getFirstChild(node) {
        //     return node.children[0]
    }
    pub fn getNextSibling(_node: String) {
        // getNextSibling(node) {
        //     const siblings = node.parent?.children ?? []
        //     return siblings[siblings.indexOf(node) + 1]
    }
    // Original TypeScript signature (returns number
      height(): number
      renderer: Record<string, unknown>
    }
    
    export const ScreenContext = createContext<Screen>()
    const ReportContext = createContext<((feature: string) => void) | undefined>()
    
    export function useRenderer()).
    pub fn width() {
        // width(): number
        //   height(): number
        //   renderer: Record<string, unknown>
        // }
        //
        // export const ScreenContext = createContext<Screen>()
        // const ReportContext = createContext<((feature: string) => void) | undefined>()
        //
        // export function useRenderer() {
        //   return useContext(ScreenContext)?.renderer ?? {}
    }
    pub fn useTerminalDimensions() {
        // useTerminalDimensions() {
        //   const screen = useContext(ScreenContext)
        //   return createMemo(() => ({ width: screen?.width() ?? 0, height: screen?.height() ?? 0 }))
    }
    pub fn unavailable(_name: String) {
        // unavailable(name: string) {
        //   return () => {
        //     missing.add(name)
        //   }
    }
    pub fn useKeyboard(_handler: Listener, _options: String /* { release?: boolean } */) {
        // useKeyboard(handler: Listener, options?: { release?: boolean
    }
    // Original TypeScript signature (returns unknown }
        | undefined
      if (!keys)).
    pub fn off(_name: String, _listener: Listener) {
        // off(name: string, listener: Listener): unknown }
        //     | undefined
        //   if (!keys) {
        //     missing.add("useKeyboard")
        //     return
    }
    pub fn add() {
        // add() {
    }
    pub fn play() {
        // play() {
    }
    pub fn pause() {
        // pause() {
    }
    // Original TypeScript signature (returns void
      crashed?: string
      // The reads its renders made, which the plugin keeps watching while it lives.
      keys: Set<string>
    }
    
    export function mount(
      render: () => unknown,
      screen: Screen,
      invalidate: () => void,
      crash: (error: unknown) => void,
      focus?: Focus,
      scrolls?: Scrolls,
      report?: (feature: string) => void,
    ): Mounted).
    pub fn dispose() {
        // dispose(): void
        //   crashed?: string
        //   // The reads its renders made, which the plugin keeps watching while it lives.
        //   keys: Set<string>
        // }
        //
        // export function mount(
        //   render: () => unknown,
        //   screen: Screen,
        //   invalidate: () => void,
        //   crash: (error: unknown) => void,
        //   focus?: Focus,
        //   scrolls?: Scrolls,
        //   report?: (feature: string) => void,
        // ): Mounted {
        //   const root = new VNode("box")
        //   root.owner = { invalidate, focus, scrolls, report }
        //   let dispose = () => {}
        //   const mounted: Mounted = { root, dispose: () => dispose(), keys: new Set() }
        //   const fail = (error: unknown) => {
        //     if (mounted.crashed !== undefined) return
        //     mounted.crashed = error instanceof Error ? error.message : String(error)
        //     // Discard partially built trees if rendering throws.
        //     root.children = []
        //     queueMicrotask(() => {
        //       dispose()
        //       root.children = []
        //       invalidate()
        //     })
        //     crash(error)
        //   }
        //   try {
        //     dispose = renderer.render(
        //       () =>
        //         createComponent(ScreenContext.Provider, {
        //           value: screen,
        //           get children() {
        //             return createComponent(ReportContext.Provider, {
        //               value: report,
        //               get children() {
        //                 return catchError(render, fail)
        //               },
        //             })
        //           },
        //         }),
        //       root,
        //     )
        //   } catch (error) {
        //     fail(error)
        //   }
        //   return mounted
    }
    pub fn createComponent(_ScreenContext_Provider: String, _____________value__screen____________get_children_: String) {
        // createComponent(ScreenContext.Provider, {
        //           value: screen,
        //           get children() {
        //             return createComponent(ReportContext.Provider, {
        //               value: report,
        //               get children() {
        //                 return catchError(render, fail)
        //               },
        //             })
        //           },
    }
    pub fn createComponent(_ReportContext_Provider: String, _________________value__report________________get_children_: String) {
        // createComponent(ReportContext.Provider, {
        //               value: report,
        //               get children() {
        //                 return catchError(render, fail)
        //               },
    }
    // Original TypeScript signature (returns Json).
    pub fn serialize(_root: VNode, _reading: Reading) {
        // serialize(root: VNode, reading: Reading): Json {
        //   const children = nodes(root.children, reading)
        //   const absolute = children.length > 0 && children.every((child) => child.layout?.absolute)
        //   return compact({
        //     type: "box",
        //     layout: absolute ? { absolute: { top: 0, right: 0, bottom: 0, left: 0 } } : undefined,
        //     children,
        //   })
    }
    // Original TypeScript signature (returns Json).
    pub fn claimTree(_root: VNode, _reading: Reading) {
        // claimTree(root: VNode, reading: Reading): Json {
        //   return root.props.visible === false ? compact({ type: "box", children: [] }) : node(root, reading)
    }
    // Original TypeScript signature (returns node(root, reading)
    }
    
    const LAYOUT = new Set(["width", "height", "minWidth", "maxWidth", "minHeight", "maxHeight", "flexGrow", "flexShrink", "margin", "marginX", "marginY", "marginLeft", "marginRight", "marginTop", "marginBottom", "position", "top", "right", "bottom", "left", "zIndex"])
    
    function nodes(children: VNode[], reading: Reading): Json[]).
    pub fn compact(___type___box___children______: String) {
        // compact({ type: "box", children: []
    }
    // Original TypeScript signature (returns Json).
    pub fn node(_at: VNode, _reading: Reading) {
        //
    }
}
pub fn rootOf(_node: VNode) {
    // let at = node
    //   while (at.parent) at = at.parent
    //   return at
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Screen {
    pub renderer: String /* Record<string, unknown> */,
}
pub const ScreenContext_SOURCE: &str = r#"createContext<Screen>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useRenderer() {
    // return useContext(ScreenContext)?.renderer ?? {}
}
pub fn useTerminalDimensions() {
    // const screen = useContext(ScreenContext)
    //   return createMemo(() => ({ width: screen?.width() ?? 0, height: screen?.height() ?? 0 }))
}
pub fn onResize(_callback: String /* (width: number, height: number) => void */) {
    // const size = useTerminalDimensions()
    //   createRenderEffect(() => callback(size().width, size().height))
}
pub const missing_SOURCE: &str = r#"new Set<string>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useKeyboard(_handler: Listener, _options: String /* { release?: boolean } */) {
    // const keys = useContext(ScreenContext)?.renderer.keyInput as
    //     | { on(name: string, listener: Listener): unknown; off(name: string, listener: Listener): unknown }
    //     | undefined
    //   if (!keys) {
    //     missing.add("useKeyboard")
    //     return
    //   }
    //   keys.on("keypress", handler)
    //   if (options?.release) keys.on("keyrelease", handler)
    //   onCleanup(() => {
    //     keys.off("keypress", handler)
    //     keys.off("keyrelease", handler)
    //   })
}
pub const useKeyHandler_SOURCE: &str = r#"useKeyboard"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const usePaste_SOURCE: &str = r#"unavailable("usePaste")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const onFocus_SOURCE: &str = r#"unavailable("onFocus")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const onBlur_SOURCE: &str = r#"unavailable("onBlur")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const useSelectionHandler_SOURCE: &str = r#"unavailable("useSelectionHandler")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const onAnimationTick_SOURCE: &str = r#"unavailable("onAnimationTick")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const useTimeline_SOURCE: &str = r#"() => {
  missing.add("useTimeline")
  return { add() {}, play() {}, pause() {} }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mounted {
    pub root: VNode,
    pub crashed: Option<String>,
    pub keys: String /* Set<string> */,
}
// Original TypeScript signature (returns Mounted).
pub fn mount(_render: String /* () => unknown */, _screen: Screen, _invalidate: String /* () => void */, _crash: String /* (error: unknown) => void */, _focus: Focus, _scrolls: Scrolls, _report: String /* (feature: string) => void */) {
    // const root = new VNode("box")
    //   root.owner = { invalidate, focus, scrolls, report }
    //   let dispose = () => {}
    //   const mounted: Mounted = { root, dispose: () => dispose(), keys: new Set() }
    //   const fail = (error: unknown) => {
    //     if (mounted.crashed !== undefined) return
    //     mounted.crashed = error instanceof Error ? error.message : String(error)
    //     // Discard partially built trees if rendering throws.
    //     root.children = []
    //     queueMicrotask(() => {
    //       dispose()
    //       root.children = []
    //       invalidate()
    //     })
    //     crash(error)
    //   }
    //   try {
    //     dispose = renderer.render(
    //       () =>
    //         createComponent(ScreenContext.Provider, {
    //           value: screen,
    //           get children() {
    //             return createComponent(ReportContext.Provider, {
    //               value: report,
    //               get children() {
    //                 return catchError(render, fail)
    //               },
    //             })
    //           },
    //         }),
    //       root,
    //     )
    //   } catch (error) {
    //     fail(error)
    //   }
    //   return mounted
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    pub dropped: String /* Set<string> */,
}
// Original TypeScript signature (returns Json).
pub fn serialize(_root: VNode, _reading: Reading) {
    // const children = nodes(root.children, reading)
    //   const absolute = children.length > 0 && children.every((child) => child.layout?.absolute)
    //   return compact({
    //     type: "box",
    //     layout: absolute ? { absolute: { top: 0, right: 0, bottom: 0, left: 0 } } : undefined,
    //     children,
    //   })
}
// Original TypeScript signature (returns Json).
pub fn claimTree(_root: VNode, _reading: Reading) {
    // return root.props.visible === false ? compact({ type: "box", children: [] }) : node(root, reading)
}
pub fn idOf(_at: VNode) {
    // if (typeof at.props.id === "string" && at.props.id) return at.props.id
    //   if (!ids.has(at)) ids.set(at, `romatui-${at.tag}-${++lastId}`)
    //   return ids.get(at)!
}
// Original TypeScript signature (returns string | undefined).
pub fn color(_value: String) {
    // if (value === undefined || value === null || value === "") return undefined
    //   if (value instanceof RGBA || (typeof value === "object" && "r" in (value as object))) {
    //     const rgba = value as RGBA
    //     if (rgba.token) return rgba.token
    //     const [r, g, b, a] = [rgba.r, rgba.g, rgba.b, rgba.a ?? 1].map((channel) =>
    //       Math.round(Math.min(1, Math.max(0, channel)) * 255)
    //         .toString(16)
    //         .padStart(2, "0"),
    //     )
    //     return `#${r}${g}${b}${a}`
    //   }
    //   const text = String(value)
    //   if (text === "transparent") return "#00000000"
    //   return text
}
