// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan.h

/// Whether the given JSFunction has an associated Script.
pub type IsScriptAvailable = i32;
pub mod is_script_available {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}
