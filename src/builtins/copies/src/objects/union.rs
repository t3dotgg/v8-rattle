// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/union.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionFixedArrayBaseContext {
    pub _empty: u8,
}
