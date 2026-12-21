// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox-zero-segment.h

use crate::include::v8_internal::{GB, MB};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// The first 4GB of the process' address space are reserved by the
/// platform/allocator as an inaccessible or read-only zero segment to mitigate
/// Smi<->HeapObject (and Wasm i31ref<->WasmStruct/WasmCustomMap) confusion bugs
/// in which a 32-bit value is treated as a pointer and dereferenced.
pub const ZERO_SEGMENT_BASE_SIZE: usize = 4 * GB as usize;

pub const ZERO_SEGMENT_PADDING: usize = 160048;

pub const MIN_ZERO_SEGMENT_SIZE: usize = ZERO_SEGMENT_BASE_SIZE + ZERO_SEGMENT_PADDING;

// PartitionAlloc reserves 4GB + 1MB by default
// (user_space_zero_segment_size_mb = 4097).
const _: () = assert!(ZERO_SEGMENT_PADDING <= (1 * MB) as usize);

const _: () = assert!(MIN_ZERO_SEGMENT_SIZE <= 4097 * MB as usize);
