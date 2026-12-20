// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-conversions-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::kMaxUInt32;
use crate::src::numbers::conversions::DoubleToUint32IfEqualToSelf;
use crate::src::objects::casting::{
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_UncheckedCast_T_244_43efd,
    internal_UncheckedCast_T_244_581f7, internal_UncheckedCast_T_244_e8afd,
    internal_UncheckedCast_Tagged_Object_244_822fb, internal_UncheckedCast_Tagged_Smi_244_27123,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsHeapNumber;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Number, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;

impl Object {
    /// Extract the double value of a Number (Smi or HeapNumber).
    #[inline]
    pub unsafe fn NumberValue_Tagged_Number(obj: Tagged_Number) -> f64 {
        if IsSmi_Tagged_Object(obj.base) {
            return internal_UncheckedCast_T_244_581f7::<internal_Union_e13b5<Smi, HeapNumber>>(obj).value() as f64;
        }
        HeapNumber::value(
            internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, HeapNumber>, HeapNumber>(obj).op_arrow(),
        )
    }

    /// TODO(leszeks): Remove in favour of Tagged<Number>
    /// static
    #[inline]
    pub unsafe fn NumberValue_Tagged_Object(obj: Tagged_Object) -> f64 {
        Self::NumberValue_Tagged_Number(internal_UncheckedCast_Tagged_Object_244_822fb::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(obj))
    }

    #[inline]
    pub unsafe fn NumberValue_Tagged_HeapNumber(obj: internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject>) -> f64 {
        Self::NumberValue_Tagged_Number(internal_UncheckedCast_T_244_e8afd::<
            HeapNumber,
            internal_Union_e13b5<Smi, HeapNumber>,
        >(obj))
    }

    #[inline]
    pub unsafe fn NumberValue(obj: Tagged_Smi) -> f64 {
        Self::NumberValue_Tagged_Number(internal_UncheckedCast_Tagged_Smi_244_27123::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(obj))
    }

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
            let num = HeapNumber::value(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            return DoubleToUint32IfEqualToSelf(num, value);
        }
        false
    }

    /// Tries to convert an object to an array length. Returns true and sets the
    /// output parameter if it succeeds.
    #[inline]
    pub unsafe fn ToArrayLength(obj: Tagged_Object, index: *mut u32) -> bool { Self::ToUint32(obj, index) }

    /// Tries to convert an object to an array index. Returns true and sets the
    /// output parameter if it succeeds. Equivalent to ToArrayLength, but does not
    /// allow kMaxUInt32.
    #[inline]
    pub unsafe fn ToArrayIndex(obj: Tagged_Object, index: *mut u32) -> bool {
        Self::ToUint32(obj, index) && *index != kMaxUInt32
    }

    /// Tries to convert an object to an index (in the range 0..size_t::max).
    /// Returns true and sets the output parameter if it succeeds.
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
            let num = HeapNumber::value(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            if !(num >= 0.0) {
                // Negation to catch NaNs.
                return false;
            }
            // The maximum size_t is reserved as "invalid" sentinel.
            let max: f64 = 9007199254740991.0;
            if num > max {
                return false;
            }
            let result: usize = rt::f64_to_usize(num);
            if num != result as f64 {
                // Conversion lost fractional precision.
                return false;
            }
            *index = result;
            return true;
        }
        false
    }
}
