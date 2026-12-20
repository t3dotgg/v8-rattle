// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::samples::cppgc::hello_world::Rope;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Rope_1 {
    pub _empty: u8,
}

// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Rope_1_Destructor {
    pub _empty: u8,
}

impl FinalizerTraitImpl_Rope_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { Rope::dtor(obj as *mut Rope); }
}

impl FinalizerTraitImpl_Rope_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Rope_1_Destructor::Call(obj); }
}

// The FinalizerTrait is used to determine if a type requires finalization and
// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Rope {
    pub _empty: u8,
}

impl FinalizerTrait_Rope {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Rope_1::Finalize(obj); }
}
