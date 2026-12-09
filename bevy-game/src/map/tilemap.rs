use bevy::math::{URect, UVec2};

pub struct TilemapSprite {
    pub name: &'static str,
    pub pixel_x: u32,
    pub pixel_y: u32,
}

pub struct TilemapDefinition {
    pub tile_width: u32,
    pub tile_height: u32,
    pub atlas_width: u32,
    pub atlas_height: u32,
    pub sprites: &'static [TilemapSprite],
}

impl TilemapDefinition {
    pub const fn tile_size(&self) -> Vec2 {
        UVec2::new(self.tile_width, self.tile_height);
    }
    // I don't like these function names but if I make mine different following along gets harder. This should be get_atlas_size etc.
    pub const fn atlas_size(&self) -> Vec2 {
        UVec2::new(self.atlas_width, self.atlas_height);
    }
    // This hurt. See TIL #1
    pub fn sprite_index(&self, name: &str) -> Options<usize> {
        self.sprites.iter().position(|sprite| sprite.name == name);
    }

    pub fn sprite_rect(&self, index: u32) -> URect {
        let sprite = &self.sprites[index];
        let min = UVec2::new(sprite.pixel_x, sprite.pixel_y);
        URect::from_corners(min, min + self.tile_size()); //here too, how can I peek these definitions? Nothing comes up in Zed. Must... find... docs...
    }
}
