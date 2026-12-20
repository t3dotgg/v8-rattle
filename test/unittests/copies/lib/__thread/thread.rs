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

use crate::imports::{__Cr_ctor_93477, __thread_local_data, __throw_system_error};
use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_7d93_57d93, __Cr_unique_ptr_ca27_8ca27, unique_ptr_0152, unique_ptr_345d,
    unique_ptr___thread_struct, unique_ptr_aa6a, unique_ptr_c7c9, unique_ptr_d699, unique_ptr_e39d,
};
use crate::lib::__thread::support::pthread::__libcpp_thread_create;
use crate::lib::__thread::thread::{__thread_specific_ptr___thread_struct, __thread_struct, thread};
use crate::lib::__type_traits::invoke::__invoke_member_ref;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize_0, __integer_sequence_usize_0_1};
use crate::lib::future::__async_assoc_state_i32_bc60;
use crate::lib::tuple::{
    __Cr_get_T_1086_10293, __Cr_get_T_1086_98e19, tuple_2f34, tuple_551e, tuple_672b, tuple_706f, tuple_76ee,
    tuple_aa3a, tuple_e0f7, tuple_e960,
};
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
    ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_Lambda_ref_88_08675, __Cr___invoke_Lambda_Lambda_ref_88_31f58,
    __Cr___invoke_Lambda_Lambda_ref_88_3aef9, __Cr___invoke_Lambda_Lambda_ref_88_6e5b5,
    __Cr___invoke_Lambda_Lambda_ref_88_b3e6e, __Cr___invoke_Lambda_Lambda_ref_88_d54f1, __invoke_d232,
};
use crate::test_::unittests::copies::lib::tuple::{
    __tuple_impl_ca8d, get_0_0f92, get_0_282f, get_1_8831, get_1_9cda, get_2_9b14,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::Runtime_Watchdog;

#[inline]
pub unsafe fn __thread_execute_e84f(__t: *mut tuple_76ee, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_b3e6e(__Cr_get_T_1086_10293::<
        ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
    >(__t));
}

#[inline]
pub unsafe fn __thread_execute_1be3(__t: *mut tuple_672b, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_08675(__Cr_get_T_1086_10293::<
        ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
    >(__t));
}

#[inline]
pub unsafe fn __thread_execute_00be(__t: *mut tuple_e960, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_6e5b5(__Cr_get_T_1086_10293::<
        ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
    >(__t));
}

#[inline]
pub unsafe fn __thread_execute_28a3(__t: *mut tuple_706f, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_3aef9(__Cr_get_T_1086_10293::<
        ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
    >(__t));
}

#[inline]
pub unsafe fn __thread_execute_c9ed(__t: *mut tuple_aa3a, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_d54f1(__Cr_get_T_1086_10293::<
        ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    >(__t));
}

#[inline]
pub unsafe fn __thread_execute_b004(__t: *mut tuple_2f34, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_31f58(__Cr_get_T_1086_10293::<
        ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
    >(__t));
}

#[inline]
pub unsafe fn __thread_execute_39d7(__t: *mut tuple_551e, p2: __integer_sequence_usize_0) {
    __invoke_d232(get_1_9cda(__t));
}

#[inline]
pub unsafe fn __thread_execute_e24c(__t: *mut tuple_e0f7, p2: __integer_sequence_usize_0_1) {
    __invoke_member_ref::<__async_assoc_state_i32_bc60>(get_1_8831(__t), *get_2_9b14(__t));
}

pub unsafe fn __thread_proxy_7a4b(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = __Cr_unique_ptr_ca27_8ca27::new_165(__vp as *mut tuple_76ee);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
        >(p.get())),
    );
    __thread_execute_e84f(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_a3c9(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_c7c9::new_165(__vp as *mut tuple_672b);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
        >(p.get())),
    );
    __thread_execute_1be3(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_a157(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_d699::new_165(__vp as *mut tuple_e960);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
        >(p.get())),
    );
    __thread_execute_00be(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_1063(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_345d::new_165(__vp as *mut tuple_706f);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<
            ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
        >(p.get())),
    );
    __thread_execute_28a3(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_f6c2(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_0152::new_165(__vp as *mut tuple_aa3a);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<
            ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
        >(p.get())),
    );
    __thread_execute_c9ed(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_87fb(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_e39d::new_165(__vp as *mut tuple_2f34);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<
            ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
        >(p.get())),
    );
    __thread_execute_b004(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_22bb(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = __Cr_unique_ptr_7d93_57d93::new_165(__vp as *mut tuple_551e);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(get_0_0f92(p.get())),
    );
    __thread_execute_39d7(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_3bd4(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_aa6a::new_165(__vp as *mut tuple_e0f7);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(get_0_282f(p.get())),
    );
    __thread_execute_e24c(p.get(), rt::zeroed!(__integer_sequence_usize_0_1));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_eca1a(
        this: *mut Self,
        __f: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_745,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = __Cr_unique_ptr_ca27_8ca27::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_76ee>()) as *mut tuple_76ee,
            tuple_76ee::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_7a4b), p.get() as *mut rt::c_void);
        if ec == 0 {
            __Cr_unique_ptr_ca27_8ca27::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_d843e(
        this: *mut Self,
        __f: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_750,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_c7c9::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_672b>()) as *mut tuple_672b,
            tuple_672b::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_a3c9), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_c7c9::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_d9f71(
        this: *mut Self,
        __f: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_756,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_d699::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_e960>()) as *mut tuple_e960,
            tuple_e960::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_a157), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_d699::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_4199d(
        this: *mut Self,
        __f: *mut ApiWasmTest_WasmModuleCompilation_MultiThreaded_Test_TestBody_Lambda_762,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_345d::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_706f>()) as *mut tuple_706f,
            tuple_706f::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_1063), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_345d::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_39e51(
        this: *mut Self,
        __f: *mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_335,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_0152::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_aa3a>()) as *mut tuple_aa3a,
            tuple_aa3a::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_f6c2), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_0152::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_f9ffe(
        this: *mut Self,
        __f: *mut ConcurrentMarkingTest_WeakTableOnStackDuringConcurrentMarkingIsStrongified_Test_TestBody_Lambda_351,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_e39d::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_2f34>()) as *mut tuple_2f34,
            tuple_2f34::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_87fb), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_e39d::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn ctor_aed3(this: *mut Self, __f: *mut __bind_front_t<*mut Runtime_Watchdog, __tuple_impl_ca8d>) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = __Cr_unique_ptr_7d93_57d93::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_551e>()) as *mut tuple_551e,
            tuple_551e::new_5855(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_22bb), p.get() as *mut rt::c_void);
        if ec == 0 {
            __Cr_unique_ptr_7d93_57d93::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn ctor_member_12bd(
        this: *mut Self,
        __f: *mut rt::MemberFn,
        __args: *mut *mut __async_assoc_state_i32_bc60,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_aa6a::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_e0f7>()) as *mut tuple_e0f7,
            tuple_e0f7::new_54ec(&raw mut tsp, __f, __args),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_3bd4), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_aa6a::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
