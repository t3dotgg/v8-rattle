// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/thread.h

use crate::imports::{__throw_system_error, construct_14};
use crate::lib::functional::__bind_front_t;
use crate::lib::future::__async_assoc_state;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::{__libcpp_thread_create, __thread_proxy, __thread_proxy_2, __thread_struct, thread};
use crate::lib::tuple::TupleThreadStructMember;
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleThreadStructMemberBindFrontT, TupleThreadStructTestBodyClosure, TupleThreadStructTestBodyClosure_2,
    TupleThreadStructTestBodyClosure_3, TupleThreadStructTestBodyClosure_4, TupleThreadStructTestBodyClosure_5,
    TupleThreadStructTestBodyClosure_6,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::RuntimeWatchdog;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __thread_proxy_plain(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructTestBodyClosure, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_2(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructTestBodyClosure_2, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_3(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructTestBodyClosure_3, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_4(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructTestBodyClosure_4, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_5(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructTestBodyClosure_5, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_6(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructTestBodyClosure_6, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_7(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructMemberBindFrontT, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_8(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy_2::<rt::MemberFn, Ptr<__async_assoc_state>>(Ptr::new(p0)).raw()
}

impl thread {
    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        &self,
        __f: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>, p = unique_ptr::<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure>()).cast::<TupleThreadStructTestBodyClosure>(), TupleThreadStructTestBodyClosure::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        &self,
        __f: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_2>()).cast::<TupleThreadStructTestBodyClosure_2>(), TupleThreadStructTestBodyClosure_2::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_2), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        &self,
        __f: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_3>()).cast::<TupleThreadStructTestBodyClosure_3>(), TupleThreadStructTestBodyClosure_3::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_3), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        &self,
        __f: Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_4>()).cast::<TupleThreadStructTestBodyClosure_4>(), TupleThreadStructTestBodyClosure_4::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_4), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        &self,
        __f: Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_5>()).cast::<TupleThreadStructTestBodyClosure_5>(), TupleThreadStructTestBodyClosure_5::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_5), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        &self,
        __f: Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_6>()).cast::<TupleThreadStructTestBodyClosure_6>(), TupleThreadStructTestBodyClosure_6::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_6), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_member_bind_front_t(&self, __f: Ptr<__bind_front_t<Ptr<RuntimeWatchdog>>>) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>, p = unique_ptr::<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructMemberBindFrontT>()).cast::<TupleThreadStructMemberBindFrontT>(), TupleThreadStructMemberBindFrontT::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_7), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_member(&self, __f: Ptr<rt::MemberFn>, __args: Ptr<Ptr<__async_assoc_state>>) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructMember, default_delete<TupleThreadStructMember>>, p = unique_ptr::<TupleThreadStructMember, default_delete<TupleThreadStructMember>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructMember>()).cast::<TupleThreadStructMember>(), TupleThreadStructMember::with_3_values_0_member(tsp.p(), __f, __args))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_8), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
