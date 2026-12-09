# Today I Learned
This file is a record of the headaches and what I learned from them.

## #1 .iter() and .position() as an alernative to a for loop
**The code that hurt:**
```
pub fn sprite_index(&self, name: &str) -> Options<usize> {
        self.sprites.iter().position(|sprite| sprite.name == name);
    }
```

**What is does:**

**Why use it:**

## #2
