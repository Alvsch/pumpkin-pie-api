pub mod nbt;
pub mod plugin;

#[cfg(feature = "config")]
pub mod config;
#[cfg(feature = "mini_message")]
pub mod mini_message;

pub mod permission {
    use pumpkin_plugin_api_v0_2::permission::{Permission, PermissionChild, PermissionDefault};

    pub fn permission(
        node: impl Into<String>,
        description: impl Into<String>,
        default: PermissionDefault,
        children: impl Into<Vec<PermissionChild>>,
    ) -> Permission {
        Permission {
            node: node.into(),
            description: description.into(),
            default,
            children: children.into(),
        }
    }

    pub fn permission_child(node: impl Into<String>, value: bool) -> PermissionChild {
        PermissionChild {
            node: node.into(),
            value,
        }
    }
}

pub use pumpkin_plugin_api_v0_2;

pub use pumpkin_plugin_api_v0_2::{
    Context, Plugin, PluginMetadata, Result as PumpkinResult, register_plugin, server::Server,
};
