// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-utils.h

use crate::src::objects::tagged::TaggedObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// A mechanism to return a pair of Object pointers in registers (if possible).
// How this is achieved is calling convention-dependent.
// All currently supported x86 compiles uses calling conventions that are cdecl
// variants where a 64-bit value is returned in two 32-bit registers
// (edx:eax on ia32, r1:r0 on ARM).
// In AMD-64 calling convention a struct of two pointers is returned in rdx:rax.
// In Win64 calling convention, a struct of two pointers is returned in memory,
// allocated by the caller, and passed as a pointer in a hidden first parameter.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPair {
    pub x: usize,
    pub y: usize,
}

#[inline]
pub unsafe fn make_pair(x: TaggedObject, y: TaggedObject) -> ObjectPair {
    let result = ObjectPair { x: x.ptr(), y: y.ptr() };
    // Pointers x and y returned in rax and rdx, in AMD-x64-abi.
    // In Win64 they are assigned to a hidden first argument.
    result
}
