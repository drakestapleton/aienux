// SPDX-License-Identifier: MIT
// Copyright 2026 Drake Stapleton (AIEN / aien-dev)
//
// Licensed under the MIT License. See LICENSE in the project root.

//! Physical memory management primitives for AIENOS kernel.

pub mod frame_allocator;
pub mod map_plan;
pub mod pagetable;

pub use frame_allocator::{
    BitmapFrameAllocator, Frame, FrameBatch, PhysAddr, VirtAddr, MAX_BATCH_FRAMES, PAGE_SIZE,
};
