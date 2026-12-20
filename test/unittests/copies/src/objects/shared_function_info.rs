// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/shared-function-info-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;

impl SharedFunctionInfo {
    pub unsafe fn AreSourcePositionsAvailable_Isolate(this: *const Self, isolate: *mut Isolate) -> bool {
        if (*v8_flags.p()).enable_lazy_source_positions.to_bool() {
            return !Self::HasBytecodeArray(this)
                || BytecodeArray::HasSourcePositionTable(Self::GetBytecodeArray_Isolate(this, isolate).op_arrow());
        }
        true
    }
}
