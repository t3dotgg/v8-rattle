// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/pointer-authentication.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerAuthentication {
    pub _empty: u8,
}
