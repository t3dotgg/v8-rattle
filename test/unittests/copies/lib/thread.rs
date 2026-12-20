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
use crate::lib::functional::__bind_front_t;
use crate::lib::future::__async_assoc_state;
use crate::lib::memory::{
    UniquePtrThreadStruct, UniquePtrThreadStructUniquePtrTupleMember,
    UniquePtrThreadStructUniquePtrTupleMemberBindFrontT, UniquePtrThreadStructUniquePtrTupleTestBodyClosure,
    UniquePtrThreadStructUniquePtrTupleTestBodyClosure_2, UniquePtrThreadStructUniquePtrTupleTestBodyClosure_3,
    UniquePtrThreadStructUniquePtrTupleTestBodyClosure_4, UniquePtrThreadStructUniquePtrTupleTestBodyClosure_5,
    UniquePtrThreadStructUniquePtrTupleTestBodyClosure_6,
};
use crate::lib::thread::{__libcpp_thread_create, __thread_execute, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::tuple::{
    TupleMember, TupleMemberBindFrontT, get_0_3, get_0_tuple_ref, get_1_2, get_1_tuple_ref, get_2_2, tuple_2,
};
use crate::lib::type_traits::__invoke_ptr;
use crate::lib::utility::{IntegerSequence0_1, IntegerSequence0_3};
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
};
use crate::test_::unittests::copies::lib::type_traits::__invoke_member;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::RuntimeWatchdog;

#[inline]
pub unsafe fn __thread_execute_member___bind_front_t(__t: *mut TupleMemberBindFrontT, p2: IntegerSequence0_3) {
    __invoke_member(get_1_tuple_ref::<UniquePtrThreadStruct, __bind_front_t<*mut RuntimeWatchdog>>(__t));
}

#[inline]
pub unsafe fn __thread_execute_member(__t: *mut TupleMember, p2: IntegerSequence0_1) {
    __invoke_ptr::<__async_assoc_state>(
        get_1_2::<UniquePtrThreadStruct, rt::MemberFn, *mut __async_assoc_state>(__t),
        *get_2_2::<UniquePtrThreadStruct, rt::MemberFn, *mut __async_assoc_state>(__t),
    );
}

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleTestBodyClosure,
        p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure::with_p(
            __vp as *mut tuple_2<
                UniquePtrThreadStruct,
                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
            >
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<
            UniquePtrThreadStruct,
            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
        >(p.get())),
    );
    __thread_execute::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4>(
        p.get(),
        rt::zeroed!(IntegerSequence0_3),
    );
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_2(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleTestBodyClosure_2,
        p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_2::with_p(
            __vp as *mut tuple_2<
                UniquePtrThreadStruct,
                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
            >
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<
            UniquePtrThreadStruct,
            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
        >(p.get())),
    );
    __thread_execute::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2>(
        p.get(),
        rt::zeroed!(IntegerSequence0_3),
    );
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_3(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleTestBodyClosure_3,
        p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_3::with_p(
            __vp as *mut tuple_2<
                UniquePtrThreadStruct,
                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
            >
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<
            UniquePtrThreadStruct,
            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
        >(p.get())),
    );
    __thread_execute::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3>(
        p.get(),
        rt::zeroed!(IntegerSequence0_3),
    );
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_4(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleTestBodyClosure_4,
        p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_4::with_p(
            __vp as *mut tuple_2<
                UniquePtrThreadStruct,
                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
            >
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<
            UniquePtrThreadStruct,
            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
        >(p.get())),
    );
    __thread_execute::<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5>(
        p.get(),
        rt::zeroed!(IntegerSequence0_3),
    );
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_5(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleTestBodyClosure_5,
        p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_5::with_p(
            __vp as *mut tuple_2<
                UniquePtrThreadStruct,
                ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
            >
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<
            UniquePtrThreadStruct,
            ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
        >(p.get())),
    );
    __thread_execute::<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure>(
        p.get(),
        rt::zeroed!(IntegerSequence0_3),
    );
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_6(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleTestBodyClosure_6,
        p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_6::with_p(
            __vp as *mut tuple_2<
                UniquePtrThreadStruct,
                ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
            >
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<
            UniquePtrThreadStruct,
            ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
        >(p.get())),
    );
    __thread_execute::<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2>(
        p.get(),
        rt::zeroed!(IntegerSequence0_3),
    );
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_7(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleMemberBindFrontT,
        p = UniquePtrThreadStructUniquePtrTupleMemberBindFrontT::with_p(__vp as *mut TupleMemberBindFrontT)
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<UniquePtrThreadStruct, __bind_front_t<*mut RuntimeWatchdog>>(
            p.get(),
        )),
    );
    __thread_execute_member___bind_front_t(p.get(), rt::zeroed!(IntegerSequence0_3));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_8(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleMember,
        p = UniquePtrThreadStructUniquePtrTupleMember::with_p(__vp as *mut TupleMember)
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_3::<UniquePtrThreadStruct, rt::MemberFn, *mut __async_assoc_state>(
            p.get(),
        )),
    );
    __thread_execute_member(p.get(), rt::zeroed!(IntegerSequence0_1));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn construct_from_test_body_closure(
        this: *mut Self,
        __f: *mut ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure,
            p =
                UniquePtrThreadStructUniquePtrTupleTestBodyClosure::with_p(
                    rt::new_at(
                        rt::operator_new(size_of::<
                            tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
                            >,
                        >())
                            as *mut tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
                            >,
                        tuple_2::<
                            UniquePtrThreadStruct,
                            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
                        >::with_u_thread_struct(&raw mut tsp, __f)
                    )
                )
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure::release(&raw mut p);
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
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_2,
            p =
                UniquePtrThreadStructUniquePtrTupleTestBodyClosure_2::with_p(
                    rt::new_at(
                        rt::operator_new(size_of::<
                            tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
                            >,
                        >())
                            as *mut tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
                            >,
                        tuple_2::<
                            UniquePtrThreadStruct,
                            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
                        >::with_u_thread_struct(&raw mut tsp, __f)
                    )
                )
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_2), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_2::release(&raw mut p);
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
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_3,
            p =
                UniquePtrThreadStructUniquePtrTupleTestBodyClosure_3::with_p(
                    rt::new_at(
                        rt::operator_new(size_of::<
                            tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
                            >,
                        >())
                            as *mut tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
                            >,
                        tuple_2::<
                            UniquePtrThreadStruct,
                            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
                        >::with_u_thread_struct(&raw mut tsp, __f)
                    )
                )
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_3), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_3::release(&raw mut p);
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
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_4,
            p =
                UniquePtrThreadStructUniquePtrTupleTestBodyClosure_4::with_p(
                    rt::new_at(
                        rt::operator_new(size_of::<
                            tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
                            >,
                        >())
                            as *mut tuple_2<
                                UniquePtrThreadStruct,
                                ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
                            >,
                        tuple_2::<
                            UniquePtrThreadStruct,
                            ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_5,
                        >::with_u_thread_struct(&raw mut tsp, __f)
                    )
                )
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_4), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_4::release(&raw mut p);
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
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_5,
            p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_5::with_p(rt::new_at(
                rt::operator_new(size_of::<
                    tuple_2<
                        UniquePtrThreadStruct,
                        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
                    >,
                >())
                    as *mut tuple_2<
                        UniquePtrThreadStruct,
                        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
                    >,
                tuple_2::<
                    UniquePtrThreadStruct,
                    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
                >::with_u_thread_struct(&raw mut tsp, __f)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_5), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_5::release(&raw mut p);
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
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_6,
            p = UniquePtrThreadStructUniquePtrTupleTestBodyClosure_6::with_p(rt::new_at(
                rt::operator_new(size_of::<
                    tuple_2<
                        UniquePtrThreadStruct,
                        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
                    >,
                >())
                    as *mut tuple_2<
                        UniquePtrThreadStruct,
                        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
                    >,
                tuple_2::<
                    UniquePtrThreadStruct,
                    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
                >::with_u_thread_struct(&raw mut tsp, __f)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_6), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleTestBodyClosure_6::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_member___bind_front_t(
        this: *mut Self,
        __f: *mut __bind_front_t<*mut RuntimeWatchdog>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleMemberBindFrontT,
            p = UniquePtrThreadStructUniquePtrTupleMemberBindFrontT::with_p(rt::new_at(
                rt::operator_new(size_of::<TupleMemberBindFrontT>()) as *mut TupleMemberBindFrontT,
                TupleMemberBindFrontT::with_u_thread_struct(&raw mut tsp, __f)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_7), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleMemberBindFrontT::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_member(this: *mut Self, __f: *mut rt::MemberFn, __args: *mut *mut __async_assoc_state) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleMember,
            p = UniquePtrThreadStructUniquePtrTupleMember::with_p(rt::new_at(
                rt::operator_new(size_of::<TupleMember>()) as *mut TupleMember,
                TupleMember::with_u_member(&raw mut tsp, __f, __args)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_8), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleMember::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
