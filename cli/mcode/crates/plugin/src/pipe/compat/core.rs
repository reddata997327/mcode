//! Rust counterpart of the TypeScript module `mcode/packages/cli-rs/crates/plugin/src/pipe/compat/core.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { filetypes } from "./romatui.gen"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const TextAttributes_SOURCE: &str = r#"{
  NONE: 0,
  BOLD: 1 << 0,
  DIM: 1 << 1,
  ITALIC: 1 << 2,
  UNDERLINE: 1 << 3,
  BLINK: 1 << 4,
  INVERSE: 1 << 5,
  HIDDEN: 1 << 6,
  STRIKETHROUGH: 1 << 7,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MouseButtonItem {
    pub LEFT: String,
    pub MIDDLE: String,
    pub RIGHT: String,
    pub WHEEL_UP: String,
    pub WHEEL_DOWN: String,
}

pub fn MouseButton() -> Vec<MouseButtonItem> {
    vec![
        MouseButtonItem { LEFT: 0, MIDDLE: 1, RIGHT: 2, WHEEL_UP: 4, WHEEL_DOWN: 5 },
    ]
}
#[derive(Debug, Clone, Default)]
pub struct RGBA {
}

impl RGBA {
    pub fn new(_public_r__number: String, _public_g__number: String, _public_b__number: String, _public_a__number: String, _public_token___string: String) -> Self {
        Default::default()
    }

    pub fn fromValues(_r: f64, _g: f64, _b: f64, _a___1: String) {
        // static fromValues(r: number, g: number, b: number, a = 1) {
        //     return new RGBA(r, g, b, a)
    }
    pub fn fromInts(_r: f64, _g: f64, _b: f64, _a___255: String) {
        // static fromInts(r: number, g: number, b: number, a = 255) {
        //     return new RGBA(r / 255, g / 255, b / 255, a / 255)
    }
    pub fn fromHex(_hex: String) {
        // static fromHex(hex: string) {
        //     return hexToRgb(hex)
    }
    // Original TypeScript signature (returns [number, number, number, number]).
    pub fn toInts() {
        // toInts(): [number, number, number, number] {
        //     return [this.r, this.g, this.b, this.a].map((value) => Math.round(value * 255)) as [number, number, number, number]
    }
    pub fn toString() {
        // toString() {
        //     return `rgba(${this.r.toFixed(2)}, ${this.g.toFixed(2)}, ${this.b.toFixed(2)}, ${this.a.toFixed(2)})`
    }
    pub fn equals(_other: RGBA) {
        // equals(other?: RGBA) {
        //     return !!other && this.toInts().every((value, index) => value === other.toInts()[index])
    }
}
pub fn hexToRgb(_hex: String) {
    // const text = hex.replace(/^#/, "")
    //   const full = text.length === 3 || text.length === 4 ? [...text].map((char) => char + char).join("") : text
    //   const channel = (index: number) => parseInt(full.slice(index, index + 2), 16)
    //   if (!/^[0-9a-fA-F]{6}([0-9a-fA-F]{2})?$/.test(full)) return RGBA.fromValues(1, 0, 1, 1)
    //   return RGBA.fromInts(channel(0), channel(2), channel(4), full.length === 8 ? channel(6) : 255)
}
pub fn rgbToHex(_color: RGBA) {
    // return "#" + color.toInts().slice(0, 3).map((value) => value.toString(16).padStart(2, "0")).join("")
}
pub fn parseColor(_value: String /* string | RGBA */) {
    // if (value instanceof RGBA) return value
    //   if (value === "transparent") return RGBA.fromValues(0, 0, 0, 0)
    //   return value.startsWith("#") ? hexToRgb(value) : RGBA.fromValues(1, 1, 1, 1)
}
pub fn createTextAttributes(_style: String /* Record<string */, _boolean___undefined______: String) {
    // return (
    //     (style.bold ? TextAttributes.BOLD : 0) |
    //     (style.italic ? TextAttributes.ITALIC : 0) |
    //     (style.underline ? TextAttributes.UNDERLINE : 0) |
    //     (style.dim ? TextAttributes.DIM : 0) |
    //     (style.blink ? TextAttributes.BLINK : 0) |
    //     (style.inverse || style.reverse ? TextAttributes.INVERSE : 0) |
    //     (style.hidden ? TextAttributes.HIDDEN : 0) |
    //     (style.strikethrough ? TextAttributes.STRIKETHROUGH : 0)
    //   )
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextChunk {
    pub __isChunk: String /* true */,
    pub text: String,
    pub fg: Option<RGBA>,
    pub bg: Option<RGBA>,
    pub attributes: Option<f64>,
    pub link: Option<String /* { url: string } */>,
}
#[derive(Debug, Clone, Default)]
pub struct StyledText {
}

impl StyledText {
    pub fn new(_public_chunks__TextChunk__: String) -> Self {
        Default::default()
    }

}
// Original TypeScript signature (returns value is StyledText).
pub fn isStyledText(_value: String) {
    // return !!value && typeof value === "object" && BrandedStyledText in value
}
pub fn stringToStyledText(_content: String) {
    // return new StyledText([{ __isChunk: true, text: content }])
}
pub const bold_SOURCE: &str = r#"styled({ bold: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const italic_SOURCE: &str = r#"styled({ italic: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const underline_SOURCE: &str = r#"styled({ underline: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const strikethrough_SOURCE: &str = r#"styled({ strikethrough: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const dim_SOURCE: &str = r#"styled({ dim: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reverse_SOURCE: &str = r#"styled({ reverse: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const blink_SOURCE: &str = r#"styled({ blink: true })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fg_SOURCE: &str = r#"(color: string | RGBA) => styled({ fg: color })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bg_SOURCE: &str = r#"(color: string | RGBA) => styled({ bg: color })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const link_SOURCE: &str = r#"(url: string) => (input: Stylable) => ({
  ...(typeof input === "object" && "__isChunk" in input ? input : { __isChunk: true as const, text: String(input) }),
  link: { url },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn t(_strings: TemplateStringsArray, ____values__Stylable__: String) {
    // const chunks: TextChunk[] = []
    //   strings.forEach((raw, index) => {
    //     if (raw) chunks.push({ __isChunk: true, text: raw, attributes: 0 })
    //     const value = values[index]
    //     if (typeof value === "object" && "__isChunk" in value) chunks.push(value)
    //     else if (value !== undefined) chunks.push({ __isChunk: true, text: String(value), attributes: 0 })
    //   })
    //   return new StyledText(chunks)
}
pub const extensionToFiletype_SOURCE: &str = r#"new Map<string, string>(filetypes.extensions as Array<[string, string]>)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const basenameToFiletype_SOURCE: &str = r#"new Map<string, string>(filetypes.basenames as Array<[string, string]>)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn extToFiletype(_extension: String) {
    // const token = normalizeFiletypeToken(extension)
    //   return token ? extensionToFiletype.get(token) : undefined
}
pub fn pathToFiletype(_path: String) {
    // if (typeof path !== "string") return undefined
    //   const basename = basenameOf(path)
    //   if (!basename) return undefined
    //   const known = basenameToFiletype.get(basename)
    //   if (known) return known
    //   const dot = basename.lastIndexOf(".")
    //   if (dot === -1 || dot === basename.length - 1) return undefined
    //   return extToFiletype(basename.substring(dot + 1))
}
pub fn infoStringToFiletype(_info: String) {
    // if (typeof info !== "string") return undefined
    //   const token = info.trim().split(/\s+/, 1)[0] ?? ""
    //   const direct = basenameToFiletype.get(token.toLowerCase())
    //   if (direct) return direct
    //   const normalized = normalizeFiletypeToken(token)
    //   if (!normalized) return undefined
    //   return basenameToFiletype.get(normalized) ?? pathToFiletype(normalized) ?? extToFiletype(normalized) ?? normalized
}
