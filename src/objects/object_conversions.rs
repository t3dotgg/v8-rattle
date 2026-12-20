// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-conversions-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::kMaxUInt32;
use crate::src::numbers::conversions::DoubleToUint32IfEqualToSelf;
use crate::src::objects::casting::{
    Cast_HeapNumber_Object_Tagged, UncheckedCast_HeapNumber_Number, UncheckedCast_Number_HeapNumber,
    UncheckedCast_Number_Object, UncheckedCast_Number_Smi, UncheckedCast_Smi_Number,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsHeapNumber;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapNumber, Tagged_Number, Tagged_Object, Tagged_Smi};

impl Object {
    // static
    #[inline]
    pub unsafe fn NumberValue_Tagged_Number(obj: Tagged_Number) -> f64 {
        if IsSmi_Tagged_Object(obj.base) {
            return UncheckedCast_Smi_Number(obj).value() as f64;
        }
        HeapNumber::value(UncheckedCast_HeapNumber_Number(obj).op_arrow())
    }

    // TODO(leszeks): Remove in favour of Tagged<Number>
    // static
    #[inline]
    pub unsafe fn NumberValue_Tagged_Object(obj: Tagged_Object) -> f64 {
        Self::NumberValue_Tagged_Number(UncheckedCast_Number_Object(obj))
    }

    #[inline]
    pub unsafe fn NumberValue_Tagged_HeapNumber(obj: Tagged_HeapNumber) -> f64 {
        Self::NumberValue_Tagged_Number(UncheckedCast_Number_HeapNumber(obj))
    }

    #[inline]
    pub unsafe fn NumberValue(obj: Tagged_Smi) -> f64 { Self::NumberValue_Tagged_Number(UncheckedCast_Number_Smi(obj)) }

    // static
    #[inline]
    pub unsafe fn ToUint32(obj: Tagged_Object, value: *mut u32) -> bool {
        if IsSmi_Tagged_Object(obj) {
            let num = Smi::ToInt(obj);
            if num < 0 {
                return false;
            }
            *value = num as u32;
            return true;
        }
        if IsHeapNumber(obj) {
            let num =
                HeapNumber::value(Cast_HeapNumber_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow());
            return DoubleToUint32IfEqualToSelf(num, value);
        }
        false
    }

    // static
    #[inline]
    pub unsafe fn ToArrayLength(obj: Tagged_Object, index: *mut u32) -> bool { Self::ToUint32(obj, index) }

    // static
    #[inline]
    pub unsafe fn ToArrayIndex(obj: Tagged_Object, index: *mut u32) -> bool {
        Self::ToUint32(obj, index) && *index != kMaxUInt32
    }

    // static
    #[inline]
    pub unsafe fn ToIntegerIndex(obj: Tagged_Object, index: *mut usize) -> bool {
        if IsSmi_Tagged_Object(obj) {
            let num = Smi::ToInt(obj);
            if num < 0 {
                return false;
            }
            *index = num as usize;
            return true;
        }
        if IsHeapNumber(obj) {
            let num =
                HeapNumber::value(Cast_HeapNumber_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow());
            if !(num >= 0.0) {
                return false;
            }
            let max: f64 = 9007199254740991.0;
            if num > max {
                return false;
            }
            let result: usize = rt::f64_to_usize(num);
            if num != result as f64 {
                return false;
            }
            *index = result;
            return true;
        }
        false
    }
}
