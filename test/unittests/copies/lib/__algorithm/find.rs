// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::lib::__algorithm::find::__find_generic_Lambda;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_4682f, __Cr___rewrap_iter_T_T_75_b84a3,
    __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::cwchar::__constexpr_wmemchr_i32_ptr;
use crate::src::copies::lib::__algorithm::find::__find_i32_i32___identity_0;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::test_::unittests::copies::include::cppgc::member::op_eq_GCed_a9de;
use crate::test_::unittests::copies::lib::__algorithm::find_if::{
    __find_if_1573, __find_if_d3d2, __find_if_void_ptr_ptr_37dc,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;

/// generic implementation
#[inline]
pub unsafe fn __find_generic_571b(
    __first: *const BasicMember_const_GCed_a77d,
    __last: *const BasicMember_const_GCed_a77d,
    __value: *const *const GCed,
    __proj: __identity,
) -> *const BasicMember_const_GCed_a77d {
    __find_if_1573(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const BasicMember_const_GCed_a77d, *const GCed> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_dab2(
    __first: *const *mut HeapBase,
    __last: *const *mut HeapBase,
    __value: *const *const HeapBase,
    __proj: __identity,
) -> *const *mut HeapBase {
    __find_if_d3d2(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const *mut HeapBase, *const HeapBase> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_void_ptr_ptr_71be(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *const rt::c_void,
    __proj: __identity,
) -> *mut *mut rt::c_void {
    __find_if_void_ptr_ptr_37dc(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut *mut rt::c_void, *const rt::c_void> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

impl __find_generic_Lambda<*const BasicMember_const_GCed_a77d, *const GCed> {
    #[inline]
    pub unsafe fn call_352f(this: *const Self, __val: *const BasicMember_const_GCed_a77d) -> bool {
        op_eq_GCed_a9de(__val, *(*this).__value)
    }
}

#[inline]
pub unsafe fn __find_8ed3(
    __first: *const BasicMember_const_GCed_a77d,
    __last: *const BasicMember_const_GCed_a77d,
    __value: *const *const GCed,
    __proj: __identity,
) -> *const BasicMember_const_GCed_a77d {
    __find_generic_571b(__first, __last, __value, __proj)
}

/// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_const_i32_i32___identity_0(
    __first: *const i32,
    __last: *const i32,
    __value: i32,
    p4: __identity,
) -> *const i32 {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_wmemchr_i32_ptr(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_a0f7(
    __first: *const *mut HeapBase,
    __last: *const *mut HeapBase,
    __value: *const *const HeapBase,
    p4: __identity,
) -> *const *mut HeapBase {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_dab2(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __find_void_ptr_db43(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *const rt::c_void,
    p4: __identity,
) -> *mut *mut rt::c_void {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __find_generic_void_ptr_ptr_71be(__first, __last, __value, proj)
}

/// public API
#[inline]
pub unsafe fn find_i32_ptr_i32(__first: *mut i32, __last: *mut i32, __value: i32) -> *mut i32 {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_3dc93::<i32>(
        __first,
        __find_i32_i32___identity_0(
            __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_4e11(
    __first: __wrap_iter<*const BasicMember_const_GCed_a77d>,
    __last: __wrap_iter<*const BasicMember_const_GCed_a77d>,
    __value: *const *const GCed,
) -> __wrap_iter<*const BasicMember_const_GCed_a77d> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<BasicMember_const_GCed_a77d>(
        __first,
        __find_8ed3(
            __Cr___unwrap_iter_T_62_94129::<*const BasicMember_const_GCed_a77d>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const BasicMember_const_GCed_a77d>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_const_i32_ptr_i32(
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: i32,
) -> __wrap_iter<*const i32> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<i32>(
        __first,
        __find_const_i32_i32___identity_0(
            __Cr___unwrap_iter_T_62_94129::<*const i32>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const i32>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_b676(
    __first: __wrap_iter<*const *mut HeapBase>,
    __last: __wrap_iter<*const *mut HeapBase>,
    __value: *const *const HeapBase,
) -> __wrap_iter<*const *mut HeapBase> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<*mut HeapBase>(
        __first,
        __find_a0f7(
            __Cr___unwrap_iter_T_62_94129::<*const *mut HeapBase>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const *mut HeapBase>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_51e2(
    __first: __wrap_iter<*mut *mut rt::c_void>,
    __last: __wrap_iter<*mut *mut rt::c_void>,
    __value: *const *const rt::c_void,
) -> __wrap_iter<*mut *mut rt::c_void> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<*mut rt::c_void>(
        __first,
        __find_void_ptr_db43(
            __Cr___unwrap_iter_T_62_94129::<*mut *mut rt::c_void>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut *mut rt::c_void>(__last),
            __value,
            proj,
        ),
    )
}
