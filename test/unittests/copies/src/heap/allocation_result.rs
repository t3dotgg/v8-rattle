// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-result.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::objects::casting::{Cast_ByteArray_HeapObject_Tagged, Cast_FixedArray_HeapObject_Tagged};
use crate::src::objects::tagged::{Tagged_ByteArray, Tagged_FixedArray};

impl AllocationResult {
    #[inline]
    pub unsafe fn To_ByteArray(self, obj: *mut Tagged_ByteArray) -> bool {
        if self.IsFailure() {
            return false;
        }
        *obj = Cast_ByteArray_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug());
        true
    }

    #[inline]
    pub unsafe fn To_FixedArray(self, obj: *mut Tagged_FixedArray) -> bool {
        if self.IsFailure() {
            return false;
        }
        *obj = Cast_FixedArray_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug());
        true
    }
}
