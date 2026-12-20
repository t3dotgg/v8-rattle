// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-property-iterator-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, backing_store_initialization_mode};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Name, Null, Number, Primitive, String_, String__WriteFlags, new_string_type};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate};
use crate::include::v8_typed_array::Uint8Array;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_2700, unique_ptr_5fc4, unique_ptr_b00e, unique_ptr_c624, unique_ptr_e2d7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::debug::debug_interface::PropertyIterator;
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_b86a;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_WalksPrototypeChain_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_WalksPrototypeChain_Test_vtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTest_WalksPrototypeChain_Test),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTest_WalksPrototypeChain_Test),
    pub SetUp: unsafe fn(*mut DebugPropertyIteratorTest_WalksPrototypeChain_Test),
    pub TearDown: unsafe fn(*mut DebugPropertyIteratorTest_WalksPrototypeChain_Test),
    pub TestBody: unsafe fn(*mut DebugPropertyIteratorTest_WalksPrototypeChain_Test),
    pub Setup:
        unsafe fn(*mut DebugPropertyIteratorTest_WalksPrototypeChain_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugPropertyIteratorTest_WalksPrototypeChain_Test_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTest_WalksPrototypeChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTest_WalksPrototypeChain_Test_vtable {
        destroy: DebugPropertyIteratorTest_WalksPrototypeChain_Test::dtor,
        delete: |p0| unsafe {
            DebugPropertyIteratorTest_WalksPrototypeChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugPropertyIteratorTest_WalksPrototypeChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugPropertyIteratorTest_WalksPrototypeChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DebugPropertyIteratorTest_WalksPrototypeChain_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let object = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<13, 13>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"own_property".as_ptr() as *const [i8; 13],
                            new_string_type::kNormal,
                        )),
                        Local::<Value>::new_T_373::<Number>(Number::New_i32(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            42,
                        )),
                    )
                    .FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"object ->CreateDataProperty( context(), String::NewFromUtf8Literal(isolate(), \"own_property\"), Number::New(isolate(), 42)) .FromMaybe(false)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let prototype = Object::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::SetPrototype(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Value>::new_T_373::<Object>(prototype),
                    )
                    .FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object->SetPrototype(context(), prototype).FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const prototype),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<19, 19>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"prototype_property".as_ptr() as *const [i8; 19],
                            new_string_type::kNormal,
                        )),
                        Local::<Value>::new_T_373::<Number>(Number::New_i32(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            21,
                        )),
                    )
                    .FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"prototype ->CreateDataProperty(context(), String::NewFromUtf8Literal( isolate(), \"prototype_property\"), Number::New(isolate(), 21)) .FromMaybe(false)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        let mut iterator = PropertyIterator::Create(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            object,
            false,
        );
        let _iterator = rt::guard(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_b86a(
                &raw mut gtest_ar,
                c"iterator".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const iterator,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let this_16 = iterator.op_arrow() as *const PropertyIterator;
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::Done(
                    this_16 as *const DebugPropertyIterator,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let this_21 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_own(
                    this_21 as *mut DebugPropertyIterator,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        rt::local!(name_buffer, [i8; 100]);
        let this_26 = iterator.op_arrow() as *const PropertyIterator;
        String_::WriteUtf8(
            Local::<String_>::op_arrow(
                &DebugPropertyIterator::name(this_26 as *const DebugPropertyIterator)
                    .v8_As_const_432_fa655::<String_>(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_27, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                    &raw mut gtest_ar,
                    c"\"own_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    c"own_property".as_ptr() as *const [i8; 13],
                    {
                        string::ctor_0(t_27.p(), name_buffer as *const i8, rt::zeroed!(allocator<i8>));
                        t_27.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let this_31 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    DebugPropertyIterator::Advance(this_31 as *mut DebugPropertyIterator).FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, string);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let this_36 = iterator.op_arrow() as *const PropertyIterator;
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::Done(
                    this_36 as *const DebugPropertyIterator,
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
                return;
            }
        }
        {
            let this_41 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_own(
                    this_41 as *mut DebugPropertyIterator,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, string);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        let this_46 = iterator.op_arrow() as *const PropertyIterator;
        String_::WriteUtf8(
            Local::<String_>::op_arrow(
                &DebugPropertyIterator::name(this_46 as *const DebugPropertyIterator)
                    .v8_As_const_432_fa655::<String_>(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_47, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                    &raw mut gtest_ar,
                    c"\"own_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    c"own_property".as_ptr() as *const [i8; 13],
                    {
                        string::ctor_0(t_47.p(), name_buffer as *const i8, rt::zeroed!(allocator<i8>));
                        t_47.live()
                    },
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let this_51 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    DebugPropertyIterator::Advance(this_51 as *mut DebugPropertyIterator).FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_55, string);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_54.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_55.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_55.live()
                        }),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
                return;
            }
        }
        {
            let this_56 = iterator.op_arrow() as *const PropertyIterator;
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::Done(
                    this_56 as *const DebugPropertyIterator,
                )),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
                return;
            }
        }
        {
            let this_61 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_own(
                    this_61 as *mut DebugPropertyIterator,
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_65, string);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        63,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_65.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_65.live()
                        }),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        let this_66 = iterator.op_arrow() as *const PropertyIterator;
        String_::WriteUtf8(
            Local::<String_>::op_arrow(
                &DebugPropertyIterator::name(this_66 as *const DebugPropertyIterator)
                    .v8_As_const_432_fa655::<String_>(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_67, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<19>(
                    &raw mut gtest_ar,
                    c"\"prototype_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    c"prototype_property".as_ptr() as *const [i8; 19],
                    {
                        string::ctor_0(t_67.p(), name_buffer as *const i8, rt::zeroed!(allocator<i8>));
                        t_67.live()
                    },
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let this_71 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    DebugPropertyIterator::Advance(this_71 as *mut DebugPropertyIterator).FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_75, string);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_74.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_75.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_75.live()
                        }),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
                return;
            }
        }
        {
            let this_76 = iterator.op_arrow() as *const PropertyIterator;
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::Done(
                    this_76 as *const DebugPropertyIterator,
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, string);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
                return;
            }
        }
    }
}

pub static DebugPropertyIteratorTest_WalksPrototypeChain_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DebugPropertyIteratorTest_WalksPrototypeChain_Test_test_info_() {
    *DebugPropertyIteratorTest_WalksPrototypeChain_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b00e);
        string::ctor_0(t_1.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WalksPrototypeChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                22,
            ),
            unique_ptr_b00e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugPropertyIteratorTest_WalksPrototypeChain_Test>>(
                    TestFactoryImpl::<DebugPropertyIteratorTest_WalksPrototypeChain_Test>::internal_new_fce30(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTest_WalksPrototypeChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static may_access: rt::Global<bool> = rt::Global::new(true);

pub unsafe fn AccessCheck(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    *may_access.p()
}

pub unsafe fn AccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    AccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_vtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test),
    pub SetUp: unsafe fn(*mut DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test),
    pub TearDown: unsafe fn(*mut DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test),
    pub TestBody: unsafe fn(*mut DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test),
    pub Setup: unsafe fn(
        *mut DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_vtable {
        destroy: DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test::dtor,
        delete: |p0| unsafe {
            DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let object_template = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        ObjectTemplate::SetAccessCheckCallback(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            Some(AccessCheck_plain),
            Local::<Value>::new(),
        );
        let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Object::CreateDataProperty_Local_Name(
                        Local::<Object>::op_arrow(&raw const object),
                        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                            WithDefaultPlatformMixin<Test>,
                        >(
                            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                        ),
                        Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<13, 13>(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            c"own_property".as_ptr() as *const [i8; 13],
                            new_string_type::kNormal,
                        )),
                        Local::<Value>::new_T_373::<Number>(Number::New_i32(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            42,
                        )),
                    )
                    .FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"object ->CreateDataProperty( context(), String::NewFromUtf8Literal(isolate(), \"own_property\"), Number::New(isolate(), 42)) .FromMaybe(false)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut iterator = PropertyIterator::Create(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            object,
            false,
        );
        let _iterator = rt::guard(&raw mut iterator);
        *may_access.p() = false;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_b86a(
                &raw mut gtest_ar,
                c"iterator".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const iterator,
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let this_8 = iterator.op_arrow() as *const PropertyIterator;
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::Done(
                    this_8 as *const DebugPropertyIterator,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let this_13 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_own(
                    this_13 as *mut DebugPropertyIterator,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->is_own()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        rt::local!(name_buffer, [i8; 100]);
        let this_18 = iterator.op_arrow() as *const PropertyIterator;
        String_::WriteUtf8(
            Local::<String_>::op_arrow(
                &DebugPropertyIterator::name(this_18 as *const DebugPropertyIterator)
                    .v8_As_const_432_fa655::<String_>(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            name_buffer as *mut i8,
            size_of::<[i8; 100]>(),
            String__WriteFlags::kNullTerminate as i32,
            std::ptr::null_mut::<usize>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_19, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                    &raw mut gtest_ar,
                    c"\"own_property\"".as_ptr(),
                    c"std::string(name_buffer)".as_ptr(),
                    c"own_property".as_ptr() as *const [i8; 13],
                    {
                        string::ctor_0(t_19.p(), name_buffer as *const i8, rt::zeroed!(allocator<i8>));
                        t_19.live()
                    },
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let this_23 = iterator.op_arrow();
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    DebugPropertyIterator::Advance(this_23 as *mut DebugPropertyIterator).FromMaybe(&false),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let this_28 = iterator.op_arrow() as *const PropertyIterator;
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::Done(
                    this_28 as *const DebugPropertyIterator,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator->Done()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
    }
}

pub static DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_test_info_() {
    *DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c624);
        string::ctor_0(t_1.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoestWalksPrototypeChainIfInaccesible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                80,
            ),
            unique_ptr_c624::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test>,
                >(TestFactoryImpl::<
                    DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test,
                >::internal_new_1cbbb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTest_DoestWalksPrototypeChainIfInaccesible_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_vtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test),
    pub SetUp: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test),
    pub TearDown: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test),
    pub TestBody: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test),
    pub Setup:
        unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_vtable {
        destroy: DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test::dtor,
        delete: |p0| unsafe {
            DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let mut elements: [Local<Value>; 2] = [
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                21,
            )),
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                42,
            )),
        ];
        let array = Array::New_Local_Value_ptr(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut elements as *mut Local<Value>,
            rt::len(&raw const elements),
        );
        let mut iterator = PropertyIterator::Create(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Object>::new_T_373::<Array>(array),
            true,
        );
        let _iterator = rt::guard(&raw mut iterator);
        while !{
            let this_1 = iterator.op_arrow() as *const PropertyIterator;
            DebugPropertyIterator::Done(this_1 as *const DebugPropertyIterator)
        } {
            {
                let this_2 = iterator.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_array_index(
                        this_2 as *mut DebugPropertyIterator,
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_6, string);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            121,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->is_array_index()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_6.live()
                            }),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
            }
            {
                let this_7 = iterator.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        DebugPropertyIterator::Advance(this_7 as *mut DebugPropertyIterator).FromMaybe(&false),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            122,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
        }
    }
}

pub static DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_test_info_() {
    *DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e2d7);
        string::ctor_0(t_1.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SkipsIndicesOnArrays".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_e2d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test>>(
                    TestFactoryImpl::<DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test>::internal_new_fbfd1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTest_SkipsIndicesOnArrays_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_vtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test),
    pub SetUp: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test),
    pub TearDown: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test),
    pub TestBody: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test),
    pub Setup:
        unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_vtable {
        destroy: DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test::dtor,
        delete: |p0| unsafe {
            DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let mut names: [Local<Name>; 2] = [
            Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<3, 3>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"42".as_ptr() as *const [i8; 3],
                new_string_type::kNormal,
            )),
            Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"x".as_ptr() as *const [i8; 2],
                new_string_type::kNormal,
            )),
        ];
        let mut values: [Local<Value>; size_of::<[i8; 2]>()] = [
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                42,
            )),
            Local::<Value>::new_T_373::<Number>(Number::New_i32(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                21,
            )),
        ];
        let object = Object::New_Local_Value(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<Value>::new_T_373::<Primitive>(Null(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )),
            &raw mut names as *mut Local<Name>,
            &raw mut values as *mut Local<Value>,
            rt::len(&raw const names),
        );
        let mut iterator = PropertyIterator::Create(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            object,
            true,
        );
        let _iterator = rt::guard(&raw mut iterator);
        while !{
            let this_1 = iterator.op_arrow() as *const PropertyIterator;
            DebugPropertyIterator::Done(this_1 as *const DebugPropertyIterator)
        } {
            {
                let this_2 = iterator.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_array_index(
                        this_2 as *mut DebugPropertyIterator,
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_6, string);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            142,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->is_array_index()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_6.live()
                            }),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
            }
            {
                let this_7 = iterator.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        DebugPropertyIterator::Advance(this_7 as *mut DebugPropertyIterator).FromMaybe(&false),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            143,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
        }
    }
}

pub static DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_test_info_() {
    *DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5fc4);
        string::ctor_0(t_1.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SkipsIndicesOnObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                126,
            ),
            unique_ptr_5fc4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test>>(
                    TestFactoryImpl::<DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test>::internal_new_696b2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTest_SkipsIndicesOnObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_vtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test),
    pub SetUp: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test),
    pub TearDown: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test),
    pub TestBody: unsafe fn(*mut DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test),
    pub Setup: unsafe fn(
        *mut DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_vtable {
        destroy: DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test::dtor,
        delete: |p0| unsafe {
            DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        let buffer = ArrayBuffer::New_usize(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            (1024i32 * 1024) as usize,
            backing_store_initialization_mode::kZeroInitialized,
        );
        let array =
            Uint8Array::New(Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(buffer), 0, (1024i32 * 1024) as usize);
        let mut iterator = PropertyIterator::Create(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Object>::new_T_373::<Uint8Array>(array),
            true,
        );
        let _iterator = rt::guard(&raw mut iterator);
        while !{
            let this_1 = iterator.op_arrow() as *const PropertyIterator;
            DebugPropertyIterator::Done(this_1 as *const DebugPropertyIterator)
        } {
            {
                let this_2 = iterator.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(DebugPropertyIterator::is_array_index(
                        this_2 as *mut DebugPropertyIterator,
                    )),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_6, string);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_5.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            155,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->is_array_index()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_6.live()
                            }),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                    return;
                }
            }
            {
                let this_7 = iterator.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        DebugPropertyIterator::Advance(this_7 as *mut DebugPropertyIterator).FromMaybe(&false),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            156,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iterator->Advance().FromMaybe(false)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
        }
    }
}

pub static DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_test_info_() {
    *DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2700);
        string::ctor_0(t_1.p(), c"DebugPropertyIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SkipsIndicesOnTypedArrays".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_2700::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test>>(
                    TestFactoryImpl::<DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test>::internal_new_4622b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugPropertyIteratorTest_SkipsIndicesOnTypedArrays_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
