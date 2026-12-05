use bevy::{prelude::*, sprite::Anchor};
use bevy_procedural_tilemaps::prelude::*;

#[derive(Clone)]
pub struct SpawnableAsset {
    // & = reference same as C++
    // 'static is a lifetime annotation, just static would be a global variable
    // we use this for data which will always be there and never change, like asset names
    // I think this is borrow checker territory, it tells the compiler to hold onto the data
    // str = string slice and can only ever be a reference, it is pointing to a string
    // So, I think if I store some kind of name as a string, I can use $str as as string
    // slice to do things with that memory whilst leaving the source memory untouched.
    // If this is the case then the borrow checker is great, I can still do things with
    // the data but I retian an immutable source for the duration of the program.
    // In this case the slice is also for the duration of the program. Strange. A way around borrowing restrictions?
    sprite_name: &'static str,
    // Offset in grid coordinates (for multi-tile objects)
    grid_offset: GridDelta,
    // Offset in world coordinates/tile-space (move position within the tile)
    offset: Ved3,
    // This function will add custom components like collisions.
    // Probably useful for making tiles do special things.
    component_spawner: fn(&mut EntityCommands),
}

impl SpawnableAsset {
    pub fn new(sprite_name: &'static str) -> Self {
        Self {
            sprite_name,
            grid_offset: GridDelta::new(0, 0, 0),
            offset: Vec3::ZERO,
            components_spawner: |_| {}, //This is a function pointer which expects commands.
                                        // Inside the | and | would go the parameters of the function (EntityCommands, see above)
                                        // Underscore means ignore the parameter the empty {} is just an empty body.
                                        // In another scenario we might pass in components and do things with them.
        }
    }

    pub fn with_grid_offset(mut self, offset: GridDelta) -> Self {
        self.grid_offset = offset;
        self
    }
}
