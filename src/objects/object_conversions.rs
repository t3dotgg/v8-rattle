// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-conversions-inl.h

use crate::src::common::globals::MAX_UINT32;
use crate::src::numbers::conversions::double_to_uint32_if_equal_to_self;
use crate::src::objects::casting::{cast, unchecked_cast, unchecked_cast_2, unchecked_cast_smi, unchecked_cast_union_2};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_heap_number;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::Number;

impl Object {
    /// Extract the double value of a Number (Smi or HeapNumber).
    #[inline]
    pub unsafe fn number_value(obj: TaggedUnion<Number, TaggedObject>) -> f64 {
        if is_smi_object(obj.base) {
            return unchecked_cast_union_2::<Number, TaggedSmi>(obj).value() as f64;
        }
        HeapNumber::value(unchecked_cast_union_2::<Number, Tagged<HeapNumber>>(obj).arrow())
    }

    /// TODO(leszeks): Remove in favour of Tagged<Number>
    #[inline]
    pub unsafe fn number_value_object(obj: TaggedObject) -> f64 {
        Self::number_value(unchecked_cast::<TaggedUnion<Number, TaggedObject>>(obj))
    }

    #[inline]
    pub unsafe fn number_value_heap_number(obj: Tagged<HeapNumber>) -> f64 {
        Self::number_value(unchecked_cast_2::<HeapNumber, TaggedUnion<Number, TaggedObject>>(obj))
    }

    #[inline]
    pub unsafe fn number_value_smi(obj: TaggedSmi) -> f64 {
        Self::number_value(unchecked_cast_smi::<TaggedUnion<Number, TaggedObject>>(obj))
    }

    #[inline]
    pub unsafe fn to_uint32(obj: TaggedObject, value: *mut u32) -> bool {
        if is_smi_object(obj) {
            let num = Smi::to_int(obj);
            if num < 0 {
                return false;
            }
            *value = num as u32;
            return true;
        }
        if is_heap_number(obj) {
            let num = HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(obj).arrow());
            return double_to_uint32_if_equal_to_self(num, value);
        }
        false
    }

    /// Tries to convert an object to an array length. Returns true and sets the
    /// output parameter if it succeeds.
    #[inline]
    pub unsafe fn to_array_length(obj: TaggedObject, index: *mut u32) -> bool { Self::to_uint32(obj, index) }

    /// Tries to convert an object to an array index. Returns true and sets the
    /// output parameter if it succeeds. Equivalent to to_array_length, but does not
    /// allow kMaxUInt32.
    #[inline]
    pub unsafe fn to_array_index(obj: TaggedObject, index: *mut u32) -> bool {
        Self::to_uint32(obj, index) && *index != MAX_UINT32
    }

    /// Tries to convert an object to an index (in the range 0..size_t::max).
    /// Returns true and sets the output parameter if it succeeds.
    #[inline]
    pub unsafe fn to_integer_index(obj: TaggedObject, index: *mut usize) -> bool {
        if is_smi_object(obj) {
            let num = Smi::to_int(obj);
            if num < 0 {
                return false;
            }
            *index = num as usize;
            return true;
        }
        if is_heap_number(obj) {
            let num = HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Self>(obj).arrow());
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
