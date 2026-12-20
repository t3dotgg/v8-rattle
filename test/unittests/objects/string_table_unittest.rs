// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/string-table-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_faea_0faea, make_unique_T_712, unique_ptr_438c, unique_ptr_5c03, unique_ptr_7444, unique_ptr_7fe6,
    unique_ptr_b20e, unique_ptr_c38b, unique_ptr_e5fb, unique_ptr_eea7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, AllocationType, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::heap_object::{
    IsInternalizedString_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject, IsThinString_Tagged_HeapObject,
};
use crate::src::objects::name::Name;
use crate::src::objects::string::{InternalizedString, SeqTwoByteString, String_, ThinString};
use crate::src::objects::string_table::StringTable;
use crate::src::utils::memcopy::CopyChars_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_HasString_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_HasString_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_HasString_Test),
    pub delete: unsafe fn(*mut StringTableTest_HasString_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_HasString_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_HasString_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_HasString_Test),
    pub Setup: unsafe fn(*mut StringTableTest_HasString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_HasString_Test_VTABLE: rt::Const<(rt::VTable<StringTableTest_HasString_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringTableTest_HasString_Test_vtable {
            destroy: StringTableTest_HasString_Test::dtor,
            delete: |p0| unsafe {
                StringTableTest_HasString_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringTableTest_HasString_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringTableTest_HasString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_HasString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let foo = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<4>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            c"foo".as_ptr() as *const [i8; 4],
            allocation_type::kYoung,
        ));
        let foo2 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<4>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            c"foo".as_ptr() as *const [i8; 4],
            allocation_type::kYoung,
        ));
        let bar = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<4>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            c"bar".as_ptr() as *const [i8; 4],
            allocation_type::kYoung,
        ));
        let string_table = Isolate::string_table(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        ));
        // Initially, neither is in the table.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    foo,
                )),
                expected_result: false,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    foo2,
                )),
                expected_result: false,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        26,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    bar,
                )),
                expected_result: false,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), bar)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // Internalize 'foo'.
        let foo_internalized = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            foo,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    foo_internalized.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*foo_internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Now 'foo' should be in the table, but 'bar' should not.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    foo,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    foo2,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    bar,
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), bar)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // Check with the internalized handle itself.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    foo_internalized,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo_internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Internalize 'bar'.
        let bar_internalized = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            bar,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    bar_internalized.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*bar_internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        // Both should be in the table now.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    foo,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), foo)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    string_table,
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    bar,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        47,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_table->HasString(isolate(), bar)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
    }
}

pub static StringTableTest_HasString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringTableTest_HasString_Test_test_info_() {
    *StringTableTest_HasString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eea7);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_eea7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringTableTest_HasString_Test>>(TestFactoryImpl::<
                    StringTableTest_HasString_Test,
                >::internal_new_7e226(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_HasString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeUtf8String_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeUtf8String_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizeUtf8String_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizeUtf8String_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizeUtf8String_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizeUtf8String_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizeUtf8String_Test),
    pub Setup: unsafe fn(*mut StringTableTest_InternalizeUtf8String_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizeUtf8String_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizeUtf8String_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizeUtf8String_Test_vtable {
        destroy: StringTableTest_InternalizeUtf8String_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizeUtf8String_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizeUtf8String_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizeUtf8String_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizeUtf8String_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let check_internalized_strings = StringTableTest_InternalizeUtf8String_Test_TestBody_Lambda { this_: this };
        StringTableTest_InternalizeUtf8String_Test_TestBody_Lambda::call(
            &raw const check_internalized_strings,
            StringTableTest_InternalizeUtf8String_Test_TestBody_kTestStrings.p() as *const *const i8,
        );
        // Re-checking lookups of already internalized strings.
        StringTableTest_InternalizeUtf8String_Test_TestBody_Lambda::call(
            &raw const check_internalized_strings,
            StringTableTest_InternalizeUtf8String_Test_TestBody_kTestStrings.p() as *const *const i8,
        );
    }
}

pub static StringTableTest_InternalizeUtf8String_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizeUtf8String_Test_test_info_() {
    *StringTableTest_InternalizeUtf8String_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_faea_0faea);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeUtf8String".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                50,
            ),
            __Cr_unique_ptr_faea_0faea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringTableTest_InternalizeUtf8String_Test>>(
                    TestFactoryImpl::<StringTableTest_InternalizeUtf8String_Test>::internal_new_fe7d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizeUtf8String_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static StringTableTest_InternalizeUtf8String_Test_TestBody_kTestStrings: rt::Const<[*const i8; 60]> =
    rt::Const::new([
        c"abstract".as_ptr(),
        c"boolean".as_ptr(),
        c"break".as_ptr(),
        c"byte".as_ptr(),
        c"case".as_ptr(),
        c"catch".as_ptr(),
        c"char".as_ptr(),
        c"class".as_ptr(),
        c"const".as_ptr(),
        c"continue".as_ptr(),
        c"debugger".as_ptr(),
        c"default".as_ptr(),
        c"delete".as_ptr(),
        c"do".as_ptr(),
        c"double".as_ptr(),
        c"else".as_ptr(),
        c"enum".as_ptr(),
        c"export".as_ptr(),
        c"extends".as_ptr(),
        c"false".as_ptr(),
        c"final".as_ptr(),
        c"finally".as_ptr(),
        c"float".as_ptr(),
        c"for".as_ptr(),
        c"function".as_ptr(),
        c"goto".as_ptr(),
        c"if".as_ptr(),
        c"implements".as_ptr(),
        c"import".as_ptr(),
        c"in".as_ptr(),
        c"instanceof".as_ptr(),
        c"int".as_ptr(),
        c"interface".as_ptr(),
        c"long".as_ptr(),
        c"native".as_ptr(),
        c"new".as_ptr(),
        c"null".as_ptr(),
        c"package".as_ptr(),
        c"private".as_ptr(),
        c"protected".as_ptr(),
        c"public".as_ptr(),
        c"return".as_ptr(),
        c"short".as_ptr(),
        c"static".as_ptr(),
        c"super".as_ptr(),
        c"switch".as_ptr(),
        c"synchronized".as_ptr(),
        c"this".as_ptr(),
        c"throw".as_ptr(),
        c"throws".as_ptr(),
        c"transient".as_ptr(),
        c"true".as_ptr(),
        c"try".as_ptr(),
        c"typeof".as_ptr(),
        c"var".as_ptr(),
        c"void".as_ptr(),
        c"volatile".as_ptr(),
        c"while".as_ptr(),
        c"with".as_ptr(),
        std::ptr::null::<i8>(),
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeUtf8String_Test_TestBody_Lambda {
    pub this_: *mut StringTableTest_InternalizeUtf8String_Test,
}

impl StringTableTest_InternalizeUtf8String_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, strings: *const *const i8) {
        let mut ptr = strings;
        while !(*ptr).is_null() {
            {
                let string = *ptr;
                let _scope = rt::scoped(HandleScope::new(WithInternalIsolateMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    (*this).this_
                        as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
                )));
                let a = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        (*this).this_
                            as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                    ),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
                ));
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                            a.internal_op_deref_const_6bcd5().base,
                        )),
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
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    __size_: 53,
                                    _of: std::marker::PhantomData,
                                },
                                71,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsInternalizedString(*a)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                let mut b = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        (*this).this_
                            as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                    ),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
                ));
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<String_, String_>(
                        &raw mut gtest_ar,
                        c"*b".as_ptr(),
                        c"*a".as_ptr(),
                        &b.internal_op_deref_const_6bcd5(),
                        &a.internal_op_deref_const_6bcd5(),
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
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                73,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                            b.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
                        )),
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
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    __size_: 53,
                                    _of: std::marker::PhantomData,
                                },
                                74,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_11.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"b->IsOneByteEqualTo(string)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_11.live()
                                }),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                b = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        (*this).this_
                            as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                    ),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
                ));
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<String_, String_>(
                        &raw mut gtest_ar,
                        c"*b".as_ptr(),
                        c"*a".as_ptr(),
                        &b.internal_op_deref_const_6bcd5(),
                        &a.internal_op_deref_const_6bcd5(),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                76,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_14.live(), a_13);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                            b.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_15, Message);
                            rt::temp!(t_18, string);
                            rt::temp!(t_17, AssertHelper);
                            Message::ctor(t_15.p());
                            let a_16 = t_15.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_17.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                                    __size_: 53,
                                    _of: std::marker::PhantomData,
                                },
                                77,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_18.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"b->IsOneByteEqualTo(string)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_18.live()
                                }),
                            );
                            AssertHelper::op_assign(t_17.live(), a_16);
                        }
                    }
                }
            }
            ptr = ptr.add(1);
        }
    }
}

pub unsafe fn NewTwoByteStringFromAscii(
    isolate: *mut Isolate,
    str_: basic_string_view<i8, char_traits_i8>,
    allocation: AllocationType,
) -> DirectHandle<SeqTwoByteString> {
    let length = str_.length() as i32;
    let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation,
            AllocationHint::new(),
        )
        .ToHandleChecked(),
    );
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    CopyChars_i8_u16(
        SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
        str_.data(),
        length as usize,
    );
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test),
    pub Setup: unsafe fn(
        *mut StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_vtable {
        destroy: StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_ = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prehashed_young_ascii".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            allocation_type::kYoung,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Name::EnsureHash(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Name::HasHashCode(
                    str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->HasHashCode()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let internalized = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            str_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_test_info_() {
    *StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7444);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizePreHashedYoungTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_7444::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test>,
                >(TestFactoryImpl::<
                    StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test,
                >::internal_new_afe9f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizePreHashedYoungTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test),
    pub Setup: unsafe fn(
        *mut StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_vtable {
        destroy: StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Old-generation SeqTwoByteString would be in-place internalizable if not
        // canonicalized to one-byte.
        let str_ = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prehashed_old_ascii".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            allocation_type::kOld,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Name::EnsureHash(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Name::HasHashCode(
                    str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->HasHashCode()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let internalized = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            str_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsThinString_Tagged_HeapObject(
                    str_.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsThinString(*str)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<InternalizedString, String_>(
                &raw mut gtest_ar,
                c"Cast<ThinString>(*str)->actual()".as_ptr(),
                c"*internalized".as_ptr(),
                &ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                        str_.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                &internalized.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_test_info_() {
    *StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_438c);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizePreHashedOldTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_438c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test>,
                >(TestFactoryImpl::<
                    StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test,
                >::internal_new_9db7a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizePreHashedOldTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test),
    pub Setup: unsafe fn(
        *mut StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_vtable {
        destroy: StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_ = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"hashed_via_has_string".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            allocation_type::kYoung,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StringTable::HasString(
                    Isolate::string_table(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    )),
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    str_,
                )),
                expected_result: false,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"isolate()->string_table()->HasString(isolate(), str)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Name::HasHashCode(
                    str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->HasHashCode()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let internalized = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            str_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_test_info_() {
    *StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c03);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeHasStringHashedTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_5c03::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test>,
                >(TestFactoryImpl::<
                    StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test,
                >::internal_new_ba5fb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizeHasStringHashedTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test),
    pub Setup: unsafe fn(
        *mut StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_vtable {
        destroy: StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Strings longer than kMaxHashCalcLength use a trivial hash without scanning
        // content in EnsureRawHash.
        rt::local!(long_ascii, string);
        string::ctor_0_usize_i8_allocator_i8_ref_1051(
            long_ascii,
            (String_::kMaxHashCalcLength + 10) as usize,
            b'a' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _long_ascii = rt::guard(long_ascii);
        let str_ = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            string::to_string_view(long_ascii),
            allocation_type::kOld,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"str->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let internalized = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            str_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_test_info_() {
    *StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7fe6);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeLongTwoByteWithOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_7fe6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test>,
                >(TestFactoryImpl::<
                    StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test,
                >::internal_new_8febe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizeLongTwoByteWithOneByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeTwoByteIntegerIndex_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizeTwoByteIntegerIndex_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizeTwoByteIntegerIndex_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizeTwoByteIntegerIndex_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizeTwoByteIntegerIndex_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizeTwoByteIntegerIndex_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizeTwoByteIntegerIndex_Test),
    pub Setup:
        unsafe fn(*mut StringTableTest_InternalizeTwoByteIntegerIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizeTwoByteIntegerIndex_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizeTwoByteIntegerIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizeTwoByteIntegerIndex_Test_vtable {
        destroy: StringTableTest_InternalizeTwoByteIntegerIndex_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizeTwoByteIntegerIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizeTwoByteIntegerIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizeTwoByteIntegerIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizeTwoByteIntegerIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let unhashed_idx = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"12345".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            allocation_type::kOld,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    unhashed_idx.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"unhashed_idx->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let internalized_unhashed = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            unhashed_idx,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_unhashed.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_unhashed)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_unhashed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_unhashed->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Name::IsIntegerIndex(Name::raw_hash_field(
                    internalized_unhashed.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                ))),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Name::IsIntegerIndex(internalized_unhashed->raw_hash_field())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let prehashed_idx = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"67890".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            allocation_type::kOld,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    prehashed_idx.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"prehashed_idx->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        Name::EnsureHash(prehashed_idx.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Name::IsIntegerIndex(Name::raw_hash_field(
                    prehashed_idx.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                ))),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        169,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Name::IsIntegerIndex(prehashed_idx->raw_hash_field())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        let internalized_prehashed = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            prehashed_idx,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_prehashed.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_prehashed)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_prehashed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_prehashed->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Name::IsIntegerIndex(Name::raw_hash_field(
                    internalized_prehashed.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                ))),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        174,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Name::IsIntegerIndex(internalized_prehashed->raw_hash_field())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizeTwoByteIntegerIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizeTwoByteIntegerIndex_Test_test_info_() {
    *StringTableTest_InternalizeTwoByteIntegerIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c38b);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeTwoByteIntegerIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_c38b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringTableTest_InternalizeTwoByteIntegerIndex_Test>>(
                    TestFactoryImpl::<StringTableTest_InternalizeTwoByteIntegerIndex_Test>::internal_new_38ccc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizeTwoByteIntegerIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test),
    pub Setup: unsafe fn(
        *mut StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_vtable {
        destroy: StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // When parent is internalized to 1-byte, slice->IsOneByteRepresentation()
        // remains false while slice->GetFlatContent().IsOneByte() becomes true.
        let parent = DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(NewTwoByteStringFromAscii(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"0123456789abcdefghij0123456789".as_ptr(),
                __size_: 30,
                _of: std::marker::PhantomData,
            },
            allocation_type::kOld,
        ));
        let slice = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            parent,
            1,
            25,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSlicedString_Tagged_HeapObject(
                    slice.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        183,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSlicedString(*slice)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    slice.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"slice->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Name::EnsureHash(slice.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        let internalized_parent = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            parent,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_parent.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_parent->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    slice.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"slice->IsOneByteRepresentation()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let internalized_slice = Factory::InternalizeString_String__DirectHandle_String_(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            slice,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized_slice.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        193,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized_slice)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_slice.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_slice->IsOneByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_test_info_() {
    *StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b20e);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizePreHashedSlicedTwoByteWithOneByteParent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_b20e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test>,
                >(TestFactoryImpl::<
                    StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test,
                >::internal_new_fd0f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizePreHashedSlicedTwoByteWithOneByteParent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test),
    pub delete: unsafe fn(*mut StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test),
    pub SetUp: unsafe fn(*mut StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test),
    pub TearDown: unsafe fn(*mut StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test),
    pub TestBody: unsafe fn(*mut StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test),
    pub Setup: unsafe fn(
        *mut StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_vtable {
        destroy: StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test::dtor,
        delete: |p0| unsafe {
            StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let str_ = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ) as *mut FactoryBase<Factory>,
                4,
                allocation_type::kOld,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let chars = SeqTwoByteString::GetChars(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc);
        *chars.add(0) = b'a' as u16;
        *chars.add(1) = 0x1234;
        *chars.add(2) = b'b' as u16;
        *chars.add(3) = b'c' as u16;
        Name::EnsureHash(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        let internalized = Factory::InternalizeString_58::<SeqTwoByteString>(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            str_,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    internalized.internal_op_deref_const_6bcd5().base,
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*internalized)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized->IsTwoByteRepresentation()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_test_info_() {
    *StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e5fb);
        string::ctor_0(t_1.p(), c"StringTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizePreHashedTwoByteWithTwoByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/string-table-unittest.cc".as_ptr(),
                197,
            ),
            unique_ptr_e5fb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test>,
                >(TestFactoryImpl::<
                    StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test,
                >::internal_new_872a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringTableTest_InternalizePreHashedTwoByteWithTwoByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
