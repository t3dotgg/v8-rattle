// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-result.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::copies::src::objects::casting::Cast_Object_HeapObject_Tagged;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::objects::casting::Cast_Map_HeapObject_Tagged;
use crate::src::objects::tagged::{Tagged_Map, Tagged_Object};

impl AllocationResult {
    #[inline]
    pub unsafe fn To_Map(self, obj: *mut Tagged_Map) -> bool {
        if self.IsFailure() {
            return false;
        }
        *obj = Cast_Map_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug());
        true
    }

    #[inline]
    pub unsafe fn To_Object(self, obj: *mut Tagged_Object) -> bool {
        if self.IsFailure() {
            return false;
        }
        *obj = Cast_Object_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug());
        true
    }
}
