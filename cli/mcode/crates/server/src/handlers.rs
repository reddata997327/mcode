//! Rust counterpart of the TypeScript module `mcode/packages/server/src/handlers.rs`.
//! The merged handler registry: every group that participates in the
//! `Layer.mergeAll(...)`, with its `HttpApiBuilder.group` tag and module path.

#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerGroup {
    /// Exported constant name (e.g. `SessionHandler`).
    pub name: &'static str,
    /// effect `HttpApiBuilder.group(Api, "<group>", ...)` tag of the group.
    pub group: &'static str,
    /// Module path inside `server/src/handlers/`.
    pub module: &'static str,
}

pub const SERVER_HANDLER: HandlerGroup = HandlerGroup {
    name: "ServerHandler",
    group: "server.server",
    module: "handlers/server",
};
pub const DEBUG_HANDLER: HandlerGroup = HandlerGroup {
    name: "DebugHandler",
    group: "server.debug",
    module: "handlers/debug",
};
pub const MIGRATION_HANDLER: HandlerGroup = HandlerGroup {
    name: "MigrationHandler",
    group: "server.migration",
    module: "handlers/migration",
};
pub const LOCATION_HANDLER: HandlerGroup = HandlerGroup {
    name: "LocationHandler",
    group: "server.location",
    module: "handlers/location",
};
pub const AGENT_HANDLER: HandlerGroup = HandlerGroup {
    name: "AgentHandler",
    group: "server.agent",
    module: "handlers/agent",
};
pub const PLUGIN_HANDLER: HandlerGroup = HandlerGroup {
    name: "PluginHandler",
    group: "server.plugin",
    module: "handlers/plugin",
};
pub const SESSION_HANDLER: HandlerGroup = HandlerGroup {
    name: "SessionHandler",
    group: "server.session",
    module: "handlers/session",
};
pub const MESSAGE_HANDLER: HandlerGroup = HandlerGroup {
    name: "MessageHandler",
    group: "server.message",
    module: "handlers/message",
};
pub const MODEL_HANDLER: HandlerGroup = HandlerGroup {
    name: "ModelHandler",
    group: "server.model",
    module: "handlers/model",
};
pub const GENERATE_HANDLER: HandlerGroup = HandlerGroup {
    name: "GenerateHandler",
    group: "server.generate",
    module: "handlers/generate",
};
pub const VOICE_HANDLER: HandlerGroup = HandlerGroup {
    name: "VoiceHandler",
    group: "server.voice",
    module: "handlers/voice",
};
pub const PROVIDER_HANDLER: HandlerGroup = HandlerGroup {
    name: "ProviderHandler",
    group: "server.provider",
    module: "handlers/provider",
};
pub const INTEGRATION_HANDLER: HandlerGroup = HandlerGroup {
    name: "IntegrationHandler",
    group: "server.integration",
    module: "handlers/integration",
};
pub const WEBSEARCH_HANDLER: HandlerGroup = HandlerGroup {
    name: "WebSearchHandler",
    group: "server.websearch",
    module: "handlers/websearch",
};
pub const FLAG_HANDLER: HandlerGroup = HandlerGroup {
    name: "FlagHandler",
    group: "server.flag",
    module: "handlers/flag",
};
pub const MCP_HANDLER: HandlerGroup = HandlerGroup {
    name: "McpHandler",
    group: "server.mcp",
    module: "handlers/mcp",
};
pub const PROJECT_HANDLER: HandlerGroup = HandlerGroup {
    name: "ProjectHandler",
    group: "server.project",
    module: "handlers/project",
};
pub const FORM_HANDLER: HandlerGroup = HandlerGroup {
    name: "FormHandler",
    group: "server.form",
    module: "handlers/form",
};
pub const FILE_SYSTEM_HANDLER: HandlerGroup = HandlerGroup {
    name: "FileSystemHandler",
    group: "server.fs",
    module: "handlers/fs",
};
pub const COMMAND_HANDLER: HandlerGroup = HandlerGroup {
    name: "CommandHandler",
    group: "server.command",
    module: "handlers/command",
};
pub const SKILL_HANDLER: HandlerGroup = HandlerGroup {
    name: "SkillHandler",
    group: "server.skill",
    module: "handlers/skill",
};
pub const RPC_HANDLER: HandlerGroup = HandlerGroup {
    name: "RpcHandler",
    group: "server.rpc",
    module: "handlers/rpc",
};
pub const EVENT_HANDLER: HandlerGroup = HandlerGroup {
    name: "EventHandler",
    group: "server.event",
    module: "handlers/event",
};
pub const PTY_HANDLER: HandlerGroup = HandlerGroup {
    name: "PtyHandler",
    group: "server.pty",
    module: "handlers/pty",
};
pub const PERSISTENT_PTY_HANDLER: HandlerGroup = HandlerGroup {
    name: "PersistentPtyHandler",
    group: "server.persistent-pty",
    module: "handlers/persistent-pty",
};
pub const SHELL_HANDLER: HandlerGroup = HandlerGroup {
    name: "ShellHandler",
    group: "server.shell",
    module: "handlers/shell",
};
pub const REFERENCE_HANDLER: HandlerGroup = HandlerGroup {
    name: "ReferenceHandler",
    group: "server.reference",
    module: "handlers/reference",
};
pub const WORKTREE_HANDLER: HandlerGroup = HandlerGroup {
    name: "WorktreeHandler",
    group: "server.worktree",
    module: "handlers/worktree",
};
pub const VCS_HANDLER: HandlerGroup = HandlerGroup {
    name: "VcsHandler",
    group: "server.vcs",
    module: "handlers/vcs",
};
pub const CONFIG_HANDLER: HandlerGroup = HandlerGroup {
    name: "ConfigHandler",
    group: "server.config",
    module: "handlers/config",
};

/// `handlers = Layer.mergeAll(...)` in the original, in the same order.
pub static HANDLERS: &[HandlerGroup] = &[
    SERVER_HANDLER,
    DEBUG_HANDLER,
    MIGRATION_HANDLER,
    LOCATION_HANDLER,
    AGENT_HANDLER,
    PLUGIN_HANDLER,
    SESSION_HANDLER,
    MESSAGE_HANDLER,
    MODEL_HANDLER,
    GENERATE_HANDLER,
    VOICE_HANDLER,
    PROVIDER_HANDLER,
    INTEGRATION_HANDLER,
    WEBSEARCH_HANDLER,
    FLAG_HANDLER,
    MCP_HANDLER,
    PROJECT_HANDLER,
    FORM_HANDLER,
    FILE_SYSTEM_HANDLER,
    COMMAND_HANDLER,
    SKILL_HANDLER,
    RPC_HANDLER,
    EVENT_HANDLER,
    PTY_HANDLER,
    PERSISTENT_PTY_HANDLER,
    SHELL_HANDLER,
    REFERENCE_HANDLER,
    WORKTREE_HANDLER,
    VCS_HANDLER,
    CONFIG_HANDLER,
];

/// Merging all handler layers into one registry, as `Layer.mergeAll` does.
pub fn merge_all() -> Vec<&'static HandlerGroup> {
    HANDLERS.iter().collect()
}

/// The `server.experimental` routes are implemented across the artifact /
/// automation / blob / job / machine / media / migration / push / space /
/// persistent-pty modules and served by the same router.
pub fn experimental_group_note() -> &'static str {
    "experimental endpoints live in their own modules under handlers/"
}

/// `EventHandler.pipe(Layer.provide(EventFeed.layer(SpaceStore.extension)))`:
/// the event group is wired to the event feed attached to the space store.
pub fn event_handler_provides_event_feed() -> bool {
    true
}
