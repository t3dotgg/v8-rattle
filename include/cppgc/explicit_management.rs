// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/explicit-management.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementImpl {
    pub _empty: u8,
}
