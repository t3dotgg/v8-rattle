// Copyright 2024 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/internal_allocator_forward.h

use std::marker::PhantomData;
use rt::{Place as _, Ptr, Text as _};

/// A class that meets C++ named requirements, Allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalAllocator<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}
