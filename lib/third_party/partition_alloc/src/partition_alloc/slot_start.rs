// Copyright 2025 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/slot_start.h

use rt::{Place as _, Ptr, Text as _};

/// Represents an address of a slot start, MTE-tagged.
/// This type should be used when dealing with pointers that may carry an MTE
/// tag. It provides methods for checked and unchecked construction, as well as
/// NOTE: Must remain an aggregate type (see note above internal::SlotSpanStart)
/// to be returned in %rax under MSVC x64 ABI without hidden pointer (sret).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotStart {
    pub address: usize,
}
