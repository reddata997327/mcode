//! JSON Schema for the plugin ABI. The macros exhaustively match Rust fields and variants so additions require
//! a schema update. [`wire`] defines the request and reply envelopes.

use serde::Serialize;
use serde_json::{Value, json};

use crate::interact::{Interact, PanelInput};
use crate::v2::{
    Anchor, AnchorAt, Cause, ContentRef, DiffView, Edge, Fit, Frame, Geometry, LayoutReply,
    ListItem, Mode, MountId, Node, Notify, Paint, Palette, PartRef, Rect, Scroll, ScrollAlign,
    ScrollEvent, ScrollState, Source, Split, SurfaceInput, Target, Top, TranscriptRow,
    TranscriptView,
};
use crate::{
    Absolute, Action, Align, Border, BorderStyle, Changed, Click, Color, Edges, Justify, Layout,
    LocationRef, Overflow, Press, PromptInput, Sides, SlotInput, Span, TitleAlign, Width, Wrap,
};

/// What an [`Rgba`] is on the wire: `#rrggbbaa`. The host writes lowercase and reads either case.
pub(crate) const RGBA: &str = "^#[0-9a-fA-F]{8}$";

/// An object of type `$ty`: the fields of the first list are required, those of the second may be left out.
macro_rules! object {
    ($ty:ident, $description:expr, { $($required:ident: $rs:expr),* $(,)? } { $($optional:ident: $os:expr),* $(,)? }) => {{
        let _ = |value: &$ty| {
            let $ty { $($required: _,)* $($optional: _,)* } = value;
        };
        object(&[$((stringify!($required), $rs)),*], &[$((stringify!($optional), $os)),*], None, $description)
    }};
}

/// An enum of `$ty` tagged by `type`, of struct variants as [`object!`]'s. A variant of `flat` holds a struct, written
/// as a struct variant: its fields beside the tag.
macro_rules! tagged {
    ($ty:ident, $description:expr, $(flat {
        $($flat:ident($struct:ident) { $($frequired:ident: $frs:expr),* $(,)? } { $($foptional:ident: $fos:expr),* $(,)? }),* $(,)?
    },)? {
        $($(#[$meta:meta])* $variant:ident { $($required:ident: $rs:expr),* $(,)? } { $($optional:ident: $os:expr),* $(,)? }),* $(,)?
    } $(, newtype { $($new:ident: $inner:expr),* $(,)? })?) => {{
        let _ = |value: &$ty| match value {
            $($($ty::$flat($struct { $($frequired: _,)* $($foptional: _,)* }) => (),)*)?
            $($(#[$meta])* $ty::$variant { $($required: _,)* $($optional: _,)* } => (),)*
            $($($ty::$new(_) => (),)*)?
        };
        let mut variants: Vec<Value> = Vec::new();
        $($(
            variants.push(object(
                &[$((stringify!($frequired), $frs)),*],
                &[$((stringify!($foptional), $fos)),*],
                Some(&kebab(stringify!($flat))),
                "",
            ));
        )*)?
        $(
            $(#[$meta])*
            variants.push(object(
                &[$((stringify!($required), $rs)),*],
                &[$((stringify!($optional), $os)),*],
                Some(&kebab(stringify!($variant))),
                "",
            ));
        )*
        // A variant of one value, whose fields sit beside the tag.
        $($(
            variants.push(json!({ "allOf": [$inner, object(&[], &[], Some(&kebab(stringify!($new))), "")] }));
        )*)?
        described(json!({ "oneOf": variants }), $description)
    }};
}

/// An enum of `$ty` whose variants each hold one value, written as `{ "variant": value }`.
macro_rules! external {
    ($ty:ident, $description:expr, { $($variant:ident: $schema:expr),* $(,)? }) => {{
        let _ = |value: &$ty| match value {
            $($ty::$variant(_) => (),)*
        };
        let variants: Vec<Value> = vec![$({
            let name = kebab(stringify!($variant));
            let properties: serde_json::Map<String, Value> = [(name.clone(), $schema)].into_iter().collect();
            json!({ "type": "object", "properties": properties, "required": [name], "additionalProperties": false })
        }),*];
        described(json!({ "oneOf": variants }), $description)
    }};
}

/// An enum of `$ty` of unit variants, written as strings; the strings are serde's.
macro_rules! unit {
    ($ty:ident { $($variant:ident),* $(,)? }) => {{
        let _ = |value: &$ty| match value {
            $($ty::$variant => (),)*
        };
        strings(&[$($ty::$variant),*])
    }};
}

mod wire;

/// The JSON Schema of the plugin ABI 2.0, versioned by its `$id` and `x-abi`. Its definitions are normative: what a
/// plugin registers (`Manifest`), the requests of each side (`Request`, `HostRequest`, with
/// `InputTo`), what each is answered with (`x-messages` names the definition of each request type's reply:
/// `ViewReply`, `ClaimReply`, `LayoutReply`, `Handled`, ...), the tree a view returns (`Node`), and the binary list a
/// draw returns (`DrawList`).
pub fn schema() -> Value {
    let mut node = tagged!(Node, "A node of a surface's tree.", {
        Box { } { id: nullable(string()), row: boolean(), gap: uint16(), padding: pair(uint16(), uint16()),
            justify: reference("Justify"), align: reference("Align"), bg: nullable(reference("Color")),
            layout: reference("Layout"), on_click: nullable(reference("Click")),
            children: array(reference("Node")), border: nullable(reference("Border")),
            padding_sides: nullable(reference("Edges")), wrap: boolean(), overflow: reference("Overflow"),
            sticky: nullable(reference("Edge")), anchor: nullable(reference("Anchor")),
            split: nullable(reference("Split")), interact: Value::Null, visible: boolean() },
        Text { spans: array(reference("Span")) } { id: nullable(string()), fg: nullable(reference("Color")),
            wrap: reference("Wrap"), truncate: boolean(), selectable: boolean(),
            hover_fg: nullable(reference("Color")), layout: reference("Layout"),
            on_click: nullable(reference("Click")), hover_events: boolean() },
        Slot { path: string() } { },
        Markdown { source: reference("Source") } { id: nullable(string()) },
        Spinner { label: string() } { id: nullable(string()) },
        Scroll { } { id: nullable(string()), height: nullable(uint16()), follow: boolean(),
            layout: reference("Layout"), children: array(reference("Node")),
            notify_top: nullable(string()), user_scroll: boolean(), scrollbar: boolean() },
        Diff { content: reference("Source") } { id: nullable(string()), view: reference("DiffView"),
            filetype: nullable(string()), hunks: nullable(string()), wrap: reference("Wrap"), padding: uint16() },
        Input { } { id: nullable(string()), value: string(), placeholder: string(),
            lines: nullable(uint16()), layout: reference("Layout"), seen: nullable(uint64()) },
        List { } { id: nullable(string()), row: boolean(), items: array(reference("ListItem")),
            layout: reference("Layout"), notify_top: nullable(string()), user_scroll: boolean() },
        Code { content: reference("Source") } { id: nullable(string()), filetype: nullable(string()),
            numbers: boolean(), layout: reference("Layout") },
        Image { content: reference("Source") } { id: nullable(string()), fit: reference("Fit"),
            layout: reference("Layout") },
        Keep { key: string() } { },
        Canvas { } { id: nullable(string()), layout: reference("Layout"), version: uint64(), animate: boolean() },
        Fence { } { id: nullable(string()), bg: nullable(reference("Color")), layout: reference("Layout") },
    });
    // A box's `interact` is flattened: its fields sit beside the box's own.
    let interact = object!(Interact, "", { } {
        focusable: boolean(), pointer: boolean(), hover: nullable(reference("Color")), hover_events: boolean(),
    });
    if let Some(boxed) = node["oneOf"]
        .as_array_mut()
        .and_then(|variants| variants.first_mut())
    {
        let properties = boxed["properties"]
            .as_object_mut()
            .expect("a box has properties");
        properties.remove("interact");
        properties.extend(
            interact["properties"]
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
    }
    let defs: Vec<(&str, Value)> = vec![
        ("Node", node),
        (
            "ListItem",
            object!(ListItem, "An item of a list: a node with an id, and the rows assumed until it is laid out.", {
                node: reference("Node"),
            } { estimate: uint16() }),
        ),
        ("Edge", unit!(Edge { Top, Bottom })),
        (
            "Fit",
            unit!(Fit {
                Contain,
                Cover,
                Fill
            }),
        ),
        (
            "Anchor",
            object!(Anchor, "One of a named group of a scroll's anchors.", { group: string() } { variant: string() }),
        ),
        (
            "Split",
            object!(Split, "A row whose first child the user resizes.", { at: uint16() } { min: uint16() }),
        ),
        (
            "Source",
            external!(Source, "What a text-bearing node shows.", {
                Text: string(), Content: reference("ContentRef"), PartOutput: reference("PartRef"),
            }),
        ),
        ("ContentRef", {
            let _ = |value: &ContentRef| {
                let ContentRef(_) = value;
            };
            described(uint64(), "Content a view gave the host (`View::content`).")
        }),
        (
            "PartRef",
            object!(PartRef, "A tool call of a session, whose output a node shows.", {
            session: string(), part: string(),
        } { }),
        ),
        ("DiffView", unit!(DiffView { Unified, Split })),
        (
            "SurfaceInput",
            object!(SurfaceInput, "What a surface's view gets besides the plugin's own state.", {
                width: uint16(), height: uint16(), palette: reference("Palette"),
            } {
                full: boolean(), panel: nullable(reference("PanelInput")), changed: reference("Changed"),
                slot: nullable(reference("SlotInput")),
            }),
        ),
        (
            "SlotInput",
            object!(SlotInput, "What a slot passes to what renders in it.", { } {
                session_id: nullable(string()), prompt: nullable(reference("PromptInput")), width: uint16(),
                height: uint16(),
            }),
        ),
        (
            "PromptInput",
            object!(PromptInput, "The prompt's mode, and whether its details show.", {
                shell: boolean(), show_details: boolean(),
            } { }),
        ),
        (
            "Changed",
            object!(Changed, "What changed since a render's or a surface's last view.", { } {
                all: boolean(), sessions: array(string()), lists: array(string()),
                messages: array(pair(string(), string())), locations: array(reference("LocationRef")),
                local: boolean(), size: boolean(), woken: boolean(),
            }),
        ),
        (
            "LocationRef",
            object!(LocationRef, "A location: a directory, and a workspace in it.", { directory: string() } {
                workspace: nullable(string()),
            }),
        ),
        (
            "PanelInput",
            object!(PanelInput, "How a panel surface shows.", {
            width: uint16(), fullscreen: boolean(), focused: boolean(),
        } { forced: boolean() }),
        ),
        (
            "Frame",
            object!(Frame, "The frame a canvas draws for: its size in cells, why, and the animation's time.", {
            width: uint16(), height: uint16(), cause: reference("Cause"), dt: reference("Duration"),
        } { }),
        ),
        (
            "Cause",
            unit!(Cause {
                First,
                Resized,
                Version,
                Animate
            }),
        ),
        ("Duration", {
            let mut duration = object(
                &[
                    ("secs", uint64()),
                    (
                        "nanos",
                        json!({ "type": "integer", "minimum": 0, "maximum": 999_999_999 }),
                    ),
                ],
                &[],
                None,
                "A span of time in whole seconds and nanoseconds, as serde writes `std::time::Duration`, which \
                     refuses a field it does not know.",
            );
            duration["additionalProperties"] = json!(false);
            duration
        }),
        (
            "Palette",
            object!(Palette, "Every token of the page theme, by its path.", {
            mode: reference("Mode"), colors: json!({ "type": "object", "additionalProperties": reference("Rgba") }),
        } { }),
        ),
        ("Mode", unit!(Mode { Dark, Light })),
        (
            "MountId",
            object!(MountId, "One mount of a surface; a new generation each time.", {
            surface: string(), key: string(), generation: uint64(),
        } { }),
        ),
        (
            "Span",
            object!(Span, "Styled text.", { text: string() } {
                fg: nullable(reference("Color")), bg: nullable(reference("Color")), bold: boolean(), italic: boolean(),
                underline: boolean(), dim: boolean(), strikethrough: boolean(), link: nullable(string()),
            }),
        ),
        ("Color", {
            let _ = |value: &Color| match value {
                Color::Rgba(_) | Color::Token(_) => (),
            };
            described(
                json!({ "anyOf": [reference("Rgba"), string()] }),
                "A theme token path (`text.muted`), a scale step (`interactive.500`), `#rrggbb`, or an Rgba.",
            )
        }),
        (
            "Rgba",
            described(
                json!({ "type": "string", "pattern": RGBA }),
                "`#rrggbbaa`; the host writes lowercase.",
            ),
        ),
        (
            "Layout",
            object!(Layout, "How a node takes space in its parent's row or column.", { } {
                width: nullable(reference("Width")), grow: boolean(), shrink: nullable(boolean()),
                min_width: nullable(reference("Width")), max_width: nullable(reference("Width")),
                height: nullable(reference("Width")),
                min_height: nullable(reference("Width")), max_height: nullable(reference("Width")),
                margin: nullable(reference("Edges")), absolute: nullable(reference("Absolute")),
            }),
        ),
        (
            "Absolute",
            object!(Absolute, "Where an absolute node sits: cells from its parent's edges, and its paint order.", { } {
                top: nullable(int16()), right: nullable(int16()), bottom: nullable(int16()), left: nullable(int16()),
                z: int32(),
            }),
        ),
        (
            "Width",
            external!(Width, "A size in cells or in percent of the parent.", {
                Cells: uint16(), Percent: number(),
            }),
        ),
        (
            "Edges",
            object!(Edges, "Cells at each edge.", { } {
                top: int16(), right: int16(), bottom: int16(), left: int16(),
            }),
        ),
        (
            "Border",
            object!(Border, "A border on a box's edge.", { } {
                sides: reference("Sides"), style: reference("BorderStyle"), color: nullable(reference("Color")),
                title: nullable(string()), title_align: reference("TitleAlign"),
                bottom_title: nullable(string()), bottom_title_align: reference("TitleAlign"),
            }),
        ),
        (
            "Sides",
            object!(Sides, "The sides a border draws; all of them when left out.", { } {
                top: boolean(), right: boolean(), bottom: boolean(), left: boolean(),
            }),
        ),
        (
            "BorderStyle",
            unit!(BorderStyle {
                Single,
                Double,
                Rounded,
                Heavy
            }),
        ),
        (
            "TitleAlign",
            unit!(TitleAlign {
                Left,
                Center,
                Right
            }),
        ),
        ("Overflow", unit!(Overflow { Visible, Hidden })),
        (
            "Justify",
            unit!(Justify {
                Start,
                End,
                Center,
                SpaceBetween,
                SpaceAround
            }),
        ),
        (
            "Align",
            unit!(Align {
                Stretch,
                Start,
                Center,
                End
            }),
        ),
        ("Wrap", unit!(Wrap { Word, Char, None })),
        (
            "Click",
            object!(Click, "What a click on a node runs.", {
            action: reference("Action"), on: reference("Press"),
        } { }),
        ),
        ("Press", unit!(Press { Down, Up })),
        (
            "Action",
            tagged!(Action, "What a click asks the host to do.", {
                Command { name: string() } { input: nullable(string()) },
            }),
        ),
        (
            "ScrollAlign",
            tagged!(ScrollAlign, "Where a node goes when a `to` verb brings it into view.", {
                Start { } { },
                Keep { } { },
                Nearest { } { inset: uint16() },
            }),
        ),
        (
            "Scroll",
            tagged!(Scroll, "A scroll verb, an effect of a handler; the host clamps it to the content.", {
                To { node: string() } { align: reference("ScrollAlign") },
                Offset { offset: int32() } { },
                By { rows: int32() } { },
                Page { percent: int16() } { },
                Edge { edge: reference("Edge") } { },
                Step { group: string(), by: int32() } { inset: uint16() },
                Forget { } { },
            }),
        ),
        (
            "Target",
            tagged!(Target, "What a verb or a read names: a scroll of the plugin's surface, or the transcript.", {
                Node { surface: string(), id: string() } { },
                Transcript { } { },
            }),
        ),
        (
            "ScrollState",
            object!(ScrollState, "Where a scroll is, in rows.", {
                offset: int32(), viewport: int32(), extent: int32(),
            } { }),
        ),
        (
            "AnchorAt",
            object!(AnchorAt, "An anchor and its row in its scroll's content.", {
                id: string(), owner: string(), row: int32(),
            } { index: uint32(), variant: string() }),
        ),
        (
            "ScrollEvent",
            tagged!(ScrollEvent, "What the host tells a surface about its scrolls.", {
                Landed { scroll: string(), anchor: reference("AnchorAt") } { },
                UserScroll { scroll: string() } { },
            }),
        ),
        (
            "Notify",
            tagged!(Notify, "What a surface asks its `layout` call to be told about.", {
                Node { id: string() } { },
                Scroll { id: string() } { },
                Group { scroll: string(), group: string() } { },
                Transcript { } { },
            }),
        ),
        (
            "Rect",
            object!(Rect, "A rect in the surface's own cells.", {
                x: int32(), y: int32(), width: int32(), height: int32(),
            } { }),
        ),
        (
            "Top",
            object!(Top, "The top anchor of a group in a scroll.", {
                scroll: string(), group: string(), anchor: nullable(reference("AnchorAt")),
            } { }),
        ),
        (
            "Geometry",
            object!(Geometry, "What a `layout` call gets: this frame's geometry of what the surface named.", {
                rects: array(pair(string(), reference("Rect"))),
                scrolls: array(pair(string(), reference("ScrollState"))),
                groups: array(triple(string(), string(), array(reference("AnchorAt")))),
                tops: array(reference("Top")),
                moved_only: boolean(),
                reached: array(pair(string(), int32())),
                transcript: nullable(reference("TranscriptView")),
            } { mount: reference("MountId") }),
        ),
        (
            "Paint",
            object!(Paint, "A box's background `layout` sets.", { node: string(), bg: reference("Color") } { }),
        ),
        (
            "LayoutReply",
            object!(LayoutReply, "What a `layout` call returns.", { } {
                paints: array(reference("Paint")), again: boolean(),
            }),
        ),
        (
            "TranscriptView",
            object!(TranscriptView, "The session transcript's scroll, as the host publishes it.", {
                offset: int32(), viewport: int32(), extent: int32(), revision: uint64(), above: uint32(),
                rows: array(reference("TranscriptRow")),
            } { }),
        ),
        (
            "TranscriptRow",
            object!(TranscriptRow, "A mounted row of the transcript.", {
                kind: string(), message: string(), row: int32(), height: int32(),
            } { part: nullable(string()) }),
        ),
    ];
    let defs: serde_json::Map<String, Value> = defs
        .into_iter()
        .chain(wire::definitions())
        .map(|(name, schema)| (name.to_owned(), schema))
        .collect();
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": format!("mcode plugin ABI {}.{}", crate::ABI_MAJOR, crate::ABI_MINOR),
        "description": "Generated from mcode_plugin_abi by `examples/schema.rs`; do not edit. Normative for every \
                        binding: a plugin registers a Manifest; the host's `call` sends a \
                        Request and the plugin's sends a HostRequest, each answered as `x-messages` says by the \
                        request's type; a view answers a ViewReply whose tree is a Node, and a draw a DrawList. A \
                        field the schema leaves out of `required` may be left out; a reader ignores a field it does \
                        not know. A later 2.x minor only adds optional fields, request types and node kinds. \
                        The HTTP API's types are references into its OpenAPI document, \
                        `packages/protocol/openapi.json`, relative to this file.",
        "x-abi": { "major": crate::ABI_MAJOR, "minor": crate::ABI_MINOR, "features": crate::FEATURES },
        "x-messages": wire::messages(),
        "$defs": defs,
    })
}

fn object(
    required: &[(&str, Value)],
    optional: &[(&str, Value)],
    tag: Option<&str>,
    description: &str,
) -> Value {
    let mut properties: serde_json::Map<String, Value> = required
        .iter()
        .chain(optional)
        .map(|(name, schema)| ((*name).to_owned(), schema.clone()))
        .collect();
    let mut names: Vec<&str> = required.iter().map(|(name, _)| *name).collect();
    if let Some(tag) = tag {
        properties.insert("type".to_owned(), json!({ "const": tag }));
        names.insert(0, "type");
    }
    let mut object = json!({ "type": "object", "properties": properties, "required": names });
    if !description.is_empty() {
        object["description"] = json!(description);
    }
    object
}

fn strings<T: Serialize>(variants: &[T]) -> Value {
    let values: Vec<Value> = variants
        .iter()
        .map(|variant| serde_json::to_value(variant).unwrap_or_default())
        .collect();
    json!({ "type": "string", "enum": values })
}

fn described(mut schema: Value, description: &str) -> Value {
    schema["description"] = json!(description);
    schema
}

/// `PartOutput` as serde's kebab case writes it: `part-output`.
fn kebab(name: &str) -> String {
    name.chars()
        .enumerate()
        .flat_map(|(index, char)| {
            let dash = (index > 0 && char.is_uppercase()).then_some('-');
            dash.into_iter().chain(char.to_lowercase())
        })
        .collect()
}

fn reference(name: &str) -> Value {
    json!({ "$ref": format!("#/$defs/{name}") })
}

fn nullable(schema: Value) -> Value {
    json!({ "anyOf": [schema, { "type": "null" }] })
}

fn array(items: Value) -> Value {
    json!({ "type": "array", "items": items })
}

fn pair(first: Value, second: Value) -> Value {
    json!({ "type": "array", "prefixItems": [first, second], "minItems": 2, "maxItems": 2 })
}

fn triple(first: Value, second: Value, third: Value) -> Value {
    json!({ "type": "array", "prefixItems": [first, second, third], "minItems": 3, "maxItems": 3 })
}

fn string() -> Value {
    json!({ "type": "string" })
}

fn boolean() -> Value {
    json!({ "type": "boolean" })
}

fn number() -> Value {
    json!({ "type": "number" })
}

fn uint16() -> Value {
    json!({ "type": "integer", "minimum": 0, "maximum": u16::MAX })
}

fn int16() -> Value {
    json!({ "type": "integer", "minimum": i16::MIN, "maximum": i16::MAX })
}

fn int32() -> Value {
    json!({ "type": "integer", "minimum": i32::MIN, "maximum": i32::MAX })
}

fn uint32() -> Value {
    json!({ "type": "integer", "minimum": 0, "maximum": u32::MAX })
}

fn int64() -> Value {
    json!({ "type": "integer", "minimum": i64::MIN, "maximum": i64::MAX })
}

fn uint64() -> Value {
    json!({ "type": "integer", "minimum": 0, "maximum": u64::MAX })
}
