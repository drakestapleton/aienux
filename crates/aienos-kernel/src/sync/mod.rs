// SPDX-License-Identifier: MIT
// Copyright 2026 Drake Stapleton (AIEN / aien-dev)
//
// Licensed under the MIT License. See LICENSE in the project root.

//! Sovereign synchronization primitives for bare-metal substrate.

pub mod spinlock;

pub use spinlock::{SpinLock, SpinLockGuard};
