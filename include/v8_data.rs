// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-data.h

/// *
/// The superclass of objects that can reside on V8's heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Data {
    pub _empty: u8,
}

/// *
/// A fixed-sized array with elements of type Data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray {
    pub _empty: u8,
}
