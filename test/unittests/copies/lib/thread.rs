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

use crate::imports::{__thread_local_data, __throw_system_error, construct_14};
use crate::lib::thread;
use crate::lib::functional::__bind_front_t;
use crate::lib::future::__async_assoc_state;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::{__libcpp_thread_create, __thread_specific_ptr, __thread_struct};
use crate::lib::tuple::{TupleMemberPtr, TupleThreadStructMember, get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::type_traits::__invoke_ptr;
use crate::lib::utility::{__integer_sequence_0, __integer_sequence_2};
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleThreadStructMemberBindFrontT, TupleThreadStructTestBodyClosure, TupleThreadStructTestBodyClosure_2,
    TupleThreadStructTestBodyClosure_3, TupleThreadStructTestBodyClosure_4, TupleThreadStructTestBodyClosure_5,
    TupleThreadStructTestBodyClosure_6, get_mut_member_0, get_mut_member_1, get_mut_test_body_closure_0,
    get_mut_test_body_closure_0_2, get_mut_test_body_closure_0_3, get_mut_test_body_closure_0_4,
    get_mut_test_body_closure_0_5, get_mut_test_body_closure_0_6,
};
use crate::test_::unittests::copies::lib::type_traits::__invoke_member;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::RuntimeWatchdog;

#[inline]
pub unsafe fn __thread_execute_bind_front_t(__t: *mut TupleThreadStructMemberBindFrontT, p2: __integer_sequence_0) {
    __invoke_member(get_mut_member_1(__t));
}

#[inline]
pub unsafe fn __thread_execute(__t: *mut TupleThreadStructMember, p2: __integer_sequence_2) {
    __invoke_ptr::<__async_assoc_state>(
        get_mut_1::<unique_ptr<__thread_struct, default_delete<__thread_struct>>, rt::MemberFn, *mut __async_assoc_state>(
            __t,
        ),
        *get_mut_2_2::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            rt::MemberFn,
            *mut __async_assoc_state,
        >(__t),
    );
}

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>, p = unique_ptr::<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>::with_p(__vp as *mut TupleThreadStructTestBodyClosure));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_test_body_closure_0(p.get())),
    );
    thread::__thread_execute::<
        TupleThreadStructTestBodyClosure,
        ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    >(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_2(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>::with_p(__vp as *mut TupleThreadStructTestBodyClosure_2));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_test_body_closure_0_2(p.get())),
    );
    thread::__thread_execute::<
        TupleThreadStructTestBodyClosure_2,
        ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    >(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_3(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>::with_p(__vp as *mut TupleThreadStructTestBodyClosure_3));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_test_body_closure_0_3(p.get())),
    );
    thread::__thread_execute::<
        TupleThreadStructTestBodyClosure_3,
        ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    >(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_4(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>::with_p(__vp as *mut TupleThreadStructTestBodyClosure_4));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_test_body_closure_0_4(p.get())),
    );
    thread::__thread_execute::<
        TupleThreadStructTestBodyClosure_4,
        ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
    >(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_5(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>::with_p(__vp as *mut TupleThreadStructTestBodyClosure_5));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_test_body_closure_0_5(p.get())),
    );
    thread::__thread_execute::<
        TupleThreadStructTestBodyClosure_5,
        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    >(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_6(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>::with_p(__vp as *mut TupleThreadStructTestBodyClosure_6));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_test_body_closure_0_6(p.get())),
    );
    thread::__thread_execute::<
        TupleThreadStructTestBodyClosure_6,
        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
    >(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_7(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>, p = unique_ptr::<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>::with_p(__vp as *mut TupleThreadStructMemberBindFrontT));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_member_0(p.get())),
    );
    __thread_execute_bind_front_t(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_8(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructMember, default_delete<TupleThreadStructMember>>, p = unique_ptr::<TupleThreadStructMember, default_delete<TupleThreadStructMember>>::with_p(__vp as *mut TupleThreadStructMember));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_0::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            rt::MemberFn,
            *mut __async_assoc_state,
        >(p.get())),
    );
    __thread_execute(p.get(), rt::zeroed!(__integer_sequence_2));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread::thread {
    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>, p = unique_ptr::<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure>()) as *mut TupleThreadStructTestBodyClosure, TupleThreadStructTestBodyClosure::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructTestBodyClosure, default_delete<TupleThreadStructTestBodyClosure>>::release(
                &raw mut p,
            );
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_2(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_2>()) as *mut TupleThreadStructTestBodyClosure_2, TupleThreadStructTestBodyClosure_2::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_2), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructTestBodyClosure_2, default_delete<TupleThreadStructTestBodyClosure_2>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_3(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_3>()) as *mut TupleThreadStructTestBodyClosure_3, TupleThreadStructTestBodyClosure_3::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_3), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructTestBodyClosure_3, default_delete<TupleThreadStructTestBodyClosure_3>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_4(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_4>()) as *mut TupleThreadStructTestBodyClosure_4, TupleThreadStructTestBodyClosure_4::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_4), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructTestBodyClosure_4, default_delete<TupleThreadStructTestBodyClosure_4>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_5(
        this: *mut Self,
        __f: *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_5>()) as *mut TupleThreadStructTestBodyClosure_5, TupleThreadStructTestBodyClosure_5::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_5), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructTestBodyClosure_5, default_delete<TupleThreadStructTestBodyClosure_5>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure_6(
        this: *mut Self,
        __f: *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>, p = unique_ptr::<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructTestBodyClosure_6>()) as *mut TupleThreadStructTestBodyClosure_6, TupleThreadStructTestBodyClosure_6::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_6), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructTestBodyClosure_6, default_delete<TupleThreadStructTestBodyClosure_6>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_member_bind_front_t(
        this: *mut Self,
        __f: *mut __bind_front_t<*mut RuntimeWatchdog, TupleMemberPtr<*mut RuntimeWatchdog>>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>, p = unique_ptr::<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructMemberBindFrontT>()) as *mut TupleThreadStructMemberBindFrontT, TupleThreadStructMemberBindFrontT::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_7), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructMemberBindFrontT, default_delete<TupleThreadStructMemberBindFrontT>>::release(
                &raw mut p,
            );
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_member(this: *mut Self, __f: *mut rt::MemberFn, __args: *mut *mut __async_assoc_state) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructMember, default_delete<TupleThreadStructMember>>, p = unique_ptr::<TupleThreadStructMember, default_delete<TupleThreadStructMember>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructMember>()) as *mut TupleThreadStructMember, TupleThreadStructMember::with_3_u_member(&raw mut tsp, __f, __args))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_8), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructMember, default_delete<TupleThreadStructMember>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
