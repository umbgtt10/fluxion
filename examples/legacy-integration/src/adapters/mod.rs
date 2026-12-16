// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

pub mod inventory_adapter;
pub mod order_adapter;
pub mod user_adapter;

pub use inventory_adapter::InventoryAdapter;
pub use order_adapter::OrderAdapter;
pub use user_adapter::UserAdapter;
