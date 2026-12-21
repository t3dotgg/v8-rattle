// Copyright 2026 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc_public_constants.h

use rt::{Place as _, Ptr, Text as _};

/// PartitionAlloc's address space is split into pools. See `glossary.md`.
pub type pool_handle = u32;
pub const NULL_POOL_HANDLE: pool_handle = 0;
pub const REGULAR_POOL_HANDLE: pool_handle = 1;
pub const BRP_POOL_HANDLE: pool_handle = 2;
pub const CONFIGURABLE_POOL_HANDLE: pool_handle = 3;
// New pool_handles will be added here.

/// The thread isolated pool must come last since we write-protect its entry in
/// the metadata tables, e.g. AddressPoolManager::aligned_pools
pub const THREAD_ISOLATED_POOL_HANDLE: pool_handle = 4;
pub const MAX_POOL_HANDLE: pool_handle = 5;
