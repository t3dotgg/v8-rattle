// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/ast-value-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_173b, unique_ptr_49ca, unique_ptr_7bb3};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast::{AstNodeFactory, Literal};
use crate::src::ast::ast_value_factory::{AstBigInt, AstRawString, AstValueFactory};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, allocation_type, kNoSourcePosition};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::name::Name;
use crate::src::objects::string::{SeqTwoByteString, SharedStringAccessGuardIfNeeded, String_};
use crate::src::utils::memcopy::CopyChars_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_AstValueTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
    pub ast_value_factory_: AstValueFactory,
    pub ast_node_factory_: AstNodeFactory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_vtable {
    pub destroy: unsafe fn(*mut AstValueTest),
    pub delete: unsafe fn(*mut AstValueTest),
    pub SetUp: unsafe fn(*mut AstValueTest),
    pub TearDown: unsafe fn(*mut AstValueTest),
    pub TestBody: unsafe fn(*mut AstValueTest),
    pub Setup: unsafe fn(*mut AstValueTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AstValueTest_VTABLE: rt::Const<(rt::VTable<AstValueTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTest_vtable {
        destroy: AstValueTest::dtor,
        delete: |p0| unsafe {
            AstValueTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AstValueTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const AstValueTest_VTABLE.0.0.slots as *const rt::Table;
        AstValueFactory::dtor(&raw mut (*this).ast_value_factory_);
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const AstValueTest_VTABLE.0.0.slots as *const rt::Table;
        AstValueFactory::ctor(
            &raw mut (*this).ast_value_factory_,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            HashSeed::new_Isolate_ptr(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
        );
        (*this).ast_node_factory_ = AstNodeFactory::new(
            &raw mut (*this).ast_value_factory_,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn NewBigInt(this: *mut Self, str_: *const i8) -> *mut Literal {
        AstNodeFactory::NewBigIntLiteral(&raw mut (*this).ast_node_factory_, AstBigInt::new(str_), kNoSourcePosition)
    }

    #[inline]
    pub unsafe fn GetOneByteString(this: *mut Self, str_: *const i8) -> *const AstRawString {
        AstValueFactory::GetOneByteString(&raw mut (*this).ast_value_factory_, str_)
    }

    #[inline]
    pub unsafe fn CreateTwoByteString(this: *mut Self, str_: *const i8) -> DirectHandle<String_> {
        let length = rt::strlen(str_) as i32;
        let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        CopyChars_i8_u16(
            SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc),
            str_,
            length as usize,
        );
        DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(result)
    }

    #[inline]
    pub unsafe fn CreateTwoByteStringWithNonOneByte(this: *mut Self) -> DirectHandle<String_> {
        let result = DirectHandle::<SeqTwoByteString>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
                    as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        *SeqTwoByteString::GetChars(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc).add(0) =
            0x1234;
        DirectHandle::<String_>::new_T_669::<SeqTwoByteString>(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_AstRawStringAsArrayIndex_Test {
    pub base: AstValueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_AstRawStringAsArrayIndex_Test_vtable {
    pub destroy: unsafe fn(*mut AstValueTest_AstRawStringAsArrayIndex_Test),
    pub delete: unsafe fn(*mut AstValueTest_AstRawStringAsArrayIndex_Test),
    pub SetUp: unsafe fn(*mut AstValueTest_AstRawStringAsArrayIndex_Test),
    pub TearDown: unsafe fn(*mut AstValueTest_AstRawStringAsArrayIndex_Test),
    pub TestBody: unsafe fn(*mut AstValueTest_AstRawStringAsArrayIndex_Test),
    pub Setup: unsafe fn(*mut AstValueTest_AstRawStringAsArrayIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AstValueTest_AstRawStringAsArrayIndex_Test_VTABLE: rt::Const<(
    rt::VTable<AstValueTest_AstRawStringAsArrayIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTest_AstRawStringAsArrayIndex_Test_vtable {
        destroy: AstValueTest_AstRawStringAsArrayIndex_Test::dtor,
        delete: |p0| unsafe {
            AstValueTest_AstRawStringAsArrayIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AstValueTest_AstRawStringAsArrayIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AstValueTest_AstRawStringAsArrayIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AstValueTest::ctor(this as *mut AstValueTest);
        *(this as *mut *const rt::Table) =
            &raw const AstValueTest_AstRawStringAsArrayIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_as_array_index = AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda { this_: this };
        // Cached array index (length <= Name::kMaxCachedArrayIndexLength).
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"0".as_ptr(),
            true,
            0,
        );
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"1".as_ptr(),
            true,
            1,
        );
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"1234567".as_ptr(),
            true,
            1234567,
        );
        // Uncached array index (length > 7 and <= Name::kMaxArrayIndexSize).
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"12345678".as_ptr(),
            true,
            12345678,
        );
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"1000000000".as_ptr(),
            true,
            1000000000,
        );
        // Max valid array index (4294967294).
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"4294967294".as_ptr(),
            true,
            0xfffffffe,
        );
        // Overflow (length 10, > 4294967294).
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"4294967295".as_ptr(),
            false,
            0,
        );
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"5000000000".as_ptr(),
            false,
            0,
        );
        // Overflow (length > 10, > Name::kMaxArrayIndexSize).
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"10000000000".as_ptr(),
            false,
            0,
        );
        // Non-index strings.
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"01".as_ptr(),
            false,
            0,
        );
        AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda::call(
            &raw const test_as_array_index,
            c"foo".as_ptr(),
            false,
            0,
        );
    }
}

pub static AstValueTest_AstRawStringAsArrayIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AstValueTest_AstRawStringAsArrayIndex_Test_test_info_() {
    *AstValueTest_AstRawStringAsArrayIndex_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bb3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AstValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AstRawStringAsArrayIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_AstValueTest(),
            SuiteApiResolver::<AstValueTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<AstValueTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_7bb3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AstValueTest_AstRawStringAsArrayIndex_Test>>(
                    TestFactoryImpl::<AstValueTest_AstRawStringAsArrayIndex_Test>::internal_new_f7cab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AstValueTest_AstRawStringAsArrayIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstValueTest::dtor(this as *mut AstValueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda {
    pub this_: *mut AstValueTest_AstRawStringAsArrayIndex_Test,
}

impl AstValueTest_AstRawStringAsArrayIndex_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: *const i8, expected_success: bool, expected_index: u32) {
        let one_byte = AstValueTest::GetOneByteString((*this).this_ as *mut AstValueTest, str_);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AstRawString::is_one_byte(one_byte)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"one_byte->is_one_byte()".as_ptr(),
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
        let mut index: u32 = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"one_byte->AsArrayIndex(&index)".as_ptr(),
                c"expected_success".as_ptr(),
                &AstRawString::AsArrayIndex(one_byte, &raw mut index),
                &raw const expected_success,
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
                        c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        if expected_success {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"index".as_ptr(),
                    c"expected_index".as_ptr(),
                    &raw const index,
                    &raw const expected_index,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_GetStringNormalizesOneByteContent_Test {
    pub base: AstValueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_GetStringNormalizesOneByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut AstValueTest_GetStringNormalizesOneByteContent_Test),
    pub delete: unsafe fn(*mut AstValueTest_GetStringNormalizesOneByteContent_Test),
    pub SetUp: unsafe fn(*mut AstValueTest_GetStringNormalizesOneByteContent_Test),
    pub TearDown: unsafe fn(*mut AstValueTest_GetStringNormalizesOneByteContent_Test),
    pub TestBody: unsafe fn(*mut AstValueTest_GetStringNormalizesOneByteContent_Test),
    pub Setup:
        unsafe fn(*mut AstValueTest_GetStringNormalizesOneByteContent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AstValueTest_GetStringNormalizesOneByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<AstValueTest_GetStringNormalizesOneByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTest_GetStringNormalizesOneByteContent_Test_vtable {
        destroy: AstValueTest_GetStringNormalizesOneByteContent_Test::dtor,
        delete: |p0| unsafe {
            AstValueTest_GetStringNormalizesOneByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AstValueTest_GetStringNormalizesOneByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AstValueTest_GetStringNormalizesOneByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AstValueTest::ctor(this as *mut AstValueTest);
        *(this as *mut *const rt::Table) =
            &raw const AstValueTest_GetStringNormalizesOneByteContent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let two_byte_str = AstValueTest::CreateTwoByteString(this as *mut AstValueTest, c"1000000000".as_ptr());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    two_byte_str.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"two_byte_str->IsTwoByteRepresentation()".as_ptr(),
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
        let raw: *const AstRawString = {
            rt::temp!(t_5, SharedStringAccessGuardIfNeeded);
            AstValueFactory::GetString(
                &raw mut (*this).base.ast_value_factory_,
                two_byte_str.internal_op_deref_const_6bcd5(),
                {
                    SharedStringAccessGuardIfNeeded::NotNeeded(t_5.p());
                    t_5.live()
                },
            )
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AstRawString::is_one_byte(raw)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw->is_one_byte()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        let mut index: u32 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AstRawString::AsArrayIndex(raw, &raw mut index)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw->AsArrayIndex(&index)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"index".as_ptr(),
                c"1000000000u".as_ptr(),
                &raw const index,
                &1000000000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Also check that internalizing a two-byte integer-index string (unhashed or
        // pre-hashed) canonicalizes it to one-byte in the StringTable.
        let internalized_unhashed = Factory::InternalizeString_String__DirectHandle_String_(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            two_byte_str,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_unhashed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_unhashed->IsOneByteRepresentation()".as_ptr(),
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
        let prehashed_two_byte_str =
            AstValueTest::CreateTwoByteString(this as *mut AstValueTest, c"1000000001".as_ptr());
        Name::EnsureRawHash(prehashed_two_byte_str.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        let internalized_prehashed = Factory::InternalizeString_String__DirectHandle_String_(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            prehashed_two_byte_str,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteRepresentation(
                    internalized_prehashed.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_prehashed->IsOneByteRepresentation()".as_ptr(),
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
        let non_one_byte_str = AstValueTest::CreateTwoByteStringWithNonOneByte(this as *mut AstValueTest);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsTwoByteRepresentation(
                    non_one_byte_str.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"non_one_byte_str->IsTwoByteRepresentation()".as_ptr(),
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
        let raw_non_one_byte: *const AstRawString = {
            rt::temp!(t_29, SharedStringAccessGuardIfNeeded);
            AstValueFactory::GetString(
                &raw mut (*this).base.ast_value_factory_,
                non_one_byte_str.internal_op_deref_const_6bcd5(),
                {
                    SharedStringAccessGuardIfNeeded::NotNeeded(t_29.p());
                    t_29.live()
                },
            )
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AstRawString::is_one_byte(raw_non_one_byte)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_non_one_byte->is_one_byte()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(AstRawString::AsArrayIndex(
                    raw_non_one_byte,
                    &raw mut index,
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_non_one_byte->AsArrayIndex(&index)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static AstValueTest_GetStringNormalizesOneByteContent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AstValueTest_GetStringNormalizesOneByteContent_Test_test_info_() {
    *AstValueTest_GetStringNormalizesOneByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AstValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetStringNormalizesOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_AstValueTest(),
            SuiteApiResolver::<AstValueTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<AstValueTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_49ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AstValueTest_GetStringNormalizesOneByteContent_Test>>(
                    TestFactoryImpl::<AstValueTest_GetStringNormalizesOneByteContent_Test>::internal_new_3decb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AstValueTest_GetStringNormalizesOneByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstValueTest::dtor(this as *mut AstValueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_BigIntToBooleanIsTrue_Test {
    pub base: AstValueTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest_BigIntToBooleanIsTrue_Test_vtable {
    pub destroy: unsafe fn(*mut AstValueTest_BigIntToBooleanIsTrue_Test),
    pub delete: unsafe fn(*mut AstValueTest_BigIntToBooleanIsTrue_Test),
    pub SetUp: unsafe fn(*mut AstValueTest_BigIntToBooleanIsTrue_Test),
    pub TearDown: unsafe fn(*mut AstValueTest_BigIntToBooleanIsTrue_Test),
    pub TestBody: unsafe fn(*mut AstValueTest_BigIntToBooleanIsTrue_Test),
    pub Setup: unsafe fn(*mut AstValueTest_BigIntToBooleanIsTrue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AstValueTest_BigIntToBooleanIsTrue_Test_VTABLE: rt::Const<(
    rt::VTable<AstValueTest_BigIntToBooleanIsTrue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTest_BigIntToBooleanIsTrue_Test_vtable {
        destroy: AstValueTest_BigIntToBooleanIsTrue_Test::dtor,
        delete: |p0| unsafe {
            AstValueTest_BigIntToBooleanIsTrue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AstValueTest_BigIntToBooleanIsTrue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AstValueTest_BigIntToBooleanIsTrue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AstValueTest::ctor(this as *mut AstValueTest);
        *(this as *mut *const rt::Table) =
            &raw const AstValueTest_BigIntToBooleanIsTrue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0\")->ToBooleanIsTrue()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0b0".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b0\")->ToBooleanIsTrue()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0o0".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o0\")->ToBooleanIsTrue()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0x0".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0x0\")->ToBooleanIsTrue()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0b000".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b000\")->ToBooleanIsTrue()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0o00000".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o00000\")->ToBooleanIsTrue()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0x000000000".as_ptr(),
                ))),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0x000000000\")->ToBooleanIsTrue()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"3".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"3\")->ToBooleanIsTrue()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0b1".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b1\")->ToBooleanIsTrue()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0o6".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o6\")->ToBooleanIsTrue()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0xA".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0xA\")->ToBooleanIsTrue()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0b0000001".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b0000001\")->ToBooleanIsTrue()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0o00005000".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o00005000\")->ToBooleanIsTrue()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Literal::ToBooleanIsTrue(AstValueTest::NewBigInt(
                    this as *mut AstValueTest,
                    c"0x0000D00C0".as_ptr(),
                ))),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0x0000D00C0\")->ToBooleanIsTrue()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
    }
}

pub static AstValueTest_BigIntToBooleanIsTrue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AstValueTest_BigIntToBooleanIsTrue_Test_test_info_() {
    *AstValueTest_BigIntToBooleanIsTrue_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_173b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AstValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BigIntToBooleanIsTrue".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        121,
                    );
                    t_2.live()
                },
                GetTypeId_AstValueTest(),
                SuiteApiResolver::<AstValueTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                    121,
                ),
                SuiteApiResolver::<AstValueTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                    121,
                ),
                unique_ptr_173b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AstValueTest_BigIntToBooleanIsTrue_Test>>(
                        TestFactoryImpl::<AstValueTest_BigIntToBooleanIsTrue_Test>::internal_new_bae22(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AstValueTest_BigIntToBooleanIsTrue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstValueTest::dtor(this as *mut AstValueTest); }
}
