pub mod command {
    pub use pumpkin_plugin_api_v0_2::{
        command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
        commands::CommandHandler,
    };
    // pub use pumpkin_plugin_api::server::CommandSender;
}
#[cfg(feature = "config")]
pub mod config;
pub mod nbt;
pub mod event {
    pub use pumpkin_plugin_api_v0_2::events;
    pub use pumpkin_plugin_api_v0_2::events::{Event, EventHandler, EventPriority};
}
pub mod plugin;
pub mod prelude {
    pub use crate::PumpkinResult;
}
pub mod player {
    pub use pumpkin_plugin_api_v0_2::{
        common::{GameMode, Hand},
        player::{Player, PlayerAbilities, PlayerSkin, SkinParts},
    };
}
pub mod inventory {
    pub use pumpkin_plugin_api_v0_2::{
        common::ClickType,
        gui::{Gui, ItemStack, Screen},
    };
}
pub mod text {
    pub use pumpkin_plugin_api_v0_2::{
        common::{ArgbColor, NamedColor, RgbColor},
        text::TextComponent,
    };
}
pub mod block_entity {
    pub use pumpkin_plugin_api_v0_2::block_entity::{BlockEntity, CommandBlockEntity};
}
pub mod block {
    pub use pumpkin_plugin_api_v0_2::{
        common::BlockPos,
        world::{BlockDirection, BlockFlags, BlockState},
    };
}
pub mod entity {
    pub use pumpkin_plugin_api_v0_2::{EntityType, common::EntityPose, world::Entity};
}
pub mod permission {
    pub use pumpkin_plugin_api_v0_2::permission::{
        Permission, PermissionChild, PermissionDefault, PermissionLevel,
    };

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
pub mod sound {
    pub use pumpkin_plugin_api_v0_2::world::{Sound, SoundCategory};
}
pub mod boss_bar {
    pub use pumpkin_plugin_api_v0_2::boss_bar::{
        BossBar, BossBarColor, BossBarDivision, BossBarMetadata,
    };
}
pub mod i18n {
    pub use pumpkin_plugin_api_v0_2::{
        common::Locale,
        i18n::{load_translations, translate},
    };
}
pub mod particle {
    pub use pumpkin_plugin_api_v0_2::particles::Particle;
}
pub mod scoreboard {
    pub use pumpkin_plugin_api_v0_2::scoreboard::{
        CollisionRule, DisplaySlot, NametagVisibility, RenderType, Scoreboard, TeamSettings,
    };
}
pub mod packet {
    pub use pumpkin_plugin_api_v0_2::bedrock_packets;
    pub use pumpkin_plugin_api_v0_2::java_packets;
}
pub mod server {
    pub use pumpkin_plugin_api_v0_2::server::{Difficulty, SysInfo};
}
pub mod world {
    pub use pumpkin_plugin_api_v0_2::{server::Dimension, world::World};
}
#[cfg(feature = "mini_message")]
pub mod mini_message;

pub use pumpkin_plugin_api_v0_2 as raw;

pub use pumpkin_plugin_api_v0_2::{
    Context, Plugin, PluginMetadata, Result as PumpkinResult, register_plugin, scheduler,
    server::Server,
};
