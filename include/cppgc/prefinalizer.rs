// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/prefinalizer.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerRegistration {
    pub _empty: u8,
}
