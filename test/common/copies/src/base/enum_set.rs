// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::src::base::enum_set::EnumSet_WasmModuleGenerationOption;

impl EnumSet_WasmModuleGenerationOption {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}
