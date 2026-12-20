// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/zone-with-name.h

use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName_builtin_compilation_zone;

impl rt::Destroy for ZoneWithName_builtin_compilation_zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_builtin_compilation_zone) {
        ZoneWithName_builtin_compilation_zone::dtor(this)
    }
}
