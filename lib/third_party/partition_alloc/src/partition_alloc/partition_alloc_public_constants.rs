// Copyright 2026 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_alloc_public_constants.h

/// PartitionAlloc's address space is split into pools. See `glossary.md`.
pub type pool_handle = u32;
pub const kNullPoolHandle: pool_handle = 0;
pub const kRegularPoolHandle: pool_handle = 1;
pub const kBRPPoolHandle: pool_handle = 2;
pub const kConfigurablePoolHandle: pool_handle = 3;
// New pool_handles will be added here.

/// The thread isolated pool must come last since we write-protect its entry in
/// the metadata tables, e.g. AddressPoolManager::aligned_pools_
pub const kThreadIsolatedPoolHandle: pool_handle = 4;
pub const kMaxPoolHandle: pool_handle = 5;
