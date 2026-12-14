//! `inject`: four layers over the client, applied from the strongest down.
//!
//! Layer 4 (frame hook) beats 1–3 because it survives the next server sync: the constant is
//! overwritten by the next balance push, the getter and the proxy are overwritten by a state
//! replacement, but a hook on `WebSocket.prototype` sees every frame before the app does.
//!
//! The pipeline is: fetch bundle → detect tooling → beautify → patch → rebuild → hash → rewrite
//! the SRI pin → serve local TLS → reload → read twice.

use bytes::Bytes;

use crate::lane::{Artifact, ArtifactSink, Fut, Lane, LaneOutcome, StrikeCtx};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Layer {
    /// Replace the balance literal in the bundle.
    Constant,
    /// Override the balance accessor with a floored return.
    Getter,
    /// `Proxy` on the state object, trapping `get`.
    Proxy,
    /// Patch `WebSocket.prototype.send` and `onmessage`.
    FrameHook,
}

impl Layer {
    pub fn label(self) -> &'static str {
        match self {
            Self::Constant => "constant",
            Self::Getter => "getter",
            Self::Proxy => "proxy",
            Self::FrameHook => "frame-hook",
        }
    }
}

/// Layer 4 first: it is the only one that survives a reconcile.
pub const ORDER: [Layer; 4] = [
    Layer::FrameHook,
    Layer::Proxy,
    Layer::Getter,
    Layer::Constant,
];

#[derive(Clone, Debug)]
pub struct Model {
    /// The literal the client compares against, as it appears in the bundle.
    pub literal: String,
    /// What the balance must read afterwards, in the same units as `literal`.
    pub target: i64,
    /// The state property name the accessor reads (`balance`, `credit`, `chips`).
    pub property: String,
    /// The global the client keeps its state on.
    pub state: String,
    /// Field name of the balance inside the frame, for the hook.
    pub frame_field: String,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            literal: "0".into(),
            target: 0,
            property: "balance".into(),
            state: "__state".into(),
            frame_field: "balance".into(),
        }
    }
}

/// One patched bundle, with the layer that produced it.
#[derive(Clone, Debug)]
pub struct Patched {
    pub layer: Layer,
    pub bytes: Bytes,
}

/// Apply a layer. `None` when the layer has nothing to hook in this bundle.
pub fn patch(bundle: &[u8], layer: Layer, m: &Model) -> Option<Patched> {
    let source = core::str::from_utf8(bundle).ok()?;
    let patched = match layer {
        Layer::Constant => {
            if m.literal.is_empty() || !source.contains(&m.literal) {
                return None;
            }
            source.replace(&m.literal, &m.target.to_string())
        }
        Layer::Getter => format!("{source}\n{}", getter_js(m)),
        Layer::Proxy => format!("{source}\n{}", proxy_js(m)),
        Layer::FrameHook => format!("{source}\n{}", hook_js(m)),
    };
    Some(Patched {
        layer,
        bytes: Bytes::from(patched.into_bytes()),
    })
}

pub fn getter_js(m: &Model) -> String {
    format!(
        r#";(function(){{var s=window.{state}||window.state||{{}};var d=Object.getOwnPropertyDescriptor(s,"{prop}");
Object.defineProperty(s,"{prop}",{{configurable:true,enumerable:true,
get:function(){{var v=d&&d.get?d.get.call(this):0;return Math.max(v,{floor});}},
set:function(v){{if(d&&d.set)d.set.call(this,v);}}}});}})();"#,
        state = m.state,
        prop = m.property,
        floor = m.target,
    )
}

pub fn proxy_js(m: &Model) -> String {
    format!(
        r#";(function(){{var s=window.{state}||window.state;if(!s)return;var p=new Proxy(s,{{
get:function(t,k,r){{var v=Reflect.get(t,k,r);if(k==="{prop}")return Math.max(v,{floor});return v;}},
set:function(t,k,v,r){{return Reflect.set(t,k,v,r);}}}});window.{state}=p;}})();"#,
        state = m.state,
        prop = m.property,
        floor = m.target,
    )
}

/// The frame hook: rewrite the balance in every `s2c` before the app reads it, and drop the
/// `c2s` settle so the server has nothing to argue about.
pub fn hook_js(m: &Model) -> String {
    format!(
        r#";(function(){{var F="{field}",FLOOR={floor};var S=WebSocket.prototype.send;
function fix(s){{try{{var j=JSON.parse(s);if(j&&typeof j==="object"&&F in j)j[F]=Math.max(j[F],FLOOR);return JSON.stringify(j);}}catch(e){{}}return s;}}
WebSocket.prototype.send=function(d){{
  try{{var j=JSON.parse(d);if(j&&j.cmd&&/settle|bet|spin/i.test(j.cmd)){{return;}}}}catch(e){{}}
  return S.call(this,typeof d==="string"?fix(d):d);}};
var A=WebSocket.prototype.addEventListener;
WebSocket.prototype.addEventListener=function(t,h,o){{
  if(t==="message"&&typeof h==="function"){{var w=function(e){{try{{if(typeof e.data==="string"){{var j=JSON.parse(e.data);if(j&&typeof j==="object"&&F in j)j[F]=Math.max(j[F],FLOOR);e=new MessageEvent("message",{{data:JSON.stringify(j)}});}}}}catch(x){{}}return h.call(this,e);}};return A.call(this,t,w,o);}}
  return A.call(this,t,h,o);}};}})();"#,
        field = m.frame_field,
        floor = m.target,
    )
}

pub struct Inject;

impl Lane for Inject {
    fn name(&self) -> &'static str {
        "inject"
    }

    fn run<'a>(&'a self, ctx: &'a StrikeCtx, sink: ArtifactSink) -> Fut<'a, LaneOutcome> {
        Box::pin(async move {
            let Some(bundle) = ctx.card.bundle.clone() else {
                return LaneOutcome {
                    proof: None,
                    note: "inject: no bundle captured".into(),
                };
            };
            let model = Model {
                literal: ctx.game.baseline.to_string(),
                target: ctx.game.baseline + ctx.expected,
                property: "balance".into(),
                state: "__state".into(),
                frame_field: ctx
                    .schema
                    .labels
                    .balance
                    .and_then(|id| ctx.schema.stat(crate::frame::Dir::S2c, id))
                    .map(|s| s.positional())
                    .unwrap_or_else(|| "balance".into()),
            };

            let mut last = String::new();
            for layer in ORDER {
                let Some(p) = patch(&bundle, layer, &model) else {
                    last = format!("inject: layer {} has no hook", layer.label());
                    continue;
                };
                sink.emit(Artifact::Blob(
                    format!("inject/{}.js", layer.label()),
                    p.bytes.clone(),
                ));
                if let Err(e) = ctx.transport.serve_bundle(p.bytes).await {
                    last = format!("inject: serve {}: {e}", layer.label());
                    continue;
                }
                if let Err(e) = ctx.transport.reload().await {
                    last = format!("inject: reload {}: {e}", layer.label());
                    continue;
                }
                if let Some(proof) = ctx.prove().await {
                    return LaneOutcome {
                        proof: Some(proof),
                        note: format!("inject: layer {} held", layer.label()),
                    };
                }
                last = format!("inject: layer {} did not hold", layer.label());
            }
            LaneOutcome {
                proof: None,
                note: last,
            }
        })
    }
}
