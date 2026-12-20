// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-property-iterator-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStoreInitializationMode};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Name, NewStringType, Number, String, WriteFlags, null};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::include::v8_typed_array::Uint8Array;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrDebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest,
    UniquePtrDebugPropertyIteratorTestSkipsIndicesOnArraysTest,
    UniquePtrDebugPropertyIteratorTestSkipsIndicesOnObjectsTest,
    UniquePtrDebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest,
    UniquePtrDebugPropertyIteratorTestWalksPrototypeChainTest, UniquePtrPropertyIterator, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::arraysize;
use crate::src::debug::debug_interface::PropertyIterator;
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_mutrtcvoid;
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
pub struct DebugPropertyIteratorTestWalksPrototypeChainTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DebugPropertyIteratorTestWalksPrototypeChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let object = Object::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::create_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<13, 13>(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                rt::literal(b"own_property\0"),
                                NewStringType::Normal
                            )),
                            Local::<Value>::from_local_number(Number::make_i32(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                42
                            ))
                        )
                        .from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"object ->CreateDataProperty( context(), String::NewFromUtf8Literal(isolate(), \"own_property\"), Number::New(isolate(), 42)) .FromMaybe(false)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let prototype = Object::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::set_prototype(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local_object(prototype)
                        )
                        .from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->SetPrototype(context(), prototype).FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Object::create_data_property(
                            Local::<Object>::arrow(&raw const prototype),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<19, 19>(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                rt::literal(b"prototype_property\0"),
                                NewStringType::Normal
                            )),
                            Local::<Value>::from_local_number(Number::make_i32(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                21
                            ))
                        )
                        .from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"prototype ->CreateDataProperty(context(), String::NewFromUtf8Literal( isolate(), \"prototype_property\"), Number::New(isolate(), 21)) .FromMaybe(false)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::scoped!(
            UniquePtrPropertyIterator,
            iterator = PropertyIterator::create(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                object,
                false
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid(
                &raw mut gtest_ar,
                c"iterator".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const iterator,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let object_2 = iterator.arrow() as *const PropertyIterator;
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::done(
                        object_2 as *const DebugPropertyIterator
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_2 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_own(
                        object_2 as *mut DebugPropertyIterator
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
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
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
        rt::local!(name_buffer, [i8; 100]);
        let object_2 = iterator.arrow() as *const PropertyIterator;
        String::write_utf8(
            Local::<String>::arrow(&DebugPropertyIterator::name(object_2 as *const DebugPropertyIterator).as_string()),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            WriteFlags::NULL_TERMINATE as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 13], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"own_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    rt::literal(b"own_property\0"),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            name_buffer as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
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
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let object_3 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        DebugPropertyIterator::advance(object_3 as *mut DebugPropertyIterator).from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_3 = iterator.arrow() as *const PropertyIterator;
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::done(
                        object_3 as *const DebugPropertyIterator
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_3 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_own(
                        object_3 as *mut DebugPropertyIterator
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
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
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
        let object_3 = iterator.arrow() as *const PropertyIterator;
        String::write_utf8(
            Local::<String>::arrow(&DebugPropertyIterator::name(object_3 as *const DebugPropertyIterator).as_string()),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            WriteFlags::NULL_TERMINATE as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 13], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"own_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    rt::literal(b"own_property\0"),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            name_buffer as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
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
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let object_4 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        DebugPropertyIterator::advance(object_4 as *mut DebugPropertyIterator).from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_4 = iterator.arrow() as *const PropertyIterator;
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::done(
                        object_4 as *const DebugPropertyIterator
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_4 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_own(
                        object_4 as *mut DebugPropertyIterator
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
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        63,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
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
        let object_4 = iterator.arrow() as *const PropertyIterator;
        String::write_utf8(
            Local::<String>::arrow(&DebugPropertyIterator::name(object_4 as *const DebugPropertyIterator).as_string()),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            WriteFlags::NULL_TERMINATE as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 19], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"prototype_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    rt::literal(b"prototype_property\0"),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            name_buffer as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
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
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let object_5 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        DebugPropertyIterator::advance(object_5 as *mut DebugPropertyIterator).from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_5 = iterator.arrow() as *const PropertyIterator;
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::done(
                        object_5 as *const DebugPropertyIterator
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrDebugPropertyIteratorTestWalksPrototypeChainTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WalksPrototypeChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                22,
            ),
            UniquePtrDebugPropertyIteratorTestWalksPrototypeChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugPropertyIteratorTestWalksPrototypeChainTest>>(TestFactoryImplVtable::<DebugPropertyIteratorTestWalksPrototypeChainTest>::new_debug_property_iterator_test_walks_prototype_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTestWalksPrototypeChainTest {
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
            &raw const DEBUG_PROPERTY_ITERATOR_TEST_WALKS_PROTOTYPE_CHAIN_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct DebugPropertyIteratorTestWalksPrototypeChainTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub setup: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_WALKS_PROTOTYPE_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestWalksPrototypeChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTestWalksPrototypeChainTestVtable {
        destroy: DebugPropertyIteratorTestWalksPrototypeChainTest::destroy,
        delete: |p0| unsafe {
            DebugPropertyIteratorTestWalksPrototypeChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugPropertyIteratorTestWalksPrototypeChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static MAY_ACCESS: rt::Global<bool> = rt::Global::new(true);

pub unsafe fn access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    *MAY_ACCESS.p()
}

pub unsafe fn access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let object_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::set_access_check_callback(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
            Some(access_check_plain),
            Local::<Value>::new(),
        );
        let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const object_template),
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
                    assertion_result: AssertionResult::from_bool(
                        Object::create_data_property(
                            Local::<Object>::arrow(&raw const object),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<13, 13>(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                rt::literal(b"own_property\0"),
                                NewStringType::Normal
                            )),
                            Local::<Value>::from_local_number(Number::make_i32(
                                WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ),
                                42
                            ))
                        )
                        .from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"object ->CreateDataProperty( context(), String::NewFromUtf8Literal(isolate(), \"own_property\"), Number::New(isolate(), 42)) .FromMaybe(false)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::scoped!(
            UniquePtrPropertyIterator,
            iterator = PropertyIterator::create(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                object,
                false
            )
        );
        *MAY_ACCESS.p() = false;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid(
                &raw mut gtest_ar,
                c"iterator".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const iterator,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let object_2 = iterator.arrow() as *const PropertyIterator;
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::done(
                        object_2 as *const DebugPropertyIterator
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_2 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_own(
                        object_2 as *mut DebugPropertyIterator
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
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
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
        rt::local!(name_buffer, [i8; 100]);
        let object_2 = iterator.arrow() as *const PropertyIterator;
        String::write_utf8(
            Local::<String>::arrow(&DebugPropertyIterator::name(object_2 as *const DebugPropertyIterator).as_string()),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            WriteFlags::NULL_TERMINATE as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 13], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"own_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    rt::literal(b"own_property\0"),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            name_buffer as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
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
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let object_3 = iterator.arrow();
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        DebugPropertyIterator::advance(object_3 as *mut DebugPropertyIterator).from_maybe(&false)
                    ),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let object_3 = iterator.arrow() as *const PropertyIterator;
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DebugPropertyIterator::done(
                        object_3 as *const DebugPropertyIterator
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_doest_walks_prototype_chain_if_inaccesible_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoestWalksPrototypeChainIfInaccesible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                80,
            ),
            UniquePtrDebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest>>(TestFactoryImplVtable::<DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest>::new_debug_property_iterator_test_doest_walks_prototype_chain_if_inaccesible_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest {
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
            &raw const DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
pub struct DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub setup: unsafe fn(
        *mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTestVtable {
        destroy: DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest::destroy,
        delete: |p0| unsafe {
            DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestSkipsIndicesOnArraysTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DebugPropertyIteratorTestSkipsIndicesOnArraysTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let mut elements: [Local<Value>; 2] = [Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 21)), Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 42))];
        let array = Array::make_value(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut elements as *mut Local<Value>,
            arraysize!(elements),
        );
        rt::scoped!(
            UniquePtrPropertyIterator,
            iterator = PropertyIterator::create(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Object>::from_local_array(array),
                true
            )
        );
        while !{
            let object = iterator.arrow() as *const PropertyIterator;
            DebugPropertyIterator::done(object as *const DebugPropertyIterator)
        } {
            {
                let object = iterator.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_array_index(
                            object as *mut DebugPropertyIterator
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            121,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->is_array_index()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                let object = iterator.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            DebugPropertyIterator::advance(object as *mut DebugPropertyIterator).from_maybe(&false)
                        ),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            122,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_skips_indices_on_arrays_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugPropertyIteratorTestSkipsIndicesOnArraysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SkipsIndicesOnArrays".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrDebugPropertyIteratorTestSkipsIndicesOnArraysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugPropertyIteratorTestSkipsIndicesOnArraysTest>>(TestFactoryImplVtable::<DebugPropertyIteratorTestSkipsIndicesOnArraysTest>::new_debug_property_iterator_test_skips_indices_on_arrays_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTestSkipsIndicesOnArraysTest {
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
            &raw const DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct DebugPropertyIteratorTestSkipsIndicesOnArraysTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub setup: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestSkipsIndicesOnArraysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTestSkipsIndicesOnArraysTestVtable {
        destroy: DebugPropertyIteratorTestSkipsIndicesOnArraysTest::destroy,
        delete: |p0| unsafe {
            DebugPropertyIteratorTestSkipsIndicesOnArraysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugPropertyIteratorTestSkipsIndicesOnArraysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestSkipsIndicesOnObjectsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DebugPropertyIteratorTestSkipsIndicesOnObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let mut names: [Local<Name>; 2] = [Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<3, 3>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"42\0"), NewStringType::Normal)), Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<2, 2>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"x\0"), NewStringType::Normal))];
        let mut values: [Local<Value>; size_of::<[i8; 2]>()] = [Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 42)), Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 21))];
        let object = Object::make_with_prototype_or_null(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<Value>::from_local_primitive(null(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))),
            &raw mut names as *mut Local<Name>,
            &raw mut values as *mut Local<Value>,
            arraysize!(names),
        );
        rt::scoped!(
            UniquePtrPropertyIterator,
            iterator = PropertyIterator::create(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                object,
                true
            )
        );
        while !{
            let object_2 = iterator.arrow() as *const PropertyIterator;
            DebugPropertyIterator::done(object_2 as *const DebugPropertyIterator)
        } {
            {
                let object_2 = iterator.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_array_index(
                            object_2 as *mut DebugPropertyIterator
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            142,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->is_array_index()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                let object_2 = iterator.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            DebugPropertyIterator::advance(object_2 as *mut DebugPropertyIterator).from_maybe(&false)
                        ),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            143,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_skips_indices_on_objects_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugPropertyIteratorTestSkipsIndicesOnObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SkipsIndicesOnObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrDebugPropertyIteratorTestSkipsIndicesOnObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugPropertyIteratorTestSkipsIndicesOnObjectsTest>>(TestFactoryImplVtable::<DebugPropertyIteratorTestSkipsIndicesOnObjectsTest>::new_debug_property_iterator_test_skips_indices_on_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTestSkipsIndicesOnObjectsTest {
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
            &raw const DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct DebugPropertyIteratorTestSkipsIndicesOnObjectsTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub setup: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestSkipsIndicesOnObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTestSkipsIndicesOnObjectsTestVtable {
        destroy: DebugPropertyIteratorTestSkipsIndicesOnObjectsTest::destroy,
        delete: |p0| unsafe {
            DebugPropertyIteratorTestSkipsIndicesOnObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugPropertyIteratorTestSkipsIndicesOnObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let buffer = ArrayBuffer::make_usize(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            (1024i32 * 1024) as usize,
            BackingStoreInitializationMode::ZeroInitialized,
        );
        let array =
            Uint8Array::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 0, (1024i32 * 1024) as usize);
        rt::scoped!(
            UniquePtrPropertyIterator,
            iterator = PropertyIterator::create(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Object>::from_local_uint8_array(array),
                true
            )
        );
        while !{
            let object = iterator.arrow() as *const PropertyIterator;
            DebugPropertyIterator::done(object as *const DebugPropertyIterator)
        } {
            {
                let object = iterator.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DebugPropertyIterator::is_array_index(
                            object as *mut DebugPropertyIterator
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            155,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->is_array_index()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                let object = iterator.arrow();
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            DebugPropertyIterator::advance(object as *mut DebugPropertyIterator).from_maybe(&false)
                        ),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size: 62,
                                _of: std::marker::PhantomData,
                            },
                            156,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_skips_indices_on_typed_arrays_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SkipsIndicesOnTypedArrays".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrDebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest>>(TestFactoryImplVtable::<DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest>::new_debug_property_iterator_test_skips_indices_on_typed_arrays_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest {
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
            &raw const DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
pub struct DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub setup:
        unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTestVtable {
        destroy: DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest::destroy,
        delete: |p0| unsafe {
            DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
