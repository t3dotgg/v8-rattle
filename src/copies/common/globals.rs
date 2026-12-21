// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/globals.h

use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase, MixingHashState};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::MaybeLocal;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_promise::Promise;

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn function_cast(addr: usize) -> Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> {
    rt::fn_from_address(addr)
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, code_pointer: WasmCodePointer) -> MixingHashState {
    HashStateBase::combine_with_value(h, Ptr::to(&mut code_pointer.value()))
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/common/globals.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
