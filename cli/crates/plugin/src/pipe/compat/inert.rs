//! Rust counterpart of the TypeScript module `mcode/packages/cli-rs/crates/plugin/src/pipe/compat/inert.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { core, promises, solid } from "./romatui.gen"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns any).
pub fn inert(_name: String) {
    // const target = function () {} as unknown as { prototype: object }
    //   target.prototype = methods
    //   return new Proxy(target, {
    //     get(_, key) {
    //       if (key === "prototype") return methods
    //       if (key === Symbol.toPrimitive) return () => ""
    //       // An empty iterable (a spread of `extensionToFiletype.values()`), not a promise or a class with its own
    //       // `instanceof`.
    //       if (key === Symbol.iterator) return function* () {}
    //       if (typeof key === "symbol" || key === "then") return undefined
    //       return inert(`${name}.${key}`)
    //     },
    //     // Async stand-ins must return a promise so callers can chain them.
    //     apply() {
    //       warn(name)
    //       const called = inert(`${name}()`)
    //       return promised.has(name.slice(name.lastIndexOf(".") + 1)) ? Promise.resolve(called) : called
    //     },
    //     construct(_, __, created) {
    //       warn(name)
    //       return Object.create(created.prototype)
    //     },
    //   })
}
pub fn exports(_module: String /* "core" | "solid" */, _own: String /* Record<string */, _unknown_: String) {
    // const listed = { core, solid }[module]
    //   return {
    //     ...Object.fromEntries(listed.names.map((key) => [key, inert(key)])),
    //     ...(listed.values as Record<string, unknown>),
    //     ...own,
    //   }
}
