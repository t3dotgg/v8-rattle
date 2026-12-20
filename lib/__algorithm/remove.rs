//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove.h

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::src::copies::lib::__algorithm::find::{find_1e5c, find_effb};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::inspector::string_16::String16;

#[inline]
pub unsafe fn remove<T: Copy>(
    mut __first: __wrap_iter<*mut *mut T>,
    __last: __wrap_iter<*mut *mut T>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut T> {
    __first = __Cr_find_T_T_T_232_a6d55::<T>(__first, __last, __value);
    if !__Cr_op_eq_T_T_bc68b::<*mut T>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut *mut T>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut *mut T>;
            __Cr_op_eq_T_T_bc68b::<*mut T>(*p_1, __last)
        } {
            if *i.op_deref() != *__value {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut T>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_e598(
    mut __first: __wrap_iter<*mut *mut StatsCollector_AllocationObserver>,
    __last: __wrap_iter<*mut *mut StatsCollector_AllocationObserver>,
    __value: *const *mut rt::c_void,
) -> __wrap_iter<*mut *mut StatsCollector_AllocationObserver> {
    __first = find_effb(__first, __last, __value);
    if !__Cr_op_eq_T_T_bc68b::<*mut StatsCollector_AllocationObserver>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut *mut StatsCollector_AllocationObserver>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut *mut StatsCollector_AllocationObserver>;
            __Cr_op_eq_T_T_bc68b::<*mut StatsCollector_AllocationObserver>(*p_1, __last)
        } {
            if !(*i.op_deref()).is_null() {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut StatsCollector_AllocationObserver>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_f599(
    mut __first: __wrap_iter<*mut String16>,
    __last: __wrap_iter<*mut String16>,
    __value: *const String16,
) -> __wrap_iter<*mut String16> {
    __first = find_1e5c(__first, __last, __value);
    if !__Cr_op_eq_T_T_bc68b::<String16>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut String16>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut String16>;
            __Cr_op_eq_T_T_bc68b::<String16>(*p_1, __last)
        } {
            if !String16::op_eq(i.op_deref(), __value) {
                String16::v8_inspector_op_assign_String16_ref_3cee2(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut String16>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}
