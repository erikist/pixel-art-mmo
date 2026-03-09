use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemType {
    Food,
    Drink,
    Tool,
    Weapon,
    Armor,
    Material,
    Resource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub name: &'static str,
    pub item_type: ItemType,
    pub nutrition: f32,
    pub hydration: f32,
    pub stack_size: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemStack {
    pub item_id: ItemId,
    pub quantity: u16,
}

// Predefined item IDs
pub mod ids {
    use super::ItemId;

    pub const WOOD: ItemId = ItemId(1);
    pub const STONE: ItemId = ItemId(2);
    pub const BERRIES: ItemId = ItemId(3);
    pub const RAW_MEAT: ItemId = ItemId(4);
    pub const COOKED_MEAT: ItemId = ItemId(5);
    pub const WOODEN_AXE: ItemId = ItemId(6);
    pub const WOODEN_PICKAXE: ItemId = ItemId(7);
    pub const HERBS: ItemId = ItemId(8);
    pub const BERRY_JAM: ItemId = ItemId(9);
    pub const STICK: ItemId = ItemId(10);
    pub const FIBER: ItemId = ItemId(11);
}

pub fn get_item(id: ItemId) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.id == id)
}

static ITEMS: &[Item] = &[
    Item {
        id: ids::WOOD,
        name: "Wood",
        item_type: ItemType::Resource,
        nutrition: 0.0,
        hydration: 0.0,
        stack_size: 50,
    },
    Item {
        id: ids::STONE,
        name: "Stone",
        item_type: ItemType::Resource,
        nutrition: 0.0,
        hydration: 0.0,
        stack_size: 50,
    },
    Item {
        id: ids::BERRIES,
        name: "Berries",
        item_type: ItemType::Food,
        nutrition: 15.0,
        hydration: 5.0,
        stack_size: 20,
    },
    Item {
        id: ids::RAW_MEAT,
        name: "Raw Meat",
        item_type: ItemType::Food,
        nutrition: 10.0,
        hydration: 0.0,
        stack_size: 10,
    },
    Item {
        id: ids::COOKED_MEAT,
        name: "Cooked Meat",
        item_type: ItemType::Food,
        nutrition: 40.0,
        hydration: 0.0,
        stack_size: 10,
    },
    Item {
        id: ids::WOODEN_AXE,
        name: "Wooden Axe",
        item_type: ItemType::Tool,
        nutrition: 0.0,
        hydration: 0.0,
        stack_size: 1,
    },
    Item {
        id: ids::WOODEN_PICKAXE,
        name: "Wooden Pickaxe",
        item_type: ItemType::Tool,
        nutrition: 0.0,
        hydration: 0.0,
        stack_size: 1,
    },
    Item {
        id: ids::HERBS,
        name: "Herbs",
        item_type: ItemType::Resource,
        nutrition: 5.0,
        hydration: 0.0,
        stack_size: 20,
    },
    Item {
        id: ids::BERRY_JAM,
        name: "Berry Jam",
        item_type: ItemType::Food,
        nutrition: 25.0,
        hydration: 3.0,
        stack_size: 10,
    },
    Item {
        id: ids::STICK,
        name: "Stick",
        item_type: ItemType::Resource,
        nutrition: 0.0,
        hydration: 0.0,
        stack_size: 50,
    },
    Item {
        id: ids::FIBER,
        name: "Fiber",
        item_type: ItemType::Resource,
        nutrition: 0.0,
        hydration: 0.0,
        stack_size: 50,
    },
];
