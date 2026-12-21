// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandboxed-pointer-inl.h

use crate::include::v8_internal::SANDBOXED_POINTER_SHIFT;
use crate::src::base::logging::check;
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::src::common::globals::PtrComprCageBase;
use crate::src::sandbox::sandbox::Sandbox;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn read_sandboxed_pointer_field(field_address: usize, cage_base: PtrComprCageBase) -> usize {
    let sandboxed_pointer = read_unaligned_value::<usize>(field_address);
    let offset = sandboxed_pointer >> SANDBOXED_POINTER_SHIFT;
    let pointer = cage_base.address().wrapping_add(offset);
    pointer
}

#[inline(always)]
pub unsafe fn write_sandboxed_pointer_field(field_address: usize, cage_base: PtrComprCageBase, pointer: usize) {
    // The pointer must point into the sandbox.
    check!(Sandbox::current().contains(pointer), c"Sandbox::current()->Contains(pointer)");
    let offset = pointer.wrapping_sub(cage_base.address());
    let sandboxed_pointer = offset << SANDBOXED_POINTER_SHIFT;
    write_unaligned_value(field_address, sandboxed_pointer);
}
