// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/globals.h

use crate::include::v8_local_handle::MaybeLocal_Promise;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

pub unsafe fn FUNCTION_CAST_fn(addr: usize) -> Option<unsafe fn(usize, usize) -> MaybeLocal_Promise> {
    rt::fn_from_address(addr)
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, code_pointer: WasmCodePointer) -> MixingHashState {
    HashStateBase_MixingHashState::combine_u32(h, &code_pointer.value())
}
