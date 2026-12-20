// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_container::{Array, Map};
use crate::include::v8_data::Data;
use crate::include::v8_internal::{HandleHelper, ValueHelper, ValueHelper_kEmpty};
use crate::include::v8_local_handle::{
    Local_Data, Local_Function, Local_Number, Local_Object, Local_Private, Local_Promise, Local_String_, Local_Value,
};
use crate::include::v8_persistent_handle::{PersistentBase_Function, PersistentBase_Object, PersistentBase_String_};
use crate::include::v8_template::Template;
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, Uint16Array, Uint32Array, Uint8ClampedArray,
};

impl ValueHelper {
    #[inline(always)]
    pub unsafe fn IsEmpty_Array(value: *mut Array) -> bool { Self::ValueAsRepr_Array(value) == *ValueHelper_kEmpty.p() }

    #[inline(always)]
    pub unsafe fn IsEmpty_Map(value: *mut Map) -> bool { Self::ValueAsRepr_Map(value) == *ValueHelper_kEmpty.p() }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Array(value: *const Array) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Map(value: *const Map) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Array_1_usize(slot: *mut usize) -> *mut Array { slot as *mut Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Data_1_usize(slot: *mut usize) -> *mut Data { slot as *mut Data }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Float32Array_0_usize(slot: *mut usize) -> *mut Float32Array { slot as *mut Float32Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Float64Array_0_usize(slot: *mut usize) -> *mut Float64Array { slot as *mut Float64Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Int16Array_0_usize(slot: *mut usize) -> *mut Int16Array { slot as *mut Int16Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Int32Array_0_usize(slot: *mut usize) -> *mut Int32Array { slot as *mut Int32Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Int8Array_0_usize(slot: *mut usize) -> *mut Int8Array { slot as *mut Int8Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Map_1_usize(slot: *mut usize) -> *mut Map { slot as *mut Map }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Template_0_usize(slot: *mut usize) -> *mut Template { slot as *mut Template }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Uint16Array_0_usize(slot: *mut usize) -> *mut Uint16Array { slot as *mut Uint16Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Uint32Array_0_usize(slot: *mut usize) -> *mut Uint32Array { slot as *mut Uint32Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Uint8ClampedArray_0_usize(slot: *mut usize) -> *mut Uint8ClampedArray {
        slot as *mut Uint8ClampedArray
    }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Array(value: *const Array) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Map(value: *const Map) -> *mut usize { value as *mut usize }
}

impl HandleHelper {
    // *
    // Checks whether two handles are equal.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict equality.
    // For primitives, such as numbers or strings, a `false` return value does not
    // indicate that the values aren't equal in the JavaScript sense.
    // Use `Value::StrictEquals()` to check primitives for equality.
    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Number_Local_Number(lhs: Local_Number, rhs: *const Local_Number) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Object_2a32(lhs: Local_Object, rhs: *const PersistentBase_Object) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Private_Local_Data(lhs: Local_Private, rhs: *const Local_Data) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_String__Local_Value(lhs: Local_String_, rhs: *const Local_Value) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_String__6a92(lhs: Local_String_, rhs: *const PersistentBase_String_) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Function(lhs: Local_Value, rhs: *const Local_Function) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Number(lhs: Local_Value, rhs: *const Local_Number) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Promise(lhs: Local_Value, rhs: *const Local_Promise) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_String_(lhs: Local_Value, rhs: *const Local_String_) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_ab3d(lhs: *const PersistentBase_Function, rhs: *const Local_Function) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_69c2(lhs: *const PersistentBase_Object, rhs: *const Local_Object) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_53e9(lhs: *const PersistentBase_String_, rhs: *const Local_String_) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_28ea(lhs: *const PersistentBase_String_, rhs: *const PersistentBase_String_) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.ptr()
    }
}
