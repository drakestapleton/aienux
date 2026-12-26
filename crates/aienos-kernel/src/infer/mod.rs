// SPDX-License-Identifier: MIT
// Copyright 2026 Drake Stapleton (AIEN / aien-dev)
//
// Licensed under the MIT License. See LICENSE in the project root.

//! Native CPU inference: tokenizer and compute kernels (host-testable, no system registers).
pub mod attention;
pub mod gemm;
pub mod rope;
pub mod tokenizer;
