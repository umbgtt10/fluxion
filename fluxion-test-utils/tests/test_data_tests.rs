// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_test_utils::animal::Animal;
use fluxion_test_utils::person::Person;
use fluxion_test_utils::plant::Plant;
use fluxion_test_utils::test_data::TestData;

#[test]
fn test_animal_fixtures_return_their_animals() {
    // Arrange & Act
    let fixtures = [
        TestData::animal_ant(),
        TestData::animal_bird(),
        TestData::animal_cat(),
        TestData::animal_dog(),
        TestData::animal_spider(),
    ];

    // Assert
    assert_eq!(
        fixtures,
        [
            TestData::Animal(Animal {
                species: "Ant".to_string(),
                legs: 6
            }),
            TestData::Animal(Animal {
                species: "Bird".to_string(),
                legs: 2
            }),
            TestData::Animal(Animal {
                species: "Cat".to_string(),
                legs: 4
            }),
            TestData::Animal(Animal {
                species: "Dog".to_string(),
                legs: 4
            }),
            TestData::Animal(Animal {
                species: "Spider".to_string(),
                legs: 8
            }),
        ]
    );
}

#[test]
fn test_animal_species_and_legs_builds_animal() {
    // Arrange & Act
    let data = TestData::animal("Horse".to_string(), 4);

    // Assert
    assert_eq!(
        data,
        TestData::Animal(Animal {
            species: "Horse".to_string(),
            legs: 4
        })
    );
}

#[test]
fn test_person_fixtures_return_their_people() {
    // Arrange & Act
    let fixtures = [
        TestData::person_alice(),
        TestData::person_bob(),
        TestData::person_charlie(),
        TestData::person_dave(),
        TestData::person_diane(),
    ];

    // Assert
    assert_eq!(
        fixtures,
        [
            TestData::Person(Person {
                name: "Alice".to_string(),
                age: 25
            }),
            TestData::Person(Person {
                name: "Bob".to_string(),
                age: 30
            }),
            TestData::Person(Person {
                name: "Charlie".to_string(),
                age: 35
            }),
            TestData::Person(Person {
                name: "Dave".to_string(),
                age: 28
            }),
            TestData::Person(Person {
                name: "Diane".to_string(),
                age: 40
            }),
        ]
    );
}

#[test]
fn test_person_name_and_age_builds_person() {
    // Arrange & Act
    let data = TestData::person("Eve".to_string(), 33);

    // Assert
    assert_eq!(
        data,
        TestData::Person(Person {
            name: "Eve".to_string(),
            age: 33
        })
    );
}

#[test]
fn test_plant_fixtures_return_their_plants() {
    // Arrange & Act
    let fixtures = [
        TestData::plant_fern(),
        TestData::plant_oak(),
        TestData::plant_rose(),
        TestData::plant_sunflower(),
    ];

    // Assert
    assert_eq!(
        fixtures,
        [
            TestData::Plant(Plant {
                species: "Fern".to_string(),
                height: 150
            }),
            TestData::Plant(Plant {
                species: "Oak".to_string(),
                height: 1000
            }),
            TestData::Plant(Plant {
                species: "Rose".to_string(),
                height: 15
            }),
            TestData::Plant(Plant {
                species: "Sunflower".to_string(),
                height: 180
            }),
        ]
    );
}

#[test]
fn test_plant_species_and_height_builds_plant() {
    // Arrange & Act
    let data = TestData::plant("Ivy".to_string(), 300);

    // Assert
    assert_eq!(
        data,
        TestData::Plant(Plant {
            species: "Ivy".to_string(),
            height: 300
        })
    );
}
