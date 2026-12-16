// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use crate::{animal::Animal, person::Person, plant::Plant};
use core::fmt::{self, Display};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TestData {
    Person(Person),
    Animal(Animal),
    Plant(Plant),
}

impl TestData {
    #[must_use]
    pub fn animal_ant() -> Self {
        Self::Animal(Animal {
            species: "Ant".to_string(),
            legs: 6,
        })
    }

    #[must_use]
    pub fn animal_bird() -> Self {
        Self::Animal(Animal {
            species: "Bird".to_string(),
            legs: 2,
        })
    }

    #[must_use]
    pub fn animal_cat() -> Self {
        Self::Animal(Animal {
            species: "Cat".to_string(),
            legs: 4,
        })
    }

    #[must_use]
    pub fn animal_dog() -> Self {
        Self::Animal(Animal {
            species: "Dog".to_string(),
            legs: 4,
        })
    }

    #[must_use]
    pub fn animal_spider() -> Self {
        Self::Animal(Animal {
            species: "Spider".to_string(),
            legs: 8,
        })
    }

    #[must_use]
    pub fn person_alice() -> Self {
        Self::Person(Person {
            name: "Alice".to_string(),
            age: 25,
        })
    }

    #[must_use]
    pub fn person_bob() -> Self {
        Self::Person(Person {
            name: "Bob".to_string(),
            age: 30,
        })
    }

    #[must_use]
    pub fn person_charlie() -> Self {
        Self::Person(Person {
            name: "Charlie".to_string(),
            age: 35,
        })
    }

    #[must_use]
    pub fn person_dave() -> Self {
        Self::Person(Person {
            name: "Dave".to_string(),
            age: 28,
        })
    }

    #[must_use]
    pub fn person_diane() -> Self {
        Self::Person(Person {
            name: "Diane".to_string(),
            age: 40,
        })
    }

    #[must_use]
    pub fn plant_fern() -> Self {
        Self::Plant(Plant {
            species: "Fern".to_string(),
            height: 150,
        })
    }

    #[must_use]
    pub fn plant_oak() -> Self {
        Self::Plant(Plant {
            species: "Oak".to_string(),
            height: 1000,
        })
    }

    #[must_use]
    pub fn plant_rose() -> Self {
        Self::Plant(Plant {
            species: "Rose".to_string(),
            height: 15,
        })
    }

    #[must_use]
    pub fn plant_sunflower() -> Self {
        Self::Plant(Plant {
            species: "Sunflower".to_string(),
            height: 180,
        })
    }

    #[must_use]
    pub const fn animal(name: String, legs: u32) -> Self {
        Self::Animal(Animal {
            species: name,
            legs,
        })
    }

    #[must_use]
    pub const fn person(name: String, age: u32) -> Self {
        Self::Person(Person { name, age })
    }

    #[must_use]
    pub const fn plant(name: String, height: u32) -> Self {
        Self::Plant(Plant {
            species: name,
            height,
        })
    }
}

impl Display for TestData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Person(p) => write!(f, "{p}"),
            Self::Animal(a) => write!(f, "{a}"),
            Self::Plant(p) => write!(f, "{p}"),
        }
    }
}
