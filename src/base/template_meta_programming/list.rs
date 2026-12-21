// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-meta-programming/list.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// list1 is a version of list that holds 1-ary template types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1RequiredOptimizationReducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1AssemblerOpInterface {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1ReducerBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1GraphVisitor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1ValueNumberingReducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1WasmJSLoweringReducer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List1MachineLoweringReducer {
    pub _empty: u8,
}
