// Copyright 2016 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2016 the V8 project authors. All rights reserved.
//
// From src/base/free_deleter.h

use crate::src::base::platform::memory::free;
use rt::{Place as _, Ptr, Text as _};

// Slightly adapted for inclusion in V8.
// Copyright 2016 the V8 project authors. All rights reserved.

/// Function object which invokes 'free' on its parameter, which must be
/// a pointer. Can be used to store malloc-allocated pointers in std::unique_ptr:
///
/// std::unique_ptr<int, base::FreeDeleter> foo_ptr(
///     static_cast<int*>(malloc(sizeof(int))));
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeDeleter {
    pub _empty: u8,
}

impl FreeDeleter {
    #[inline]
    pub unsafe fn call(self, ptr: Ptr<rt::c_void>) { free(ptr); }
}
