// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/ast-value-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrAstValueTestAstRawStringAsArrayIndexTest, UniquePtrAstValueTestBigIntToBooleanIsTrueTest,
    UniquePtrAstValueTestGetStringNormalizesOneByteContentTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::ast::ast::{AstNodeFactory, Literal};
use crate::src::ast::ast_value_factory::{AstBigInt, AstRawString, AstValueFactory};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, NO_SOURCE_POSITION};
use crate::src::handles::handles::DirectHandle;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::string::{SeqTwoByteString, SharedStringAccessGuardIfNeeded, String};
use crate::src::utils::memcopy::copy_chars_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_ast_value_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_3, expect_false,
    expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTest {
    pub base: TestWithIsolateAndZone,
    pub ast_value_factory: AstValueFactory,
    pub ast_node_factory: AstNodeFactory,
}

rt::derives!(AstValueTest, base: TestWithIsolateAndZone);

impl AstValueTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(AST_VALUE_TEST_VTABLE));
        self.ast_value_factory.destroy();
        TestWithIsolateAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(AST_VALUE_TEST_VTABLE));
        self.ast_value_factory.construct(
            self.zone(),
            TestWithIsolate::i_isolate(self).ast_string_constants(),
            HashSeed::from_isolate(TestWithIsolate::i_isolate(self)),
        );
        self.m().ast_node_factory = AstNodeFactory::new(self.ast_value_factory.p(), self.zone());
    }

    #[inline]
    pub unsafe fn new_bigint(&self, str_: Ptr<i8>) -> Ptr<Literal> {
        self.ast_node_factory.new_bigint_literal(AstBigInt::new(str_), NO_SOURCE_POSITION)
    }

    #[inline]
    pub unsafe fn get_one_byte_string(&self, str_: Ptr<i8>) -> Ptr<AstRawString> {
        self.ast_value_factory.get_one_byte_string_str(str_)
    }

    #[inline]
    pub unsafe fn create_two_byte_string(&self, str_: Ptr<i8>) -> DirectHandle<String> {
        let length = rt::strlen(str_) as i32;
        let result = <DirectHandle<SeqTwoByteString>>::from_handle(
            TestWithIsolate::i_isolate(self)
                .factory()
                .new_raw_two_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        copy_chars_i8_u16(result.get_chars(no_gc).raw(), str_.raw(), length as usize);
        DirectHandle::from_direct_handle_seq_two_byte_string(result)
    }

    #[inline]
    pub unsafe fn create_two_byte_string_with_non_one_byte(&self) -> DirectHandle<String> {
        let result = <DirectHandle<SeqTwoByteString>>::from_handle(
            TestWithIsolate::i_isolate(self)
                .factory()
                .new_raw_two_byte_string(1, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        *result.get_chars(no_gc).add(0).m() = 0x1234;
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
    type_info: ptr::null(),
    slots: AstValueTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestAstRawStringAsArrayIndexTest {
    pub base: AstValueTest,
}

rt::derives!(AstValueTestAstRawStringAsArrayIndexTest, base: AstValueTest);

impl AstValueTestAstRawStringAsArrayIndexTest {
    pub unsafe fn test_body(&self) {
        let test_as_array_index = move |str_: Ptr<i8>, expected_success: bool, expected_index: u32| {
            let one_byte = self.get_one_byte_string(str_);
            expect_true!(
                one_byte.is_one_byte(),
                c"../../test/unittests/parser/ast-value-unittest.cc",
                c"one_byte->is_one_byte()",
                58
            );
            let mut index: u32 = 0;
            expect_eq!(
                Ptr::to(&mut one_byte.as_array_index(index.p())),
                expected_success.p(),
                bool,
                bool,
                c"one_byte->AsArrayIndex(&index)",
                c"expected_success",
                c"../../test/unittests/parser/ast-value-unittest.cc",
                60
            );
            if expected_success {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"index".p(), c"expected_index".p(), index.p(), expected_index.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/parser/ast-value-unittest.cc".p(),
                            62,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
        };
        // Cached array index (length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH).
        test_as_array_index(c"0".p(), true, 0);
        test_as_array_index(c"1".p(), true, 1);
        test_as_array_index(c"1234567".p(), true, 1234567);
        // Uncached array index (length > 7 and <= Name::MAX_ARRAY_INDEX_SIZE).
        test_as_array_index(c"12345678".p(), true, 12345678);
        test_as_array_index(c"1000000000".p(), true, 1000000000);
        // Max valid array index (4294967294).
        test_as_array_index(c"4294967294".p(), true, 0xfffffffe);
        // Overflow (length 10, > 4294967294).
        test_as_array_index(c"4294967295".p(), false, 0);
        test_as_array_index(c"5000000000".p(), false, 0);
        // Overflow (length > 10, > Name::MAX_ARRAY_INDEX_SIZE).
        test_as_array_index(c"10000000000".p(), false, 0);
        // Non-index strings.
        test_as_array_index(c"01".p(), false, 0);
        test_as_array_index(c"foo".p(), false, 0);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AstValueTest".p(), rt::zeroed!(allocator<i8>))).0), c"AstRawStringAsArrayIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/ast-value-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_type_id_ast_value_test(), SuiteApiResolver::<AstValueTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/ast-value-unittest.cc".p(), 54), SuiteApiResolver::<AstValueTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/ast-value-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAstValueTestAstRawStringAsArrayIndexTest>(TestFactoryImpl::<AstValueTestAstRawStringAsArrayIndexTest>::new_ast_value_test_ast_raw_string_as_array_index_test())).0).release().cast())
    };
}

impl AstValueTestAstRawStringAsArrayIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AstValueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(AST_VALUE_TEST_AST_RAW_STRING_AS_ARRAY_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AstValueTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AstValueTestAstRawStringAsArrayIndexTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestGetStringNormalizesOneByteContentTest {
    pub base: AstValueTest,
}

rt::derives!(AstValueTestGetStringNormalizesOneByteContentTest, base: AstValueTest);

impl AstValueTestGetStringNormalizesOneByteContentTest {
    pub unsafe fn test_body(&self) {
        let two_byte_str = self.create_two_byte_string(c"1000000000".p());
        expect_true!(
            two_byte_str.is_two_byte_representation(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"two_byte_str->IsTwoByteRepresentation()",
            92
        );
        let raw: Ptr<AstRawString> = {
            let a = two_byte_str.deref();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            self.ast_value_factory.get_string(a, t)
        };
        expect_true!(
            raw.is_one_byte(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"raw->is_one_byte()",
            95
        );
        let mut index: u32 = 0;
        expect_true!(
            raw.as_array_index(index.p()),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"raw->AsArrayIndex(&index)",
            97
        );
        expect_eq_3!(
            index.p(),
            Ptr::to(&mut 1000000000),
            c"index",
            c"1000000000u",
            c"../../test/unittests/parser/ast-value-unittest.cc",
            98
        );
        // Also check that internalizing a two-byte integer-index string (unhashed or
        // pre-hashed) canonicalizes it to one-byte in the StringTable.
        let internalized_unhashed =
            TestWithIsolate::i_isolate(self).factory().internalize_string_direct_handle_string(two_byte_str);
        expect_true!(
            internalized_unhashed.is_one_byte_representation(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"internalized_unhashed->IsOneByteRepresentation()",
            104
        );
        let prehashed_two_byte_str = self.create_two_byte_string(c"1000000001".p());
        prehashed_two_byte_str.ensure_raw_hash();
        let internalized_prehashed =
            TestWithIsolate::i_isolate(self).factory().internalize_string_direct_handle_string(prehashed_two_byte_str);
        expect_true!(
            internalized_prehashed.is_one_byte_representation(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"internalized_prehashed->IsOneByteRepresentation()",
            111
        );
        let non_one_byte_str = self.create_two_byte_string_with_non_one_byte();
        expect_true!(
            non_one_byte_str.is_two_byte_representation(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"non_one_byte_str->IsTwoByteRepresentation()",
            114
        );
        let raw_non_one_byte: Ptr<AstRawString> = {
            let a = non_one_byte_str.deref();
            rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
            self.ast_value_factory.get_string(a, t)
        };
        expect_false!(
            raw_non_one_byte.is_one_byte(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"raw_non_one_byte->is_one_byte()",
            117
        );
        expect_false_2!(
            raw_non_one_byte.as_array_index(index.p()),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"raw_non_one_byte->AsArrayIndex(&index)",
            118
        );
    }
}

pub static AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ast_value_test_get_string_normalizes_one_byte_content_test_test_info() {
    *AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AstValueTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetStringNormalizesOneByteContent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/ast-value-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_type_id_ast_value_test(), SuiteApiResolver::<AstValueTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/ast-value-unittest.cc".p(), 90), SuiteApiResolver::<AstValueTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/ast-value-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAstValueTestGetStringNormalizesOneByteContentTest>(TestFactoryImpl::<AstValueTestGetStringNormalizesOneByteContentTest>::new_ast_value_test_get_string_normalizes_one_byte_content_test())).0).release().cast())
    };
}

impl AstValueTestGetStringNormalizesOneByteContentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AstValueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(AST_VALUE_TEST_GET_STRING_NORMALIZES_ONE_BYTE_CONTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AstValueTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AstValueTestGetStringNormalizesOneByteContentTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstValueTestBigIntToBooleanIsTrueTest {
    pub base: AstValueTest,
}

rt::derives!(AstValueTestBigIntToBooleanIsTrueTest, base: AstValueTest);

impl AstValueTestBigIntToBooleanIsTrueTest {
    pub unsafe fn test_body(&self) {
        expect_false!(
            self.new_bigint(c"0".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0\")->ToBooleanIsTrue()",
            122
        );
        expect_false!(
            self.new_bigint(c"0b0".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0b0\")->ToBooleanIsTrue()",
            123
        );
        expect_false!(
            self.new_bigint(c"0o0".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0o0\")->ToBooleanIsTrue()",
            124
        );
        expect_false!(
            self.new_bigint(c"0x0".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0x0\")->ToBooleanIsTrue()",
            125
        );
        expect_false!(
            self.new_bigint(c"0b000".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0b000\")->ToBooleanIsTrue()",
            126
        );
        expect_false!(
            self.new_bigint(c"0o00000".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0o00000\")->ToBooleanIsTrue()",
            127
        );
        expect_false!(
            self.new_bigint(c"0x000000000".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0x000000000\")->ToBooleanIsTrue()",
            128
        );
        expect_true!(
            self.new_bigint(c"3".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"3\")->ToBooleanIsTrue()",
            130
        );
        expect_true!(
            self.new_bigint(c"0b1".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0b1\")->ToBooleanIsTrue()",
            131
        );
        expect_true!(
            self.new_bigint(c"0o6".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0o6\")->ToBooleanIsTrue()",
            132
        );
        expect_true!(
            self.new_bigint(c"0xA".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0xA\")->ToBooleanIsTrue()",
            133
        );
        expect_true!(
            self.new_bigint(c"0b0000001".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0b0000001\")->ToBooleanIsTrue()",
            134
        );
        expect_true!(
            self.new_bigint(c"0o00005000".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0o00005000\")->ToBooleanIsTrue()",
            135
        );
        expect_true_2!(
            self.new_bigint(c"0x0000D00C0".p()).to_boolean_is_true(),
            c"../../test/unittests/parser/ast-value-unittest.cc",
            c"NewBigInt(\"0x0000D00C0\")->ToBooleanIsTrue()",
            136
        );
    }
}

pub static AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ast_value_test_bigint_to_boolean_is_true_test_test_info() {
    *AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AstValueTest".p(), rt::zeroed!(allocator<i8>))).0), c"BigIntToBooleanIsTrue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/ast-value-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_ast_value_test(), SuiteApiResolver::<AstValueTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/ast-value-unittest.cc".p(), 121), SuiteApiResolver::<AstValueTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/ast-value-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAstValueTestBigIntToBooleanIsTrueTest>(TestFactoryImpl::<AstValueTestBigIntToBooleanIsTrueTest>::new_ast_value_test_bigint_to_boolean_is_true_test())).0).release().cast())
    };
}

impl AstValueTestBigIntToBooleanIsTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AstValueTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(AST_VALUE_TEST_BIGINT_TO_BOOLEAN_IS_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AstValueTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AstValueTestBigIntToBooleanIsTrueTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
