// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::internal::api_constants::POINTER_COMPRESSION_SHIFT;

/// Special tag type used to denote some sentinel member. The semantics of the
/// sentinel is defined by the embedder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SentinelPointer {
    pub _empty: u8,
}

impl SentinelPointer {
    pub const SENTINEL_VALUE: isize = (1i32 << POINTER_COMPRESSION_SHIFT) as isize;

    #[inline]
    pub unsafe fn to_ptr_const<T: Copy>(self) -> *const T { Self::SENTINEL_VALUE as usize as *const T }

    #[inline]
    pub unsafe fn to_ptr<T: Copy>(self) -> *mut T { Self::SENTINEL_VALUE as usize as *mut T }
}

pub const SENTINEL_POINTER: SentinelPointer = SentinelPointer { _empty: 0 };

pub static SENTINEL_POINTER_STATIC: rt::Const<SentinelPointer> = rt::Const::new(SENTINEL_POINTER);
