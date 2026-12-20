// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-value-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_primitive::{Integer, NewStringType, Number, String, Uint32};
use crate::include::v8_value::{TypecheckWitness, Value};
use crate::lib::memory::{UniquePtrValueTestToUint32Test, UniquePtrValueTestTypecheckWitnessTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestTypecheckWitnessTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ValueTestTypecheckWitnessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        let foo = String::new_from_utf8_literal_with_type::<4, 4>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        );
        let bar = String::new_from_utf8_literal_with_type::<4, 4>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"bar\0"),
            NewStringType::Normal,
        );
        rt::local!(
            witness = TypecheckWitness::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local_object(global)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(global)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local(foo)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        22,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(foo)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        TypecheckWitness::update(witness, Local::<Value>::from_local_object(global));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local_object(global)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        24,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(global)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local(foo)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(foo)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        TypecheckWitness::update(witness, Local::<Value>::from_local(foo));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local_object(global)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(global)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local(foo)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(foo)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TypecheckWitness::matches(
                        witness,
                        Local::<Value>::from_local(bar)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"witness.Matches(bar)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueTestTypecheckWitnessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TypecheckWitness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrValueTestTypecheckWitnessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueTestTypecheckWitnessTest>>(
                    TestFactoryImplVtable::<ValueTestTypecheckWitnessTest>::new_value_test_typecheck_witness_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueTestTypecheckWitnessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const VALUE_TEST_TYPECHECK_WITNESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestTypecheckWitnessTestVtable {
    pub destroy: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub delete: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub set_up: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub tear_down: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub test_body: unsafe fn(*mut ValueTestTypecheckWitnessTest),
    pub setup: unsafe fn(*mut ValueTestTypecheckWitnessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_TEST_TYPECHECK_WITNESS_TEST_VTABLE: rt::Const<(rt::VTable<ValueTestTypecheckWitnessTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueTestTypecheckWitnessTestVtable {
            destroy: ValueTestTypecheckWitnessTest::destroy,
            delete: |p0| unsafe {
                ValueTestTypecheckWitnessTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ValueTestTypecheckWitnessTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestToUint32Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ValueTestToUint32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let pos_smi = Local::<Value>::from_local_integer(Integer::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            42,
        ));
        let pos_uint32 = MaybeLocal::<Uint32>::to_local_checked(&mut Value::to_uint32(
            Local::<Value>::arrow(&raw const pos_smi),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_uint32(Local::<Uint32>::arrow(
                        &raw const pos_uint32
                    )
                        as *const Value)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pos_uint32->IsUint32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"42u".as_ptr(),
                c"pos_uint32->Value()".as_ptr(),
                &42,
                &Uint32::value(Local::<Uint32>::arrow(&raw const pos_uint32)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"42.0".as_ptr(),
                c"pos_uint32.As<Number>()->Value()".as_ptr(),
                &42.0,
                &Number::value(Local::<Number>::arrow(&pos_uint32.as_number())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"42u".as_ptr(),
                c"pos_smi->Uint32Value(context()).FromJust()".as_ptr(),
                &42,
                &Maybe::<u32>::from_just_mut(&mut Value::uint32_value(
                    Local::<Value>::arrow(&raw const pos_smi),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let neg_smi = Local::<Value>::from_local_integer(Integer::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            -37,
        ));
        let neg_uint32 = MaybeLocal::<Uint32>::to_local_checked(&mut Value::to_uint32(
            Local::<Value>::arrow(&raw const neg_smi),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_uint32(Local::<Uint32>::arrow(
                        &raw const neg_uint32
                    )
                        as *const Value)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        44,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"neg_uint32->IsUint32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4294967259u".as_ptr(),
                c"neg_uint32->Value()".as_ptr(),
                &4294967259,
                &Uint32::value(Local::<Uint32>::arrow(&raw const neg_uint32)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"4294967259.0".as_ptr(),
                c"neg_uint32.As<Number>()->Value()".as_ptr(),
                &4294967259.0,
                &Number::value(Local::<Number>::arrow(&neg_uint32.as_number())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4294967259u".as_ptr(),
                c"neg_smi->Uint32Value(context()).FromJust()".as_ptr(),
                &4294967259,
                &Maybe::<u32>::from_just_mut(&mut Value::uint32_value(
                    Local::<Value>::arrow(&raw const neg_smi),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let neg_str = Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"-37\0"),
            NewStringType::Normal,
        ));
        let str_uint32 = MaybeLocal::<Uint32>::to_local_checked(&mut Value::to_uint32(
            Local::<Value>::arrow(&raw const neg_str),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_uint32(Local::<Uint32>::arrow(
                        &raw const str_uint32
                    )
                        as *const Value)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str_uint32->IsUint32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4294967259u".as_ptr(),
                c"str_uint32->Value()".as_ptr(),
                &4294967259,
                &Uint32::value(Local::<Uint32>::arrow(&raw const str_uint32)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"4294967259.0".as_ptr(),
                c"str_uint32.As<Number>()->Value()".as_ptr(),
                &4294967259.0,
                &Number::value(Local::<Number>::arrow(&str_uint32.as_number())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4294967259u".as_ptr(),
                c"neg_str->Uint32Value(context()).FromJust()".as_ptr(),
                &4294967259,
                &Maybe::<u32>::from_just_mut(&mut Value::uint32_value(
                    Local::<Value>::arrow(&raw const neg_str),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VALUE_TEST_TO_UINT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_value_test_to_uint32_test_test_info() {
    *VALUE_TEST_TO_UINT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrValueTestToUint32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ToUint32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-value-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrValueTestToUint32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ValueTestToUint32Test>>(TestFactoryImplVtable::<
                    ValueTestToUint32Test,
                >::new_value_test_to_uint32_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ValueTestToUint32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const VALUE_TEST_TO_UINT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueTestToUint32TestVtable {
    pub destroy: unsafe fn(*mut ValueTestToUint32Test),
    pub delete: unsafe fn(*mut ValueTestToUint32Test),
    pub set_up: unsafe fn(*mut ValueTestToUint32Test),
    pub tear_down: unsafe fn(*mut ValueTestToUint32Test),
    pub test_body: unsafe fn(*mut ValueTestToUint32Test),
    pub setup: unsafe fn(*mut ValueTestToUint32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VALUE_TEST_TO_UINT32_TEST_VTABLE: rt::Const<(rt::VTable<ValueTestToUint32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueTestToUint32TestVtable {
            destroy: ValueTestToUint32Test::destroy,
            delete: |p0| unsafe {
                ValueTestToUint32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ValueTestToUint32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
