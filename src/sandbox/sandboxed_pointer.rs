// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandboxed-pointer-inl.h

use crate::include::v8_internal::kSandboxedPointerShift;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{ReadUnalignedValue_usize, WriteUnalignedValue_usize};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::sandbox::sandbox::Sandbox;

#[inline(always)]
pub unsafe fn ReadSandboxedPointerField(field_address: usize, cage_base: PtrComprCageBase) -> usize {
    let sandboxed_pointer = ReadUnalignedValue_usize(field_address);
    let offset: usize = sandboxed_pointer.wrapping_shr(kSandboxedPointerShift as u32);
    let pointer: usize = cage_base.address().wrapping_add(offset);
    pointer
}

#[inline(always)]
pub unsafe fn WriteSandboxedPointerField(field_address: usize, cage_base: PtrComprCageBase, pointer: usize) {
    rt::check!(Sandbox::Contains(Sandbox::current(), pointer), V8_Fatal, c"Sandbox::current()->Contains(pointer)");
    let offset: usize = pointer.wrapping_sub(cage_base.address());
    let sandboxed_pointer: usize = offset.wrapping_shl(kSandboxedPointerShift as u32);
    WriteUnalignedValue_usize(field_address, sandboxed_pointer);
}
