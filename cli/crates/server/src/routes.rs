//! Rust counterpart of the TypeScript module `mcode/packages/server/src/routes.rs`.
//! The complete wire contract: every handler group's operations as data —
//! `method + path -> (op id, module)` — exactly as the protocol groups
//! define them, plus the openapi path and the matcher.

#![allow(dead_code)]

/// One operation of the merged API surface (protocol groups, `/api` base).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteEntry {
    pub method: &'static str,
    /// Path pattern with `:param` captures and `*rest` wildcards.
    pub path: &'static str,
    /// The `HttpApiGroup` operation id (e.g. `session.prompt`).
    pub handler: &'static str,
    /// The stub module under `src/handlers/` (or top-level) that implements it.
    pub module: &'static str,
    /// True when the route responds with an SSE/text-event-stream body.
    pub sse: bool,
}

pub const OPENAPI_PATH: &str = "/openapi.json";

/// The merged route table (same order as `handlers.ts` mergeAll + the
/// experimental groups). Verbatim from the protocol group files.
pub static ROUTE_TABLE: &[RouteEntry] = &[
    // ---- server.server ----
    RouteEntry {
        method: "GET",
        path: "/api/info",
        handler: "server.info",
        module: "handlers/server",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/pair",
        handler: "server.pair",
        module: "handlers/server",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/auth/connect/:code",
        handler: "server.connect",
        module: "handlers/server",
        sse: false,
    },
    // ---- server.debug ----
    RouteEntry {
        method: "GET",
        path: "/api/debug/location",
        handler: "debug.location",
        module: "handlers/debug",
        sse: false,
    },
    // ---- server.migration ----
    RouteEntry {
        method: "GET",
        path: "/api/experimental/migration/v1",
        handler: "migration.v1.status",
        module: "handlers/migration",
        sse: false,
    },
    // ---- server.location ----
    RouteEntry {
        method: "GET",
        path: "/api/location",
        handler: "location.get",
        module: "handlers/location",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/location/reload",
        handler: "location.reload",
        module: "handlers/location",
        sse: false,
    },
    // ---- server.agent ----
    RouteEntry {
        method: "GET",
        path: "/api/agent",
        handler: "agent.list",
        module: "handlers/agent",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/agent/:agentID",
        handler: "agent.get",
        module: "handlers/agent",
        sse: false,
    },
    // ---- server.plugin ----
    RouteEntry {
        method: "GET",
        path: "/api/plugin",
        handler: "plugin.list",
        module: "handlers/plugin",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/plugin/gui",
        handler: "plugin.gui",
        module: "handlers/plugin",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/plugin/check",
        handler: "plugin.check",
        module: "handlers/plugin",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/plugin/update",
        handler: "plugin.update",
        module: "handlers/plugin",
        sse: false,
    },
    // ---- server.session ----
    RouteEntry {
        method: "GET",
        path: "/api/session",
        handler: "session.list",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session",
        handler: "session.create",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/active",
        handler: "session.active",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID",
        handler: "session.get",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/session/:sessionID",
        handler: "session.remove",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/session/:sessionID",
        handler: "session.update",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/fork",
        handler: "session.fork",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/agent",
        handler: "session.switchAgent",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/model",
        handler: "session.switchModel",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/move",
        handler: "session.move",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/prompt",
        handler: "session.prompt",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/command",
        handler: "session.command",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/synthetic",
        handler: "session.synthetic",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/shell",
        handler: "session.shell",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/compact",
        handler: "session.compact",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/revert/stage",
        handler: "session.revert.stage",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/session/:sessionID/revert",
        handler: "session.revert.clear",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/revert/commit",
        handler: "session.revert.commit",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/context",
        handler: "session.context",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/diff",
        handler: "session.diff",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/inbox",
        handler: "session.inbox.list",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/session/:sessionID/inbox/:inboxID",
        handler: "session.inbox.cancel",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/session/:sessionID/inbox/:inboxID",
        handler: "session.inbox.update",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/generate",
        handler: "session.generate",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/interrupt",
        handler: "session.interrupt",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/background",
        handler: "session.background",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/message/:messageID",
        handler: "session.message.get",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/form",
        handler: "session.form.list",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/form",
        handler: "session.form.create",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/form/:formID",
        handler: "session.form.get",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/form/:formID/reply",
        handler: "session.form.reply",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/session/:sessionID/form/:formID",
        handler: "session.form.cancel",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "PUT",
        path: "/api/session/:sessionID/environment",
        handler: "session.environment",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/session/:sessionID/view",
        handler: "session.view",
        module: "handlers/session",
        sse: false,
    },
    // experimental session ops
    RouteEntry {
        method: "GET",
        path: "/api/experimental/session/stats",
        handler: "experimental.session.stats",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/session/import",
        handler: "experimental.session.import",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/session/:sessionID/export",
        handler: "experimental.session.export",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/session/:sessionID/skill",
        handler: "experimental.session.skill",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/session/:sessionID/wait",
        handler: "experimental.session.wait",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/session/:sessionID/instructions/entry",
        handler: "experimental.session.instructions.entry.list",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "PUT",
        path: "/api/experimental/session/:sessionID/instructions/entry",
        handler: "experimental.session.instructions.entry.put",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/session/:sessionID/instructions/entry/:entryID",
        handler: "experimental.session.instructions.entry.remove",
        module: "handlers/session",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/session/:sessionID/log",
        handler: "experimental.session.log",
        module: "handlers/session",
        sse: true,
    },
    // ---- server.message ----
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/message",
        handler: "session.message.list",
        module: "handlers/message",
        sse: false,
    },
    // ---- server.model ----
    RouteEntry {
        method: "GET",
        path: "/api/model",
        handler: "model.list",
        module: "handlers/model",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/model/default",
        handler: "model.default",
        module: "handlers/model",
        sse: false,
    },
    // ---- server.generate ----
    RouteEntry {
        method: "POST",
        path: "/api/experimental/generate/text",
        handler: "generate.text",
        module: "handlers/generate",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/generate",
        handler: "generate.textLegacy",
        module: "handlers/generate",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/generate/image",
        handler: "generate.image",
        module: "handlers/generate",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/generate/video",
        handler: "generate.video.create",
        module: "handlers/generate",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/generate/video/:id",
        handler: "generate.video.get",
        module: "handlers/generate",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/generate/decisions",
        handler: "generate.decisions",
        module: "handlers/generate",
        sse: false,
    },
    // ---- server.voice ----
    RouteEntry {
        method: "GET",
        path: "/api/experimental/voice/models",
        handler: "voice.models",
        module: "handlers/voice",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/voice/session",
        handler: "voice.session",
        module: "handlers/voice",
        sse: false,
    },
    // ---- server.experimental.usage ----
    RouteEntry {
        method: "GET",
        path: "/api/experimental/usage/limits",
        handler: "experimental.usage.limits",
        module: "handlers/usage",
        sse: false,
    },
    // ---- server.permission ----
    RouteEntry {
        method: "GET",
        path: "/api/session/:sessionID/permission",
        handler: "session.permission.list",
        module: "handlers/permission",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/permission/request",
        handler: "permission.request.list",
        module: "handlers/permission",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/permission/saved",
        handler: "permission.saved.list",
        module: "handlers/permission",
        sse: false,
    },
    // ---- server.provider ----
    RouteEntry {
        method: "GET",
        path: "/api/provider",
        handler: "provider.list",
        module: "handlers/provider",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/provider/:providerID",
        handler: "provider.get",
        module: "handlers/provider",
        sse: false,
    },
    // ---- server.integration ----
    RouteEntry {
        method: "GET",
        path: "/api/integration",
        handler: "integration.list",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/integration/:integrationID",
        handler: "integration.get",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/integration/wellknown",
        handler: "integration.wellknown.add",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/integration/:integrationID/connect/key",
        handler: "integration.connect.key",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/credential/:credentialID",
        handler: "integration.credential.remove",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/integration/:integrationID/connect/external",
        handler: "integration.connect.external",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/integration/:integrationID/connect/command",
        handler: "integration.connect.command",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/integration/:integrationID/connect/oauth",
        handler: "integration.connect.oauth",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/integration/:integrationID/connect/oauth/:methodID",
        handler: "integration.connect.oauth.status",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/integration/:integrationID/connect/oauth/:methodID/complete",
        handler: "integration.connect.oauth.complete",
        module: "handlers/integration",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/integration/:integrationID/connect/oauth/:methodID",
        handler: "integration.connect.oauth.cancel",
        module: "handlers/integration",
        sse: false,
    },
    // ---- server.websearch ----
    RouteEntry {
        method: "GET",
        path: "/api/websearch/provider",
        handler: "websearch.providers",
        module: "handlers/websearch",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/websearch",
        handler: "websearch.query",
        module: "handlers/websearch",
        sse: false,
    },
    // ---- server.flag ----
    RouteEntry {
        method: "GET",
        path: "/api/experimental/flag",
        handler: "experimental.flag.get",
        module: "handlers/flag",
        sse: false,
    },
    // ---- server.mcp ----
    RouteEntry {
        method: "GET",
        path: "/api/mcp",
        handler: "mcp.list",
        module: "handlers/mcp",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/mcp/:server",
        handler: "mcp.add",
        module: "handlers/mcp",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/mcp/:server",
        handler: "mcp.remove",
        module: "handlers/mcp",
        sse: false,
    },
    // ---- server.experimental mcp (the connect/disconnect surface the dialogs use) ----
    RouteEntry {
        method: "PUT",
        path: "/api/experimental/mcp/:server",
        handler: "experimental.mcp.add",
        module: "handlers/mcp",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/mcp/:server",
        handler: "experimental.mcp.remove",
        module: "handlers/mcp",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/mcp/:server/connect",
        handler: "experimental.mcp.connect",
        module: "handlers/mcp",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/mcp/:server/disconnect",
        handler: "experimental.mcp.disconnect",
        module: "handlers/mcp",
        sse: false,
    },
    // ---- server.project ----
    RouteEntry {
        method: "GET",
        path: "/api/project",
        handler: "project.list",
        module: "handlers/project",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/project/:projectID",
        handler: "project.update",
        module: "handlers/project",
        sse: false,
    },
    // ---- server.form ----
    RouteEntry {
        method: "GET",
        path: "/api/form",
        handler: "form.list",
        module: "handlers/form",
        sse: false,
    },
    // ---- server.fs ----
    RouteEntry {
        method: "GET",
        path: "/api/fs/read/*path",
        handler: "fs.read",
        module: "handlers/fs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/fs/list",
        handler: "fs.list",
        module: "handlers/fs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/fs/find",
        handler: "fs.find",
        module: "handlers/fs",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/fs/write",
        handler: "fs.write",
        module: "handlers/fs",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/fs/watch",
        handler: "fs.watch",
        module: "handlers/fs",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/fs/watch",
        handler: "fs.unwatch",
        module: "handlers/fs",
        sse: false,
    },
    // ---- server.command ----
    RouteEntry {
        method: "GET",
        path: "/api/command",
        handler: "command.list",
        module: "handlers/command",
        sse: false,
    },
    // ---- server.skill ----
    RouteEntry {
        method: "GET",
        path: "/api/skill",
        handler: "skill.list",
        module: "handlers/skill",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/skill/:skillID/file/*path",
        handler: "skill.file",
        module: "handlers/skill",
        sse: false,
    },
    // ---- server.rpc ----
    RouteEntry {
        method: "POST",
        path: "/api/rpc/:rpcID/:method",
        handler: "rpc.call",
        module: "handlers/rpc",
        sse: false,
    },
    // ---- server.event ----
    RouteEntry {
        method: "GET",
        path: "/api/event",
        handler: "event.subscribe",
        module: "handlers/event",
        sse: true,
    },
    // ---- server.experimental (blob/media/job/artifact/automation/push/space) ----
    RouteEntry {
        method: "GET",
        path: "/api/experimental/media/:hash",
        handler: "media.get",
        module: "handlers/media",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/blob",
        handler: "blob.list",
        module: "handlers/blob",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/blob",
        handler: "blob.create",
        module: "handlers/blob",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/blob/:blobID",
        handler: "blob.get",
        module: "handlers/blob",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/blob/:blobID/content",
        handler: "blob.content",
        module: "handlers/blob",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/experimental/blob/:blobID",
        handler: "blob.update",
        module: "handlers/blob",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/blob/:blobID",
        handler: "blob.remove",
        module: "handlers/blob",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/job",
        handler: "job.list",
        module: "handlers/job",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/job/:id/cancel",
        handler: "job.cancel",
        module: "handlers/job",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/artifacts/providers",
        handler: "artifacts.providers",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/artifacts",
        handler: "artifacts.list",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/artifacts",
        handler: "artifacts.create",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/artifacts/:artifactID",
        handler: "artifacts.get",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/experimental/artifacts/:artifactID",
        handler: "artifacts.update",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/artifacts/:artifactID",
        handler: "artifacts.remove",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/artifacts/:artifactID/view",
        handler: "artifacts.view",
        module: "handlers/artifact",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/automation",
        handler: "automation.create",
        module: "handlers/automation",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/automation",
        handler: "automation.list",
        module: "handlers/automation",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/automation/:automationID",
        handler: "automation.get",
        module: "handlers/automation",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/automation/:automationID/pause",
        handler: "automation.pause",
        module: "handlers/automation",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/automation/:automationID/resume",
        handler: "automation.resume",
        module: "handlers/automation",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/automation/:automationID",
        handler: "automation.delete",
        module: "handlers/automation",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/push",
        handler: "push.get",
        module: "handlers/push",
        sse: false,
    },
    RouteEntry {
        method: "PUT",
        path: "/api/experimental/push/device/:deviceID",
        handler: "push.device.register",
        module: "handlers/push",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/experimental/push/device/:deviceID",
        handler: "push.device.update",
        module: "handlers/push",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/experimental/push/device/:deviceID",
        handler: "push.device.remove",
        module: "handlers/push",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/space",
        handler: "space.write",
        module: "handlers/space",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/space/sync",
        handler: "space.sync",
        module: "handlers/space",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/space/subscribe",
        handler: "space.subscribe",
        module: "handlers/space",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/space/unsubscribe",
        handler: "space.unsubscribe",
        module: "handlers/space",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/experimental/space/reset",
        handler: "space.reset",
        module: "handlers/space",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/machine/link",
        handler: "machine.link",
        module: "handlers/machine",
        sse: false,
    },
    // ---- server.shell ----
    RouteEntry {
        method: "GET",
        path: "/api/shell",
        handler: "shell.list",
        module: "handlers/shell",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/shell",
        handler: "shell.create",
        module: "handlers/shell",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/shell/:id",
        handler: "shell.get",
        module: "handlers/shell",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/shell/:id/output",
        handler: "shell.output",
        module: "handlers/shell",
        sse: false,
    },
    // ---- server.reference ----
    RouteEntry {
        method: "GET",
        path: "/api/reference",
        handler: "reference.list",
        module: "handlers/reference",
        sse: false,
    },
    // ---- server.worktree ----
    RouteEntry {
        method: "GET",
        path: "/api/worktree",
        handler: "worktree.list",
        module: "handlers/worktree",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/worktree",
        handler: "worktree.create",
        module: "handlers/worktree",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/worktree",
        handler: "worktree.remove",
        module: "handlers/worktree",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/worktree/refresh",
        handler: "worktree.refresh",
        module: "handlers/worktree",
        sse: false,
    },
    // ---- server.vcs ----
    RouteEntry {
        method: "POST",
        path: "/api/vcs/init",
        handler: "vcs.init",
        module: "handlers/vcs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/vcs",
        handler: "vcs.get",
        module: "handlers/vcs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/vcs/base",
        handler: "vcs.base",
        module: "handlers/vcs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/vcs/status",
        handler: "vcs.status",
        module: "handlers/vcs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/vcs/branch",
        handler: "vcs.branch.list",
        module: "handlers/vcs",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/vcs/diff",
        handler: "vcs.diff",
        module: "handlers/vcs",
        sse: false,
    },
    // ---- server.config ----
    RouteEntry {
        method: "GET",
        path: "/api/config",
        handler: "config.get",
        module: "handlers/config",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/config/shell",
        handler: "config.shells",
        module: "handlers/config",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/experimental/config",
        handler: "experimental.config.update",
        module: "handlers/config",
        sse: false,
    },
    // ---- server.pty / persistent-pty / pty-socket (typed 501 group) ----
    RouteEntry {
        method: "GET",
        path: "/api/pty",
        handler: "pty.list",
        module: "handlers/pty",
        sse: false,
    },
    RouteEntry {
        method: "POST",
        path: "/api/pty",
        handler: "pty.create",
        module: "handlers/pty",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/pty/:ptyID",
        handler: "pty.get",
        module: "handlers/pty",
        sse: false,
    },
    RouteEntry {
        method: "PATCH",
        path: "/api/pty/:ptyID",
        handler: "pty.update",
        module: "handlers/pty",
        sse: false,
    },
    RouteEntry {
        method: "DELETE",
        path: "/api/pty/:ptyID",
        handler: "pty.remove",
        module: "handlers/pty",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/persistent-pty/:ptyID",
        handler: "persistentPty.get",
        module: "handlers/persistent-pty",
        sse: false,
    },
    RouteEntry {
        method: "GET",
        path: "/api/experimental/persistent-pty/:ptyID/output",
        handler: "persistentPty.output",
        module: "handlers/persistent-pty",
        sse: false,
    },
    // ---- experimental browser tunnel (ws upgrade; typed 501) ----
    RouteEntry {
        method: "GET",
        path: "/api/experimental/browser/tunnel",
        handler: "browser.tunnel",
        module: "handlers/experimental/browser-tunnel",
        sse: false,
    },
];

/// `createRoutes(...)`: the API layer shape — full table, openapi path,
/// param-length guard, first-run migration flag.
pub struct RoutesBuilder {
    pub openapi_path: &'static str,
    pub routes: Vec<RouteEntry>,
    /// Router config from the original: MCP server names are path parameters
    /// and clients name servers longer than find-my-way's default 100 chars.
    pub max_param_length: usize,
    pub v1_migration: bool,
}

pub fn create_routes() -> RoutesBuilder {
    RoutesBuilder {
        openapi_path: OPENAPI_PATH,
        routes: ROUTE_TABLE.to_vec(),
        max_param_length: 512,
        v1_migration: true,
    }
}

/// Match `(method, path)` against the table. Returns the entry plus the
/// captured path params. Path param values longer than `max_param_length`
/// are rejected (the router guard).
pub fn find<'a>(
    routes: &'a [RouteEntry],
    method: &str,
    path: &str,
    max_param_length: usize,
) -> Option<(&'a RouteEntry, Vec<(String, String)>)> {
    let segs = crate::httpd::segments(path);
    let method_u = method.to_ascii_uppercase();
    for entry in routes {
        if entry.method != method_u {
            continue;
        }
        let pattern: Vec<&str> = entry.path.split('/').filter(|s| !s.is_empty()).collect();
        if let Some(params) = crate::httpd::match_route(&pattern, &segs) {
            if params.iter().any(|(_, v)| v.len() > max_param_length) {
                return None;
            }
            return Some((entry, params));
        }
    }
    None
}
