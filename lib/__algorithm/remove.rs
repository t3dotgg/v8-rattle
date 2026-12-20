//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove.h

use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__algorithm::find::{
    find_0bf9, find_1e5c, find_82da, find___wrap_iter_Job_ptr_ptr_Job_ptr, find_af0d, find_effb,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AllocationObserver_ptr_ptr, __wrap_iter_Job_ptr_ptr, __wrap_iter_MoveListener_ptr_ptr,
    __wrap_iter_Sampler_ptr_ptr, __wrap_iter_String16_ptr, __wrap_iter_dceb,
    op_eq___wrap_iter_AllocationObserver_ptr_ptr_ref, op_eq___wrap_iter_Job_ptr_ptr_ref,
    op_eq___wrap_iter_MoveListener_ptr_ptr_ref, op_eq___wrap_iter_Sampler_ptr_ptr_ref,
    op_eq___wrap_iter_String16_ptr_ref, op_eq___wrap_iter_dceb_ref,
};
use crate::src::heap::cppgc_internal::heap_base::MoveListener;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::inspector::string_16::String16;
use crate::src::libsampler::sampler::Sampler;

#[inline]
pub unsafe fn remove_1ec1(
    mut __first: __wrap_iter_MoveListener_ptr_ptr,
    __last: __wrap_iter_MoveListener_ptr_ptr,
    __value: *const *mut MoveListener,
) -> __wrap_iter_MoveListener_ptr_ptr {
    __first = find_82da(__first, __last, __value);
    if !op_eq___wrap_iter_MoveListener_ptr_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_MoveListener_ptr_ptr::op_inc(&raw mut i) as *const __wrap_iter_MoveListener_ptr_ptr;
            op_eq___wrap_iter_MoveListener_ptr_ptr_ref(*p_1, __last)
        } {
            if *i.op_deref() != *__value {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter_MoveListener_ptr_ptr::op_inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_e598(
    mut __first: __wrap_iter_AllocationObserver_ptr_ptr,
    __last: __wrap_iter_AllocationObserver_ptr_ptr,
    __value: *const *mut rt::c_void,
) -> __wrap_iter_AllocationObserver_ptr_ptr {
    __first = find_effb(__first, __last, __value);
    if !op_eq___wrap_iter_AllocationObserver_ptr_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_AllocationObserver_ptr_ptr::op_inc(&raw mut i)
                as *const __wrap_iter_AllocationObserver_ptr_ptr;
            op_eq___wrap_iter_AllocationObserver_ptr_ptr_ref(*p_1, __last)
        } {
            if !(*i.op_deref()).is_null() {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter_AllocationObserver_ptr_ptr::op_inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_0cb3(
    mut __first: __wrap_iter_dceb,
    __last: __wrap_iter_dceb,
    __value: *const *mut HeapObjectAllocationTracker,
) -> __wrap_iter_dceb {
    __first = find_0bf9(__first, __last, __value);
    if !op_eq___wrap_iter_dceb_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_dceb::op_inc(&raw mut i) as *const __wrap_iter_dceb;
            op_eq___wrap_iter_dceb_ref(*p_1, __last)
        } {
            if *i.op_deref() != *__value {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter_dceb::op_inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove___wrap_iter_Job_ptr_ptr_Job_ptr(
    mut __first: __wrap_iter_Job_ptr_ptr,
    __last: __wrap_iter_Job_ptr_ptr,
    __value: *const *mut LazyCompileDispatcher_Job,
) -> __wrap_iter_Job_ptr_ptr {
    __first = find___wrap_iter_Job_ptr_ptr_Job_ptr(__first, __last, __value);
    if !op_eq___wrap_iter_Job_ptr_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_Job_ptr_ptr::op_inc(&raw mut i) as *const __wrap_iter_Job_ptr_ptr;
            op_eq___wrap_iter_Job_ptr_ptr_ref(*p_1, __last)
        } {
            if *i.op_deref() != *__value {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter_Job_ptr_ptr::op_inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_9572(
    mut __first: __wrap_iter_Sampler_ptr_ptr,
    __last: __wrap_iter_Sampler_ptr_ptr,
    __value: *const *mut Sampler,
) -> __wrap_iter_Sampler_ptr_ptr {
    __first = find_af0d(__first, __last, __value);
    if !op_eq___wrap_iter_Sampler_ptr_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_Sampler_ptr_ptr::op_inc(&raw mut i) as *const __wrap_iter_Sampler_ptr_ptr;
            op_eq___wrap_iter_Sampler_ptr_ptr_ref(*p_1, __last)
        } {
            if *i.op_deref() != *__value {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter_Sampler_ptr_ptr::op_inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_f599(
    mut __first: __wrap_iter_String16_ptr,
    __last: __wrap_iter_String16_ptr,
    __value: *const String16,
) -> __wrap_iter_String16_ptr {
    __first = find_1e5c(__first, __last, __value);
    if !op_eq___wrap_iter_String16_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_String16_ptr::op_inc(&raw mut i) as *const __wrap_iter_String16_ptr;
            op_eq___wrap_iter_String16_ptr_ref(*p_1, __last)
        } {
            if !String16::op_eq(i.op_deref(), __value) {
                String16::v8_inspector_op_assign_String16_ref_3cee2(__first.op_deref(), i.op_deref());
                __wrap_iter_String16_ptr::op_inc(&raw mut __first);
            }
        }
    }
    __first
}
