// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox-zero-segment.h

use crate::include::v8_internal::GB;

/// The first 4GB of the process' address space are reserved by the
/// platform/allocator as an inaccessible or read-only zero segment to mitigate
/// Smi<->HeapObject (and Wasm i31ref<->WasmStruct/WasmCustomMap) confusion bugs
/// in which a 32-bit value is treated as a pointer and dereferenced.
pub const kZeroSegmentBaseSize: usize = 4 * GB as usize;

pub const kZeroSegmentPadding: usize = 160048;

pub const kMinZeroSegmentSize: usize = kZeroSegmentBaseSize + kZeroSegmentPadding;
