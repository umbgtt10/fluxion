// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use fluxion_test_utils::animal::Animal;
use fluxion_test_utils::person::Person;
use fluxion_test_utils::plant::Plant;
use fluxion_test_utils::test_data::{
    animal, animal_ant, animal_bird, animal_cat, animal_dog, animal_spider, person, person_alice,
    person_bob, person_charlie, person_dave, person_diane, plant, plant_fern, plant_oak,
    plant_rose, plant_sunflower, TestData,
};

#[test]
fn test_animal_fixtures_return_their_animals() {
    // Arrange & Act
    let fixtures = [
        animal_ant(),
        animal_bird(),
        animal_cat(),
        animal_dog(),
        animal_spider(),
    ];

    // Assert
    assert_eq!(
        fixtures,
        [
            TestData::Animal(Animal::new("Ant".to_string(), 6)),
            TestData::Animal(Animal::new("Bird".to_string(), 2)),
            TestData::Animal(Animal::new("Cat".to_string(), 4)),
            TestData::Animal(Animal::new("Dog".to_string(), 4)),
            TestData::Animal(Animal::new("Spider".to_string(), 8)),
        ]
    );
}

#[test]
fn test_animal_species_and_legs_builds_animal() {
    // Arrange & Act
    let data = animal("Horse".to_string(), 4);

    // Assert
    assert_eq!(data, TestData::Animal(Animal::new("Horse".to_string(), 4)));
}

#[test]
fn test_person_fixtures_return_their_people() {
    // Arrange & Act
    let fixtures = [
        person_alice(),
        person_bob(),
        person_charlie(),
        person_dave(),
        person_diane(),
    ];

    // Assert
    assert_eq!(
        fixtures,
        [
            TestData::Person(Person::new("Alice".to_string(), 25)),
            TestData::Person(Person::new("Bob".to_string(), 30)),
            TestData::Person(Person::new("Charlie".to_string(), 35)),
            TestData::Person(Person::new("Dave".to_string(), 28)),
            TestData::Person(Person::new("Diane".to_string(), 40)),
        ]
    );
}

#[test]
fn test_person_name_and_age_builds_person() {
    // Arrange & Act
    let data = person("Eve".to_string(), 33);

    // Assert
    assert_eq!(data, TestData::Person(Person::new("Eve".to_string(), 33)));
}

#[test]
fn test_plant_fixtures_return_their_plants() {
    // Arrange & Act
    let fixtures = [plant_fern(), plant_oak(), plant_rose(), plant_sunflower()];

    // Assert
    assert_eq!(
        fixtures,
        [
            TestData::Plant(Plant::new("Fern".to_string(), 150)),
            TestData::Plant(Plant::new("Oak".to_string(), 1000)),
            TestData::Plant(Plant::new("Rose".to_string(), 15)),
            TestData::Plant(Plant::new("Sunflower".to_string(), 180)),
        ]
    );
}

#[test]
fn test_plant_species_and_height_builds_plant() {
    // Arrange & Act
    let data = plant("Ivy".to_string(), 300);

    // Assert
    assert_eq!(data, TestData::Plant(Plant::new("Ivy".to_string(), 300)));
}
