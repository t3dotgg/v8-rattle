// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan.h

/// Whether the given JSFunction has an associated Script.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsScriptAvailable {
    No,
    Yes,
}
