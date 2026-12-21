// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h
// What libv8.so has in another form than src/execution/simulator.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_2<T> {
    pub isolate: Ptr<Isolate>,
    pub fn_ptr: Option<T>,
}
