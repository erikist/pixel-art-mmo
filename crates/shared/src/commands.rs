use bevy_ecs::prelude::*;

use crate::items::ItemId;
use crate::recipes::RecipeId;
use crate::tiles::TilePos;

#[derive(Debug, Clone)]
pub enum Command {
    MoveTo {
        entity: Entity,
        target: TilePos,
    },
    Gather {
        entity: Entity,
        target: TilePos,
    },
    Craft {
        entity: Entity,
        recipe: RecipeId,
    },
    Cook {
        entity: Entity,
        recipe: RecipeId,
    },
    Eat {
        entity: Entity,
        item: ItemId,
    },
    Drink {
        entity: Entity,
        item: ItemId,
    },
    DrinkFromSource {
        entity: Entity,
        target: TilePos,
    },
    Attack {
        entity: Entity,
        target: Entity,
    },
    PickUp {
        entity: Entity,
        target: TilePos,
    },
    DropItem {
        entity: Entity,
        item: ItemId,
        pos: TilePos,
    },
    Rest {
        entity: Entity,
    },
}
