// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-handle-base.h

use crate::include::v8_container::{Array, Map};
use crate::include::v8_data::Data;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_template::Template;
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, Uint16Array, Uint32Array, Uint8ClampedArray,
};

impl IndirectHandleBase {
    // Returns the handler's "value" (direct or indirect pointer, depending on
    // whether direct local support is enabled).
    #[inline(always)]
    pub unsafe fn value_Array_1(this: *const Self) -> *mut Array {
        ValueHelper::SlotAsValue_Array_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Data_1(this: *const Self) -> *mut Data {
        ValueHelper::SlotAsValue_Data_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Float32Array_0(this: *const Self) -> *mut Float32Array {
        ValueHelper::SlotAsValue_Float32Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Float64Array_0(this: *const Self) -> *mut Float64Array {
        ValueHelper::SlotAsValue_Float64Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Int16Array_0(this: *const Self) -> *mut Int16Array {
        ValueHelper::SlotAsValue_Int16Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Int32Array_0(this: *const Self) -> *mut Int32Array {
        ValueHelper::SlotAsValue_Int32Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Int8Array_0(this: *const Self) -> *mut Int8Array {
        ValueHelper::SlotAsValue_Int8Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Map_1(this: *const Self) -> *mut Map {
        ValueHelper::SlotAsValue_Map_1_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Template_0(this: *const Self) -> *mut Template {
        ValueHelper::SlotAsValue_Template_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Uint16Array_0(this: *const Self) -> *mut Uint16Array {
        ValueHelper::SlotAsValue_Uint16Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Uint32Array_0(this: *const Self) -> *mut Uint32Array {
        ValueHelper::SlotAsValue_Uint32Array_0_usize(*Self::slot_const(this))
    }

    #[inline(always)]
    pub unsafe fn value_Uint8ClampedArray_0(this: *const Self) -> *mut Uint8ClampedArray {
        ValueHelper::SlotAsValue_Uint8ClampedArray_0_usize(*Self::slot_const(this))
    }
}
