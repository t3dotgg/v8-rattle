// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

// Provides constexpr c-string storage for a name of fixed |Size| characters.
// Automatically appends terminating 0 byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_25 {
    pub name: [i8; 26],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_28 {
    pub name: [i8; 29],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_31 {
    pub name: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_46 {
    pub name: [i8; 47],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_53 {
    pub name: [i8; 54],
}
