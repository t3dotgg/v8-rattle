// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-utils.h

use crate::src::objects::tagged::Tagged_Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPair {
    pub x: usize,
    pub y: usize,
}

#[inline]
pub unsafe fn MakePair(x: Tagged_Object, y: Tagged_Object) -> ObjectPair {
    let result = ObjectPair { x: x.base.ptr(), y: y.base.ptr() };
    // Pointers x and y returned in rax and rdx, in AMD-x64-abi.
    // In Win64 they are assigned to a hidden first argument.
    result
}
