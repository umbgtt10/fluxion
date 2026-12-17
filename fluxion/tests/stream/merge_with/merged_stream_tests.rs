// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;
use fluxion_core::fluxion_error::FluxionError;
use fluxion_core::fluxion_subject::FluxionSubject;
use fluxion_core::has_timestamp::HasTimestamp;
use fluxion_core::into_stream::IntoStream;
use fluxion_core::stream_item::StreamItem;
use fluxion_core::timestamped::Timestamped;
use fluxion_rx::stream::filter_ordered::filter_ordered_ext::FilterOrderedExt;
use fluxion_rx::stream::map_ordered::map_ordered_ext::MapOrderedExt;
use fluxion_rx::stream::merge_with::merged_stream::MergedStream;
use fluxion_test_utils::animal::Animal;
use fluxion_test_utils::helpers::{test_channel, test_channel_with_errors, unwrap_value};
use fluxion_test_utils::person::Person;
use fluxion_test_utils::plant::Plant;
use fluxion_test_utils::sequenced::Sequenced;
use fluxion_test_utils::test_data::TestData;
use fluxion_test_utils::test_stream_ext::TestStreamExt;
use futures::{select, FutureExt, StreamExt};
use std::time::Duration;
use tokio::spawn;
use tokio::time::sleep;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Repository {
    pub last_animal: Option<Animal>,
    pub last_person: Option<Person>,
    pub last_plant: Option<Plant>,

    pub animal_species: Option<String>,
    pub animal_legs: Option<u32>,
    pub person_name: Option<String>,
    pub person_age: Option<u32>,
    pub plant_species: Option<String>,
    pub plant_height: Option<u32>,
}

impl Repository {
    pub fn new() -> Self {
        Self {
            last_animal: None,
            last_person: None,
            last_plant: None,
            animal_species: None,
            animal_legs: None,
            person_name: None,
            person_age: None,
            plant_species: None,
            plant_height: None,
        }
    }

    pub fn update_with_animal(&mut self, animal: Animal) {
        self.last_animal = Some(animal.clone());
        self.animal_species = Some(animal.species);
        self.animal_legs = Some(animal.legs);
    }

    pub fn update_with_person(&mut self, person: Person) {
        self.last_person = Some(person.clone());
        self.person_name = Some(person.name);
        self.person_age = Some(person.age);
    }

    pub fn update_with_plant(&mut self, plant: Plant) {
        self.last_plant = Some(plant.clone());
        self.plant_species = Some(plant.species);
        self.plant_height = Some(plant.height);
    }

    pub fn from_animal(&mut self, animal: Animal) -> Self {
        self.update_with_animal(animal);
        Self {
            last_animal: self.last_animal.clone(),
            last_person: self.last_person.clone(),
            last_plant: self.last_plant.clone(),
            animal_species: self.animal_species.clone(),
            animal_legs: self.animal_legs,
            person_name: self.person_name.clone(),
            person_age: self.person_age,
            plant_species: self.plant_species.clone(),
            plant_height: self.plant_height,
        }
    }

    pub fn from_person(&mut self, person: Person) -> Self {
        self.update_with_person(person);
        Self {
            last_animal: self.last_animal.clone(),
            last_person: self.last_person.clone(),
            last_plant: self.last_plant.clone(),
            animal_species: self.animal_species.clone(),
            animal_legs: self.animal_legs,
            person_name: self.person_name.clone(),
            person_age: self.person_age,
            plant_species: self.plant_species.clone(),
            plant_height: self.plant_height,
        }
    }

    pub fn from_plant(&mut self, plant: Plant) -> Self {
        self.update_with_plant(plant);
        Self {
            last_animal: self.last_animal.clone(),
            last_person: self.last_person.clone(),
            last_plant: self.last_plant.clone(),
            animal_species: self.animal_species.clone(),
            animal_legs: self.animal_legs,
            person_name: self.person_name.clone(),
            person_age: self.person_age,
            plant_species: self.plant_species.clone(),
            plant_height: self.plant_height,
        }
    }

    pub fn from_testdata(&mut self, data: TestData) -> Self {
        match data {
            TestData::Person(p) => self.from_person(p),
            TestData::Animal(a) => self.from_animal(a),
            TestData::Plant(pl) => self.from_plant(pl),
        }
    }

    pub fn from_testdata_timestamped(&mut self, ts: Sequenced<TestData>) -> Sequenced<Self> {
        let seq = ts.timestamp();
        let out = self.from_testdata(ts.into_inner());
        Sequenced::with_timestamp(out, seq)
    }
}

#[tokio::test]
async fn merge_with_function_keeps_its_captures_across_values() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<u32>>();
    let mut calls = 0_u32;
    let mut merged = MergedStream::seed::<Sequenced<u32>>(()).merge_with(
        stream,
        move |_value: u32, _state: &mut ()| {
            calls += 1;
            calls
        },
    );
    tx.unbounded_send(Sequenced::with_timestamp(10, 1))?;
    let first = merged.unwrap_next(500).await;

    // Act
    tx.unbounded_send(Sequenced::with_timestamp(20, 2))?;
    let second = merged.unwrap_next(500).await;

    // Assert
    assert_eq!(first.into_inner(), 1);
    assert_eq!(second.into_inner(), 2);

    Ok(())
}

#[tokio::test]
async fn merge_with_values_ready_together_update_state_in_timestamp_order() -> Result<()> {
    // Arrange
    let (first_tx, first_stream) = test_channel::<Sequenced<u32>>();
    let (second_tx, second_stream) = test_channel::<Sequenced<u32>>();
    first_tx.unbounded_send(Sequenced::with_timestamp(5, 5))?;
    second_tx.unbounded_send(Sequenced::with_timestamp(3, 3))?;
    let mut merged = MergedStream::seed::<Sequenced<Vec<u32>>>(Vec::new())
        .merge_with(first_stream, |value: u32, seen: &mut Vec<u32>| {
            seen.push(value);
            seen.clone()
        })
        .merge_with(second_stream, |value: u32, seen: &mut Vec<u32>| {
            seen.push(value);
            seen.clone()
        });

    // Act
    let first = merged.unwrap_next(500).await;
    let second = merged.unwrap_next(500).await;

    // Assert
    assert_eq!(first.into_inner(), vec![3]);
    assert_eq!(second.into_inner(), vec![3, 5]);

    Ok(())
}

#[tokio::test]
async fn subject_merge_with_stateful_height_bonus() -> Result<()> {
    // Arrange
    // Merge a subject-driven plant stream with a secondary subject to apply a running height bonus.
    let plants: FluxionSubject<Sequenced<TestData>> = FluxionSubject::new();
    let bonuses: FluxionSubject<Sequenced<u32>> = FluxionSubject::new();

    let mut merged = MergedStream::seed::<Sequenced<TestData>>(0u32)
        // Apply bonuses first so state is updated before plants are processed
        .merge_with(bonuses.subscribe().unwrap(), |bonus, state| {
            *state = bonus;
            TestData::Plant(Plant {
                species: "BonusMarker".to_string(),
                height: *state,
            })
        })
        .merge_with(plants.subscribe().unwrap(), |plant, bonus| match plant {
            TestData::Plant(mut p) => {
                p.height += *bonus;
                TestData::Plant(p)
            }
            other => other,
        })
        .into_stream()
        .filter_ordered(
            |item| !matches!(item, TestData::Plant(ref p) if p.species == "BonusMarker"),
        );

    // Act
    // Use explicit timestamps to enforce merge order: bonus first, then plant
    bonuses.send(StreamItem::Value(Sequenced::with_timestamp(10, 1)))?;
    plants.send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::plant_rose(),
        2,
    )))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Plant(ref p) if p.species == "Rose" && p.height == 25
    ));

    // Act
    bonuses.send(StreamItem::Value(Sequenced::with_timestamp(5, 3)))?;
    plants.send(StreamItem::Value(Sequenced::with_timestamp(
        TestData::plant_sunflower(),
        4,
    )))?;

    // Assert
    assert!(matches!(
        merged.unwrap_next(200).await.unwrap().into_inner(),
        TestData::Plant(ref p) if p.species == "Sunflower" && p.height == 185
    ));
    Ok(())
}

#[tokio::test]
async fn test_merge_with_chaining_map_ordered() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel::<Sequenced<TestData>>();

    let mapped_stream1 = stream1.map_ordered(|seq| {
        let data = seq.into_inner();
        match data {
            TestData::Person(mut p) => {
                p.age = 2;
                Sequenced::new(TestData::Person(p))
            }
            other => Sequenced::new(other),
        }
    });

    let mapped_stream2 = stream2.map_ordered(|seq| {
        let data = seq.into_inner();
        match data {
            TestData::Person(mut p) => {
                p.age = 3;
                Sequenced::new(TestData::Person(p))
            }
            other => Sequenced::new(other),
        }
    });

    let mut result = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "State".to_string(),
        age: 0,
    })
    .merge_with(mapped_stream1, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(mapped_stream2, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(result.unwrap_next(500).await.into_inner().age, 2);

    tx2.unbounded_send(Sequenced::new(TestData::person_bob()))?;
    assert_eq!(result.unwrap_next(500).await.into_inner().age, 5);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_chaining_multiple_operators_map_ordered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let processed_stream = stream
        .map_ordered(|seq| {
            let data = seq.into_inner();
            match data {
                TestData::Person(mut p) => {
                    p.age = p.name.len() as u32;
                    Sequenced::new(TestData::Person(p))
                }
                other => Sequenced::new(other),
            }
        })
        .filter_ordered(|item| {
            if let TestData::Person(p) = item {
                p.age > 3
            } else {
                true
            }
        })
        .map_ordered(|seq| {
            let data = seq.into_inner();
            match data {
                TestData::Person(mut p) => {
                    p.age += 10;
                    Sequenced::new(TestData::Person(p))
                }
                other => Sequenced::new(other),
            }
        });

    let mut result = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "State".to_string(),
        age: 0,
    })
    .merge_with(processed_stream, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(result.unwrap_next(500).await.into_inner().age, 15);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(result.unwrap_next(500).await.into_inner().age, 32);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(result.unwrap_next(500).await.into_inner().age, 46);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_clone_closure() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel::<Sequenced<TestData>>();

    let multiplier = 2;
    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream1, move |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age * multiplier;
        }
        state.clone()
    })
    .merge_with(stream2, move |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age * multiplier;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(merged.unwrap_next(100).await.into_inner().age, 50);

    // Act
    tx2.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(merged.unwrap_next(100).await.into_inner().age, 110);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_empty_stream_with_only_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    // Act
    drop(tx);

    // Assert
    merged.assert_ended(100).await;

    Ok(())
}

#[tokio::test]
async fn test_merge_with_empty_streams() -> Result<()> {
    // Arrange
    let (tx1, empty_stream1) = test_channel::<Sequenced<TestData>>();
    drop(tx1);

    let (tx2, empty_stream2) = test_channel::<Sequenced<TestData>>();
    drop(tx2);

    // Act
    let mut result_stream = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Initial".to_string(),
        age: 0,
    })
    .merge_with(empty_stream1, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(empty_stream2, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Assert
    result_stream.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_merge_with_error_at_start_filtered() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Early error")))?;

    // Assert
    assert!(
        matches!(merged.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string() == "Stream processing error: Early error")
    );

    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);
    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_error_before_stream_ends() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    merged.assert_no_element_emitted(100).await;

    Ok(())
}

#[tokio::test]
async fn test_merge_with_errors_interleaved_with_values() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream1, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(stream2, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age * 2;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    // Act
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 55);

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_diane())))?;
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 135);
    drop(tx1);
    drop(tx2);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_hybrid_using_repository_emits() -> Result<()> {
    // Arrange
    let (animal_tx, animal_stream) = test_channel::<Sequenced<TestData>>();
    let (person_tx, person_stream) = test_channel::<Sequenced<TestData>>();
    let (plant_tx, plant_stream) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<Repository>>(Repository::new())
        .merge_with(animal_stream, |item: TestData, state| {
            state.from_testdata(item)
        })
        .merge_with(person_stream, |item: TestData, state| {
            state.from_testdata(item)
        })
        .merge_with(plant_stream, |item: TestData, state| {
            state.from_testdata(item)
        });

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_dog()))?;

    // Assert
    let state = result.unwrap_next(100).await;
    assert_eq!(
        state.clone().into_inner(),
        Repository {
            last_animal: Some(Animal {
                species: "Dog".to_string(),
                legs: 4
            }),
            last_person: None,
            last_plant: None,
            animal_species: Some("Dog".to_string()),
            animal_legs: Some(4),
            person_name: None,
            person_age: None,
            plant_species: None,
            plant_height: None,
        }
    );

    // Act
    animal_tx.unbounded_send(Sequenced::new(TestData::animal_bird()))?;

    // Assert
    let state = result.unwrap_next(100).await;
    assert_eq!(
        state.into_inner(),
        Repository {
            last_animal: Some(Animal {
                species: "Bird".to_string(),
                legs: 2
            }),
            last_person: None,
            last_plant: None,
            animal_species: Some("Bird".to_string()),
            animal_legs: Some(2),
            person_name: None,
            person_age: None,
            plant_species: None,
            plant_height: None,
        }
    );

    // Act
    person_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    let state = result.unwrap_next(100).await;
    assert_eq!(
        state.into_inner(),
        Repository {
            last_animal: Some(Animal {
                species: "Bird".to_string(),
                legs: 2
            }),
            last_person: Some(Person {
                name: "Alice".to_string(),
                age: 25
            }),
            last_plant: None,
            animal_species: Some("Bird".to_string()),
            animal_legs: Some(2),
            person_name: Some("Alice".to_string()),
            person_age: Some(25),
            plant_species: None,
            plant_height: None,
        }
    );

    // Act
    person_tx
        .unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();

    // Assert
    let state = result.unwrap_next(100).await;
    assert_eq!(
        state.into_inner(),
        Repository {
            last_animal: Some(Animal {
                species: "Bird".to_string(),
                legs: 2
            }),
            last_person: Some(Person {
                name: "Bob".to_string(),
                age: 30
            }),
            last_plant: None,
            animal_species: Some("Bird".to_string()),
            animal_legs: Some(2),
            person_name: Some("Bob".to_string()),
            person_age: Some(30),
            plant_species: None,
            plant_height: None,
        }
    );

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_fern()))?;

    // Assert
    let state = result.unwrap_next(100).await;
    assert_eq!(
        state.into_inner(),
        Repository {
            last_animal: Some(Animal {
                species: "Bird".to_string(),
                legs: 2
            }),
            last_person: Some(Person {
                name: "Bob".to_string(),
                age: 30
            }),
            last_plant: Some(Plant {
                species: "Fern".to_string(),
                height: 150
            }),
            animal_species: Some("Bird".to_string()),
            animal_legs: Some(2),
            person_name: Some("Bob".to_string()),
            person_age: Some(30),
            plant_species: Some("Fern".to_string()),
            plant_height: Some(150),
        }
    );

    // Act
    plant_tx.unbounded_send(Sequenced::new(TestData::plant_oak()))?;

    // Assert
    let state = result.unwrap_next(100).await;
    assert_eq!(
        state.into_inner(),
        Repository {
            last_animal: Some(Animal {
                species: "Bird".to_string(),
                legs: 2
            }),
            last_person: Some(Person {
                name: "Bob".to_string(),
                age: 30
            }),
            last_plant: Some(Plant {
                species: "Oak".to_string(),
                height: 1000
            }),
            animal_species: Some("Bird".to_string()),
            animal_legs: Some(2),
            person_name: Some("Bob".to_string()),
            person_age: Some(30),
            plant_species: Some("Oak".to_string()),
            plant_height: Some(1000),
        }
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_into_fluxion_stream_empty() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    let mut fluxion_stream = merged.into_stream();

    // Act
    drop(tx);

    // Assert
    fluxion_stream.assert_ended(500).await;

    Ok(())
}

#[tokio::test]
async fn test_merge_with_into_fluxion_stream_error_handling() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .into_stream();

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Filtered")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 55);

    // Act
    drop(tx);

    // Assert
    Ok(())
}

#[tokio::test]
async fn test_merge_with_into_fluxion_stream_standalone() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    let mut fluxion_stream = merged.into_stream();

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(fluxion_stream.unwrap_next(100).await.into_inner().age, 25);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(fluxion_stream.unwrap_next(100).await.into_inner().age, 55);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_large_streams_emits() -> Result<()> {
    // Arrange
    let (tx1, large_stream1) = test_channel::<Sequenced<TestData>>();
    let (tx2, large_stream2) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(large_stream1, |item: TestData, state: &mut Person| {
        let num = match item {
            TestData::Person(p) => p.age,
            TestData::Animal(a) => a.legs,
            TestData::Plant(pl) => pl.height,
        };
        state.age += num;
        state.clone()
    })
    .merge_with(large_stream2, |item: TestData, state: &mut Person| {
        let num = match item {
            TestData::Person(p) => p.age,
            TestData::Animal(a) => a.legs,
            TestData::Plant(pl) => pl.height,
        };
        state.age += num;
        state.clone()
    });

    // Act
    for i in 0..10000 {
        tx1.unbounded_send(Sequenced::new(TestData::person(i.to_string(), i as u32)))?;
    }
    for i in 10000..20000 {
        tx2.unbounded_send(Sequenced::new(TestData::person(i.to_string(), i as u32)))?;
    }

    // Assert
    let mut count = 0;
    let mut final_state = None;
    for _ in 0..20000 {
        let state = result.unwrap_next(100).await;
        count += 1;
        final_state = Some(state.into_inner());
    }
    assert_eq!(count, 20000);
    assert_eq!(final_state.as_ref().map(|p| p.age), Some(199990000));

    Ok(())
}

#[tokio::test]
async fn test_merge_with_mixed_empty_and_non_empty_streams() -> Result<()> {
    // Arrange
    let (non_empty_tx, non_empty_stream) = test_channel::<Sequenced<TestData>>();
    let (empty_tx, empty_stream) = test_channel::<Sequenced<TestData>>();
    drop(empty_tx);

    let mut result = MergedStream::seed::<Sequenced<usize>>(0usize)
        .merge_with(non_empty_stream, |_item: TestData, state: &mut usize| {
            *state += 1;
            *state
        })
        .merge_with(empty_stream, |_item: TestData, state: &mut usize| {
            *state += 1;
            *state
        });

    // Act
    non_empty_tx.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(result.unwrap_next(100).await.into_inner(), 1,);

    // Act
    non_empty_tx.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(result.unwrap_next(100).await.into_inner(), 2,);

    // Act
    non_empty_tx.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(result.unwrap_next(100).await.into_inner(), 3,);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_multiple_streams_error() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "State".to_string(),
        age: 0,
    })
    .merge_with(stream1, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(stream2, |item: TestData, state: &mut Person| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert!(
        matches!(result.unwrap_next(100).await, StreamItem::Value(ref v) if v.value().age == 25)
    );

    // Act
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error2")))?;

    // Assert
    assert!(
        matches!(result.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string() == "Stream processing error: Error2")
    );

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error1")))?;

    // Assert
    assert!(
        matches!(result.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string() == "Stream processing error: Error1")
    );

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert!(
        matches!(result.unwrap_next(100).await, StreamItem::Value(ref v) if v.value().age == 55)
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_multiple_streams_error_filtering() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream1, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(stream2, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 1")))?;
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error 2")))?;

    // Assert
    assert!(
        matches!(merged.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string().contains("Error"))
    );
    assert!(
        matches!(merged.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string().contains("Error"))
    );

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_parallel_processing() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<Repository>>(Repository::new())
        .merge_with(stream1, |item: TestData, state: &mut Repository| {
            state.from_testdata(item)
        })
        .merge_with(stream2, |item: TestData, state: &mut Repository| {
            state.from_testdata(item)
        });

    // Act
    spawn(async move {
        tx1.unbounded_send(Sequenced::new(TestData::person_alice()))
            .unwrap();
        tx1.unbounded_send(Sequenced::new(TestData::person_bob()))
            .unwrap();
        tx1.unbounded_send(Sequenced::new(TestData::person_charlie()))
            .unwrap();
    });

    spawn(async move {
        tx2.unbounded_send(Sequenced::new(TestData::animal_dog()))
            .unwrap();
        tx2.unbounded_send(Sequenced::new(TestData::animal_spider()))
            .unwrap();
    });

    // Assert
    let mut last = None;
    for _ in 0..5 {
        let item = result.unwrap_next(500).await;
        last = Some(item.into_inner());
    }

    let last = last.expect("Should have received at least one emission");
    assert_eq!(last.person_name, Some("Charlie".to_string()),);
    assert_eq!(last.animal_species, Some("Spider".to_string()),);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_poll_pending_simulation() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    select! {
        _ = sleep(Duration::from_millis(10)).fuse() => {
            tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person("A".to_string(), 10))))?;
        }
        result = merged.next().fuse() => {
            if let Some(StreamItem::Value(v)) = result {
                assert_eq!(v.into_inner().age, 10);
            }
        }
    }

    // Assert
    assert_eq!(merged.unwrap_next(100).await.unwrap().into_inner().age, 10);

    drop(tx);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_propagates_errors_from_first_stream() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream1, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(stream2, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age - 5;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    // Act
    tx1.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(
        matches!(merged.next().await.unwrap(), StreamItem::Error(ref e) if e.to_string() == "Stream processing error: Error")
    );

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 50);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_similar_streams_emits() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<Repository>>(Repository::new())
        .merge_with(stream1, |item: TestData, state: &mut Repository| {
            state.from_testdata(item)
        })
        .merge_with(stream2, |item: TestData, state: &mut Repository| {
            state.from_testdata(item)
        });

    // Act
    tx1.unbounded_send(Sequenced::new(TestData::person_alice()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.into_inner().person_name,
        Some("Alice".to_string()),
    );

    // Act
    tx2.unbounded_send(Sequenced::new(TestData::person_bob()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.into_inner().person_name,
        Some("Bob".to_string()),
    );

    // Act
    tx1.unbounded_send(Sequenced::new(TestData::person_charlie()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.into_inner().person_name,
        Some("Charlie".to_string()),
    );

    // Act
    tx2.unbounded_send(Sequenced::new(TestData::person_dave()))?;

    // Assert
    assert_eq!(
        result.unwrap_next(100).await.into_inner().person_name,
        Some("Dave".to_string()),
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_single_stream_interleaved_emissions() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person("A".to_string(), 5)))?;

    // Assert
    assert_eq!(merged.unwrap_next(100).await.into_inner().age, 5);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person("B".to_string(), 10)))?;

    // Assert
    assert_eq!(merged.unwrap_next(100).await.into_inner().age, 15);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person("C".to_string(), 7)))?;

    // Assert
    assert_eq!(merged.unwrap_next(100).await.into_inner().age, 22);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_state_mutation_complex() -> Result<()> {
    // Arrange
    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
    struct ComplexState {
        sum: u32,
        count: usize,
        last_person: Option<Person>,
    }

    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let initial_state = ComplexState {
        sum: 0,
        count: 0,
        last_person: None,
    };

    let mut merged = MergedStream::seed::<Sequenced<ComplexState>>(initial_state).merge_with(
        stream,
        |item: TestData, state| {
            if let TestData::Person(p) = item {
                state.sum += p.age;
                state.count += 1;
                state.last_person = Some(p.clone());
            }
            ComplexState {
                sum: state.sum,
                count: state.count,
                last_person: state.last_person.clone(),
            }
        },
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person("Alice".to_string(), 10)))?;

    // Assert
    assert_eq!(
        merged.unwrap_next(100).await.into_inner(),
        ComplexState {
            sum: 10,
            count: 1,
            last_person: Some(Person {
                name: "Alice".to_string(),
                age: 10
            }),
        }
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person("Bob".to_string(), 20)))?;

    // Assert
    assert_eq!(
        merged.unwrap_next(100).await.into_inner(),
        ComplexState {
            sum: 30,
            count: 2,
            last_person: Some(Person {
                name: "Bob".to_string(),
                age: 20
            }),
        }
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person("Charlie".to_string(), 5)))?;

    // Assert
    assert_eq!(
        merged.unwrap_next(100).await.into_inner(),
        ComplexState {
            sum: 35,
            count: 3,
            last_person: Some(Person {
                name: "Charlie".to_string(),
                age: 5
            }),
        }
    );

    Ok(())
}

#[tokio::test]
async fn test_merge_with_state_preserved_despite_filtered_errors() -> Result<()> {
    // Arrange
    let (tx, stream) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    });

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 55);

    // Act
    tx.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    // Act
    tx.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_diane())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 95);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_three_streams_with_filtered_errors() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel_with_errors::<Sequenced<TestData>>();
    let (tx3, stream3) = test_channel_with_errors::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Person>>(Person {
        name: "Sum".to_string(),
        age: 0,
    })
    .merge_with(stream1, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age;
        }
        state.clone()
    })
    .merge_with(stream2, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age * 2;
        }
        state.clone()
    })
    .merge_with(stream3, |item: TestData, state| {
        if let TestData::Person(p) = item {
            state.age += p.age * 3;
        }
        state.clone()
    });

    // Act
    tx1.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_alice())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 25);

    // Act
    tx2.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_bob())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 85);

    // Act
    tx2.unbounded_send(StreamItem::Error(FluxionError::stream_error("Error")))?;

    // Assert
    assert!(matches!(merged.next().await.unwrap(), StreamItem::Error(_)));

    // Act
    tx3.unbounded_send(StreamItem::Value(Sequenced::new(TestData::person_diane())))?;

    // Assert
    assert_eq!(unwrap_value(merged.next().await).into_inner().age, 205);

    Ok(())
}

#[tokio::test]
async fn test_merge_with_timestamp_ordering_preserved() -> Result<()> {
    // Arrange
    let (tx1, stream1) = test_channel::<Sequenced<TestData>>();
    let (tx2, stream2) = test_channel::<Sequenced<TestData>>();

    let mut merged = MergedStream::seed::<Sequenced<Vec<(String, u64)>>>(Vec::new())
        .merge_with(stream1, |item: TestData, state| {
            if let TestData::Person(p) = item {
                state.push((p.name.clone(), 1));
            }
            state.clone()
        })
        .merge_with(stream2, |item: TestData, state| {
            if let TestData::Person(p) = item {
                state.push((p.name.clone(), 2));
            }
            state.clone()
        });

    // Act
    tx1.unbounded_send(Sequenced::with_timestamp(TestData::person_alice(), 1))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("Bob".to_string(), 20),
        2,
    ))?;
    tx1.unbounded_send(Sequenced::with_timestamp(
        TestData::person("Charlie".to_string(), 30),
        3,
    ))?;
    tx2.unbounded_send(Sequenced::with_timestamp(
        TestData::person("Dave".to_string(), 40),
        4,
    ))?;

    // Assert
    let r1 = merged.unwrap_next(100).await;
    assert_eq!(r1.clone().into_inner(), vec![("Alice".to_string(), 1)]);
    assert_eq!(r1.timestamp(), 1);

    let r2 = merged.unwrap_next(100).await;
    assert_eq!(
        r2.clone().into_inner(),
        vec![("Alice".to_string(), 1), ("Bob".to_string(), 2)]
    );
    assert_eq!(r2.timestamp(), 2);

    let r3 = merged.unwrap_next(100).await;
    assert_eq!(
        r3.clone().into_inner(),
        vec![
            ("Alice".to_string(), 1),
            ("Bob".to_string(), 2),
            ("Charlie".to_string(), 1)
        ]
    );
    assert_eq!(r3.timestamp(), 3);

    let r4 = merged.unwrap_next(100).await;
    assert_eq!(
        r4.clone().into_inner(),
        vec![
            ("Alice".to_string(), 1),
            ("Bob".to_string(), 2),
            ("Charlie".to_string(), 1),
            ("Dave".to_string(), 2)
        ]
    );
    assert_eq!(r4.timestamp(), 4);

    Ok(())
}

#[tokio::test]
#[should_panic(expected = "User closure panicked on purpose")]
async fn test_merge_with_user_closure_panics() {
    // Arrange
    let (tx, stream) = test_channel::<Sequenced<TestData>>();

    let mut result = MergedStream::seed::<Sequenced<usize>>(0usize).merge_with(
        stream,
        |_item: TestData, state: &mut usize| {
            *state += 1;
            if *state == 2 {
                panic!("User closure panicked on purpose");
            }
            *state
        },
    );

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_alice()))
        .unwrap();

    // Assert
    assert_eq!(result.unwrap_next(100).await.into_inner(), 1);

    // Act
    tx.unbounded_send(Sequenced::new(TestData::person_bob()))
        .unwrap();

    // Assert
    let _ = result.unwrap_next(100).await;
}
