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
This iterates over the array and calls the function pointer (Rust lambda) as |sprite| sprites.name == name. This lambda is the argument for the position function and it just returns the sprite that matches.
.positon and .iter is where it gets where.
Iter seems to be handling the return value of position and aparently position runs the actual for loop on the lambda.

**Why use it:**

## #2
