// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/globals.h

use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_promise::Promise;
use crate::src::common::globals::WasmCodePointer;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};

pub unsafe fn FUNCTION_CAST_fn(addr: usize) -> Option<unsafe fn(usize, usize) -> MaybeLocal<Promise>> {
    rt::fn_from_address(addr)
}

#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, code_pointer: WasmCodePointer) -> MixingHashState {
    HashStateBase_MixingHashState::hash_internal_combine_MixingHashState_T_1676_a7deb::<u32>(h, &code_pointer.value())
}
