// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-json.h

/// *
/// A JSON Parser and Stringifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSON {
    pub _empty: u8,
}
