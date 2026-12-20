// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandboxed-pointer-inl.h

use crate::include::v8_internal::kSandboxedPointerShift;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::sandbox::sandbox::Sandbox;

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn ReadSandboxedPointerField(field_address: usize, cage_base: PtrComprCageBase) -> usize {
    let sandboxed_pointer = base_ReadUnalignedValue_usize_28_77a81::<usize>(field_address);
    let offset = sandboxed_pointer.wrapping_shr(kSandboxedPointerShift as u32);
    let pointer = cage_base.address().wrapping_add(offset);
    pointer
}

#[inline(always)]
pub unsafe fn WriteSandboxedPointerField(field_address: usize, cage_base: PtrComprCageBase, pointer: usize) {
    // The pointer must point into the sandbox.
    rt::check!(Sandbox::Contains(Sandbox::current(), pointer), V8_Fatal, c"Sandbox::current()->Contains(pointer)");
    let offset = pointer.wrapping_sub(cage_base.address());
    let sandboxed_pointer = offset.wrapping_shl(kSandboxedPointerShift as u32);
    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(field_address, sandboxed_pointer);
}
