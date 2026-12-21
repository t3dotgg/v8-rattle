// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-external-memory-accounter.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// This class is used to give V8 an indication of the amount of externally
/// allocated memory that is kept alive by JavaScript objects. V8 uses this to
/// decide when to perform garbage collections. Registering externally allocated
/// memory will trigger garbage collections more often than it would otherwise in
/// an attempt to garbage collect the JavaScript objects that keep the externally
/// allocated memory alive. Instances of ExternalMemoryAccounter check that the
/// reported external memory is back to 0 on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMemoryAccounter {
    pub _empty: u8,
}

impl rt::Destroy for ExternalMemoryAccounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalMemoryAccounter) { ExternalMemoryAccounter::destroy(&*this) }
}
