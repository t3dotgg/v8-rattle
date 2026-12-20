// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/ast-value-unittest.cc

use crate::lib::memory::{
    UniquePtrAstValueTestAstRawStringAsArrayIndexTest, UniquePtrAstValueTestBigIntToBooleanIsTrueTest,
    UniquePtrAstValueTestGetStringNormalizesOneByteContentTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast::{AstNodeFactory, Literal};
use crate::src::ast::ast_value_factory::{AstBigInt, AstRawString, AstValueFactory};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationHint, AllocationType, NO_SOURCE_POSITION};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::name::Name;
use crate::src::objects::string::{SeqTwoByteString, SharedStringAccessGuardIfNeeded, String};
use crate::src::utils::memcopy::copy_chars_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_ast_value_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest {
    pub base: WithZoneMixinTestWithIsolate,
    pub ast_value_factory: AstValueFactory,
    pub ast_node_factory: AstNodeFactory,
}

impl AstValueTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const AST_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
        AstValueFactory::destroy(&raw mut (*this).ast_value_factory);
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const AST_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
        AstValueFactory::construct(
            &raw mut (*this).ast_value_factory,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            Isolate::ast_string_constants(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            HashSeed::from_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        (*this).ast_node_factory = AstNodeFactory::new(
            &raw mut (*this).ast_value_factory,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn new_bigint(this: *mut Self, str_: *const i8) -> *mut Literal {
        AstNodeFactory::new_bigint_literal(&raw mut (*this).ast_node_factory, AstBigInt::new(str_), NO_SOURCE_POSITION)
    }

    #[inline]
    pub unsafe fn get_one_byte_string(this: *mut Self, str_: *const i8) -> *const AstRawString {
        AstValueFactory::get_one_byte_string_str(&raw mut (*this).ast_value_factory, str_)
    }

    #[inline]
    pub unsafe fn create_two_byte_string(this: *mut Self, str_: *const i8) -> DirectHandle<String> {
        let length = rt::strlen(str_) as i32;
        let result = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Factory>::new_raw_two_byte_string(
                Isolate::factory(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )) as *mut FactoryBase<Factory>,
                length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        copy_chars_i8_u16(SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc), str_, length as usize);
        DirectHandle::from_direct_handle_seq_two_byte_string(result)
    }

    #[inline]
    pub unsafe fn create_two_byte_string_with_non_one_byte(this: *mut Self) -> DirectHandle<String> {
        let result = DirectHandle::<SeqTwoByteString>::from_handle(
            FactoryBase::<Factory>::new_raw_two_byte_string(
                Isolate::factory(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        *SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc).add(0) = 0x1234;
        DirectHandle::from_direct_handle_seq_two_byte_string(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestVtable {
    pub destroy: unsafe fn(*mut AstValueTest),
    pub delete: unsafe fn(*mut AstValueTest),
    pub set_up: unsafe fn(*mut AstValueTest),
    pub tear_down: unsafe fn(*mut AstValueTest),
    pub test_body: unsafe fn(*mut AstValueTest),
    pub setup: unsafe fn(*mut AstValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AST_VALUE_TEST_VTABLE: rt::Const<(rt::VTable<AstValueTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTestVtable {
        destroy: AstValueTest::destroy,
        delete: |p0| unsafe {
            AstValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestAstRawStringAsArrayIndexTest {
    pub base: AstValueTest,
}

impl AstValueTestAstRawStringAsArrayIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_as_array_index = AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure { this_: this };
        // Cached array index (length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH).
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"0".as_ptr(),
            true,
            0,
        );
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"1".as_ptr(),
            true,
            1,
        );
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"1234567".as_ptr(),
            true,
            1234567,
        );
        // Uncached array index (length > 7 and <= Name::MAX_ARRAY_INDEX_SIZE).
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"12345678".as_ptr(),
            true,
            12345678,
        );
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"1000000000".as_ptr(),
            true,
            1000000000,
        );
        // Max valid array index (4294967294).
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"4294967294".as_ptr(),
            true,
            0xfffffffe,
        );
        // Overflow (length 10, > 4294967294).
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"4294967295".as_ptr(),
            false,
            0,
        );
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"5000000000".as_ptr(),
            false,
            0,
        );
        // Overflow (length > 10, > Name::MAX_ARRAY_INDEX_SIZE).
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"10000000000".as_ptr(),
            false,
            0,
        );
        // Non-index strings.
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"01".as_ptr(),
            false,
            0,
        );
        AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure::call(
            &raw const test_as_array_index,
            c"foo".as_ptr(),
            false,
            0,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAstValueTestAstRawStringAsArrayIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AstValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AstRawStringAsArrayIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_ast_value_test(),
            SuiteApiResolver::<AstValueTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<AstValueTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrAstValueTestAstRawStringAsArrayIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AstValueTestAstRawStringAsArrayIndexTest>>(TestFactoryImplVtable::<AstValueTestAstRawStringAsArrayIndexTest>::new_ast_value_test_ast_raw_string_as_array_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure {
    pub this_: *mut AstValueTestAstRawStringAsArrayIndexTest,
}

impl AstValueTestAstRawStringAsArrayIndexTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: *const i8, expected_success: bool, expected_index: u32) {
        let one_byte = AstValueTest::get_one_byte_string((*this).this_ as *mut AstValueTest, str_);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(AstRawString::is_one_byte(one_byte)),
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"one_byte->is_one_byte()".as_ptr(),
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
        let mut index: u32 = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"one_byte->AsArrayIndex(&index)".as_ptr(),
                c"expected_success".as_ptr(),
                &AstRawString::as_array_index(one_byte, &raw mut index),
                &raw const expected_success,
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
                        c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if expected_success {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"index".as_ptr(),
                    c"expected_index".as_ptr(),
                    &raw const index,
                    &raw const expected_index,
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
                            c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

impl AstValueTestAstRawStringAsArrayIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AstValueTest::construct(this as *mut AstValueTest);
        *(this as *mut *const rt::Table) =
            &raw const AST_VALUE_TEST_AST_RAW_STRING_AS_ARRAY_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstValueTest::destroy(this as *mut AstValueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestAstRawStringAsArrayIndexTestVtable {
    pub destroy: unsafe fn(*mut AstValueTestAstRawStringAsArrayIndexTest),
    pub delete: unsafe fn(*mut AstValueTestAstRawStringAsArrayIndexTest),
    pub set_up: unsafe fn(*mut AstValueTestAstRawStringAsArrayIndexTest),
    pub tear_down: unsafe fn(*mut AstValueTestAstRawStringAsArrayIndexTest),
    pub test_body: unsafe fn(*mut AstValueTestAstRawStringAsArrayIndexTest),
    pub setup: unsafe fn(*mut AstValueTestAstRawStringAsArrayIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AST_VALUE_TEST_AST_RAW_STRING_AS_ARRAY_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<AstValueTestAstRawStringAsArrayIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTestAstRawStringAsArrayIndexTestVtable {
        destroy: AstValueTestAstRawStringAsArrayIndexTest::destroy,
        delete: |p0| unsafe {
            AstValueTestAstRawStringAsArrayIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AstValueTestAstRawStringAsArrayIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestGetStringNormalizesOneByteContentTest {
    pub base: AstValueTest,
}

impl AstValueTestGetStringNormalizesOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let two_byte_str = AstValueTest::create_two_byte_string(this as *mut AstValueTest, c"1000000000".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        two_byte_str.arrow().arrow().arrow()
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"two_byte_str->IsTwoByteRepresentation()".as_ptr(),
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
        let raw: *const AstRawString = {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            AstValueFactory::get_string(&raw mut (*this).base.ast_value_factory, two_byte_str.deref(), {
                SharedStringAccessGuardIfNeeded::not_needed(t.p());
                t.live()
            })
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(AstRawString::is_one_byte(raw)),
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw->is_one_byte()".as_ptr(),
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
        let mut index: u32 = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(AstRawString::as_array_index(raw, &raw mut index)),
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw->AsArrayIndex(&index)".as_ptr(),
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
                c"index".as_ptr(),
                c"1000000000u".as_ptr(),
                &raw const index,
                &1000000000,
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
                        c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Also check that internalizing a two-byte integer-index string (unhashed or
        // pre-hashed) canonicalizes it to one-byte in the StringTable.
        let internalized_unhashed = Factory::internalize_string_direct_handle_string(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            two_byte_str,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_unhashed.arrow().arrow().arrow()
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_unhashed->IsOneByteRepresentation()".as_ptr(),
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
        let prehashed_two_byte_str =
            AstValueTest::create_two_byte_string(this as *mut AstValueTest, c"1000000001".as_ptr());
        Name::ensure_raw_hash(prehashed_two_byte_str.arrow().arrow().arrow() as *mut Name);
        let internalized_prehashed = Factory::internalize_string_direct_handle_string(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            prehashed_two_byte_str,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_representation(
                        internalized_prehashed.arrow().arrow().arrow()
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internalized_prehashed->IsOneByteRepresentation()".as_ptr(),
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
        let non_one_byte_str = AstValueTest::create_two_byte_string_with_non_one_byte(this as *mut AstValueTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_two_byte_representation(
                        non_one_byte_str.arrow().arrow().arrow()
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"non_one_byte_str->IsTwoByteRepresentation()".as_ptr(),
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
        let raw_non_one_byte: *const AstRawString = {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            AstValueFactory::get_string(&raw mut (*this).base.ast_value_factory, non_one_byte_str.deref(), {
                SharedStringAccessGuardIfNeeded::not_needed(t.p());
                t.live()
            })
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(AstRawString::is_one_byte(raw_non_one_byte)),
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_non_one_byte->is_one_byte()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(AstRawString::as_array_index(
                        raw_non_one_byte,
                        &raw mut index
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"raw_non_one_byte->AsArrayIndex(&index)".as_ptr(),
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
    }
}

pub static AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ast_value_test_get_string_normalizes_one_byte_content_test_test_info() {
    *AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAstValueTestGetStringNormalizesOneByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AstValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetStringNormalizesOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_ast_value_test(),
            SuiteApiResolver::<AstValueTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<AstValueTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrAstValueTestGetStringNormalizesOneByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AstValueTestGetStringNormalizesOneByteContentTest>>(TestFactoryImplVtable::<AstValueTestGetStringNormalizesOneByteContentTest>::new_ast_value_test_get_string_normalizes_one_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AstValueTestGetStringNormalizesOneByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AstValueTest::construct(this as *mut AstValueTest);
        *(this as *mut *const rt::Table) =
            &raw const AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstValueTest::destroy(this as *mut AstValueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestGetStringNormalizesOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut AstValueTestGetStringNormalizesOneByteContentTest),
    pub delete: unsafe fn(*mut AstValueTestGetStringNormalizesOneByteContentTest),
    pub set_up: unsafe fn(*mut AstValueTestGetStringNormalizesOneByteContentTest),
    pub tear_down: unsafe fn(*mut AstValueTestGetStringNormalizesOneByteContentTest),
    pub test_body: unsafe fn(*mut AstValueTestGetStringNormalizesOneByteContentTest),
    pub setup: unsafe fn(*mut AstValueTestGetStringNormalizesOneByteContentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<AstValueTestGetStringNormalizesOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTestGetStringNormalizesOneByteContentTestVtable {
        destroy: AstValueTestGetStringNormalizesOneByteContentTest::destroy,
        delete: |p0| unsafe {
            AstValueTestGetStringNormalizesOneByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AstValueTestGetStringNormalizesOneByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestBigIntToBooleanIsTrueTest {
    pub base: AstValueTest,
}

impl AstValueTestBigIntToBooleanIsTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0b0".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b0\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0o0".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o0\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0x0".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0x0\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0b000".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b000\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0o00000".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o00000\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0x000000000".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0x000000000\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"3".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"3\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0b1".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b1\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0o6".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o6\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0xA".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0xA\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0b0000001".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0b0000001\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0o00005000".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0o00005000\")->ToBooleanIsTrue()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Literal::to_boolean_is_true(
                        AstValueTest::new_bigint(this as *mut AstValueTest, c"0x0000D00C0".as_ptr())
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
                            __data: c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"NewBigInt(\"0x0000D00C0\")->ToBooleanIsTrue()".as_ptr(),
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

pub static AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ast_value_test_bigint_to_boolean_is_true_test_test_info() {
    *AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAstValueTestBigIntToBooleanIsTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AstValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BigIntToBooleanIsTrue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_ast_value_test(),
            SuiteApiResolver::<AstValueTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<AstValueTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/ast-value-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrAstValueTestBigIntToBooleanIsTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AstValueTestBigIntToBooleanIsTrueTest>>(TestFactoryImplVtable::<AstValueTestBigIntToBooleanIsTrueTest>::new_ast_value_test_bigint_to_boolean_is_true_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AstValueTestBigIntToBooleanIsTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AstValueTest::construct(this as *mut AstValueTest);
        *(this as *mut *const rt::Table) =
            &raw const AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstValueTest::destroy(this as *mut AstValueTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestBigIntToBooleanIsTrueTestVtable {
    pub destroy: unsafe fn(*mut AstValueTestBigIntToBooleanIsTrueTest),
    pub delete: unsafe fn(*mut AstValueTestBigIntToBooleanIsTrueTest),
    pub set_up: unsafe fn(*mut AstValueTestBigIntToBooleanIsTrueTest),
    pub tear_down: unsafe fn(*mut AstValueTestBigIntToBooleanIsTrueTest),
    pub test_body: unsafe fn(*mut AstValueTestBigIntToBooleanIsTrueTest),
    pub setup: unsafe fn(*mut AstValueTestBigIntToBooleanIsTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<AstValueTestBigIntToBooleanIsTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AstValueTestBigIntToBooleanIsTrueTestVtable {
        destroy: AstValueTestBigIntToBooleanIsTrueTest::destroy,
        delete: |p0| unsafe {
            AstValueTestBigIntToBooleanIsTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AstValueTestBigIntToBooleanIsTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
