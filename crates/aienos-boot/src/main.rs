#![no_std]
// SPDX-License-Identifier: MIT
// Copyright 2026 Drake Stapleton (AIEN / aien-dev)
//
// Licensed under the MIT License. See LICENSE in the project root.
#![no_main]

use uefi::prelude::*;

#[entry]
fn main() -> Status {
    uefi::println!("{}", aienos_boot::FIRMWARE_BANNER);
    uefi::println!("firmware services: active");
    uefi::println!("kernel handoff: not implemented");
    Status::SUCCESS
}
