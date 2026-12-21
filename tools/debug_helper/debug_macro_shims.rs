// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-macro-shims.h

use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::tagged::TaggedSmi;
use crate::tools::debug_helper::debug_helper::MemoryAccessResult;
use crate::tools::debug_helper::debug_helper_internal::Value;
use rt::{Place as _, Ptr, Text as _};

// For Object::read_field<T>.
macro_rules! read_field_or_fail {
    ($value:ident, $validity:ident, $destination:expr, $accessor:expr, $object:expr, $offset:expr) => {
        let mut $value: u32 = 0;
        let $validity = crate::tools::debug_helper::debug_helper::MemoryAccessResult::from_raw(rt::known($accessor)(
            $object.wrapping_sub(crate::include::v8_internal::HEAP_OBJECT_TAG as usize).wrapping_add($offset),
            $value.p().raw() as *mut rt::c_void,
            size_of::<u32>(),
        ));
        if !matches!($validity, crate::tools::debug_helper::debug_helper::MemoryAccessResult::Ok) {
            return crate::tools::debug_helper::debug_helper_internal::Value::<
                crate::lib::tuple::tuple<usize, isize, isize>,
            > {
                validity: $validity,
                value: crate::lib::tuple::tuple::<usize, isize, isize>::new(),
            };
        }
        $destination = $value;
    };
}
pub(crate) use read_field_or_fail;

macro_rules! read_field_or_fail_2 {
    ($value:ident, $validity:ident, $destination:expr, $accessor:expr, $object:expr, $offset:expr) => {
        let mut $value: i32 = 0;
        let $validity = crate::tools::debug_helper::debug_helper::MemoryAccessResult::from_raw(rt::known($accessor)(
            $object.wrapping_sub(crate::include::v8_internal::HEAP_OBJECT_TAG as usize).wrapping_add($offset),
            $value.p().raw() as *mut rt::c_void,
            size_of::<i32>(),
        ));
        if !matches!($validity, crate::tools::debug_helper::debug_helper::MemoryAccessResult::Ok) {
            return crate::tools::debug_helper::debug_helper_internal::Value::<
                crate::lib::tuple::tuple<usize, isize, isize>,
            > {
                validity: $validity,
                value: crate::lib::tuple::tuple::<usize, isize, isize>::new(),
            };
        }
        $destination = $value;
    };
}
pub(crate) use read_field_or_fail_2;

// For TaggedField<T>::load.
macro_rules! read_tagged_field_or_fail {
    ($value:ident, $validity:ident, $destination:expr, $accessor:expr, $object:expr, $offset:expr) => {
        let mut $value: u32 = 0;
        let $validity = crate::tools::debug_helper::debug_helper::MemoryAccessResult::from_raw(rt::known($accessor)(
            $object.wrapping_sub(crate::include::v8_internal::HEAP_OBJECT_TAG as usize).wrapping_add($offset),
            $value.p().raw() as *mut rt::c_void,
            size_of::<u32>(),
        ));
        if !matches!($validity, crate::tools::debug_helper::debug_helper::MemoryAccessResult::Ok) {
            return crate::tools::debug_helper::debug_helper_internal::Value::<
                crate::lib::tuple::tuple<usize, isize, isize>,
            > {
                validity: $validity,
                value: crate::lib::tuple::tuple::<usize, isize, isize>::new(),
            };
        }
        $destination = crate::tools::debug_helper::debug_helper_internal::ensure_decompressed($value as usize, $object);
    };
}
pub(crate) use read_tagged_field_or_fail;

// Process Value struct.
macro_rules! assign_or_return {
    ($dest:expr, $val:expr) => {
        if !matches!($val.validity, crate::tools::debug_helper::debug_helper::MemoryAccessResult::Ok) {
            return crate::tools::debug_helper::debug_helper_internal::Value::<
                crate::lib::tuple::tuple<usize, isize, isize>,
            > {
                validity: $val.validity,
                value: crate::lib::tuple::tuple::<usize, isize, isize>::new(),
            };
        }
        $dest = $val.value;
    };
    ($val:expr, $tmp4:expr, $tmp5:expr, $tmp6:expr) => {
        if !matches!($val.validity, crate::tools::debug_helper::debug_helper::MemoryAccessResult::Ok) {
            return crate::tools::debug_helper::debug_helper_internal::Value::<
                crate::lib::tuple::tuple<usize, isize, isize>,
            > {
                validity: $val.validity,
                value: crate::lib::tuple::tuple::<usize, isize, isize>::new(),
            };
        }
        ($tmp4, $tmp5, $tmp6) = $val.value.parts();
    };
}
pub(crate) use assign_or_return;

macro_rules! assign_or_return_2 {
    ($val:expr, $tmp2:expr, $tmp3:expr, $tmp4:expr) => {
        if !matches!($val.validity, crate::tools::debug_helper::debug_helper::MemoryAccessResult::Ok) {
            return crate::tools::debug_helper::debug_helper_internal::Value::<
                crate::lib::tuple::tuple<usize, isize, isize>,
            > {
                validity: $val.validity,
                value: crate::lib::tuple::tuple::<usize, isize, isize>::new(),
            };
        }
        ($tmp2, $tmp3, $tmp4) = $val.value.parts();
    };
}
pub(crate) use assign_or_return_2;

#[inline]
pub unsafe fn change_int32_to_int_ptr(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    i: i32,
) -> Value<isize> {
    Value::<isize> { validity: MemoryAccessResult::Ok, value: i as isize }
}

#[inline]
pub unsafe fn change_uint32_to_word(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    u: u32,
) -> Value<usize> {
    Value::<usize> { validity: MemoryAccessResult::Ok, value: u as usize }
}

#[inline]
pub unsafe fn int_ptr_mul(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    a: isize,
    b: isize,
) -> Value<isize> {
    Value::<isize> { validity: MemoryAccessResult::Ok, value: a.wrapping_mul(b) }
}

#[inline]
pub unsafe fn signed(accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>, u: usize) -> Value<isize> {
    Value::<isize> { validity: MemoryAccessResult::Ok, value: u as isize }
}

#[inline]
pub unsafe fn smi_untag(accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>, s_t: usize) -> Value<i32> {
    let s = TaggedSmi::with_ptr(s_t);
    Value::<i32> { validity: MemoryAccessResult::Ok, value: s.value() }
}

#[inline]
pub unsafe fn constexpr_integer_literal_to_intptr(
    accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    i: IntegerLiteral,
) -> isize {
    i.to_isize()
}
