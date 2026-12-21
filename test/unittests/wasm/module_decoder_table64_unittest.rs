// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-decoder-table64-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrTable64DecodingTestImportedTable64Test, UniquePtrTable64DecodingTestInvalidTableLimitsTest,
    UniquePtrTable64DecodingTestTableLimitLEB64Test, allocator, make_unique, shared_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::v8_fatal;
use crate::src::base::vector::vector_of;
use crate::src::common::globals::{MAX_UINT64, MAX_UINT64_STATIC};
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::wasm_constants::{
    EXTERNAL_TABLE, EXTERN_REF_CODE, FUNC_REF_CODE, IMPORT_SECTION_CODE, LimitsFlags, TABLE_SECTION_CODE, WASM_MAGIC,
    WASM_VERSION,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_result::Result;
use crate::test_::common::wasm::wasm_macro_gen::entry_count;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_wasm_detected_features;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_table64_decoding_test;
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, has_substr, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, expect_eq, expect_eq_2, expect_eq_3,
    expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest {
    pub base: TestWithIsolateAndZone,
    /// Table64 is part of the Memory64 proposal, enabled via WASM_FEATURE_SCOPE
    /// for individual tests.
    pub enabled_features: WasmEnabledFeatures,
}

rt::derives!(Table64DecodingTest, base: TestWithIsolateAndZone);

impl Table64DecodingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TABLE64_DECODING_TEST_VTABLE));
        self.m().enabled_features = WasmEnabledFeatures::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn decode_module(
        &self,
        ret: Ptr<Result<shared_ptr<WasmModule>>>,
        module_body_bytes: initializer_list<u8>,
    ) {
        // Add the wasm magic and version number automatically.
        rt::scoped!(vector<u8, allocator<u8>>, module_bytes = vector::from_initializer_list(initializer_list::of(&[WASM_MAGIC as u8, (WASM_MAGIC >> 8) as u8, (WASM_MAGIC >> 16) as u8, (WASM_MAGIC >> 24) as u8, WASM_VERSION as u8, (WASM_VERSION >> 8) as u8, (WASM_VERSION >> 16) as u8, (WASM_VERSION >> 24) as u8])));
        module_bytes.insert_str(__wrap_iter::from_ptr(module_bytes.end_mut()), module_body_bytes);
        let validate_functions = true;
        let mut detected_features = WasmDetectedFeatures::new();
        decode_wasm_module(
            ret,
            self.enabled_features,
            vector_of(module_bytes.p()).to_vector(),
            validate_functions,
            detected_features.p(),
        );
        let _result = rt::guard(ret);
        let _cmp = cmp_eq_impl_wasm_detected_features(
            WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                bits: 67108864,
                _of: PhantomData,
            }),
            detected_features,
        );
        rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::memory64}} == detected_features");
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTestVtable {
    pub destroy: unsafe fn(*mut Table64DecodingTest),
    pub delete: unsafe fn(*mut Table64DecodingTest),
    pub set_up: unsafe fn(*mut Table64DecodingTest),
    pub tear_down: unsafe fn(*mut Table64DecodingTest),
    pub test_body: unsafe fn(*mut Table64DecodingTest),
    pub setup: unsafe fn(*mut Table64DecodingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TABLE64_DECODING_TEST_VTABLE: rt::Const<(rt::VTable<Table64DecodingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: Table64DecodingTestVtable {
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
pub struct Table64DecodingTestTableLimitLEB64Test {
    pub base: Table64DecodingTest,
}

rt::derives!(Table64DecodingTestTableLimitLEB64Test, base: Table64DecodingTest);

impl Table64DecodingTestTableLimitLEB64Test {
    pub unsafe fn test_body(&self) {
        // 2 bytes LEB (32-bit range), no maximum.
        rt::object!(Result<shared_ptr<WasmModule>>, mut module = self.decode_module(initializer_list::of(&[TABLE_SECTION_CODE as u8, 5, entry_count!(), FUNC_REF_CODE, LimitsFlags::Memory64NoMaximum as u8, (5 & (1u8 << 7).wrapping_sub(1)) | 0x80, ((5i32 >> 7) & ((1 << 7) - 1)) as u8])));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        53,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            54
        );
        let mut table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 5),
            table.initial_size.p(),
            c"5u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            56
        );
        expect_false!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            57
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            58
        );
        // 3 bytes LEB (32-bit range), with maximum.
        {
            let mut t = rt::room!([u8; 11]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_2 = self.decode_module(initializer_list::<u8>::of({
                    t = [
                        TABLE_SECTION_CODE as u8,
                        9,
                        entry_count!(),
                        EXTERN_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((12i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((12i32 >> 14) & ((1 << 7) - 1)) as u8,
                        (123 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((123i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((123i32 >> 14) & ((1 << 7) - 1)) as u8,
                    ];
                    t.p().raw()
                }))
            );
            module.assign_move(t_2);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        64,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            65
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 12),
            table.initial_size.p(),
            c"12u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            67
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            68
        );
        expect_eq!(
            Ptr::to(&mut 123),
            table.maximum_size.p(),
            u32,
            usize,
            c"123u",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            69
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            70
        );
        // 5 bytes LEB (32-bit range), no maximum.
        {
            let mut t = rt::room!([u8; 10]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_2 = self.decode_module(initializer_list::<u8>::of({
                    t = [
                        TABLE_SECTION_CODE as u8,
                        8,
                        entry_count!(),
                        EXTERN_REF_CODE,
                        LimitsFlags::Memory64NoMaximum as u8,
                        (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((7usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((7usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((7usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((7usize >> 28) & ((1 << 7) - 1)) as u8,
                    ];
                    t.p().raw()
                }))
            );
            module.assign_move(t_2);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        75,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            76
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 7),
            table.initial_size.p(),
            c"7u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            78
        );
        expect_false!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            79
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            80
        );
        // 10 bytes LEB (32-bit range), with maximum.
        {
            let mut t = rt::room!([u8; 25]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_2 = self.decode_module(initializer_list::<u8>::of({
                    t = [
                        TABLE_SECTION_CODE as u8,
                        23,
                        entry_count!(),
                        FUNC_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((4usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((4usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((4usize >> 63) & ((1 << 7) - 1)) as u8,
                        (210 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((1234usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1234usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((1234usize >> 63) & ((1 << 7) - 1)) as u8,
                    ];
                    t.p().raw()
                }))
            );
            module.assign_move(t_2);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        86,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            87
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 4),
            table.initial_size.p(),
            c"4u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            89
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            90
        );
        expect_eq!(
            Ptr::to(&mut 1234),
            table.maximum_size.p(),
            u32,
            usize,
            c"1234u",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            91
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            92
        );
        // 5 bytes LEB maximum, outside 32-bit range (2^32).
        {
            let mut t = rt::room!([u8; 11]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_2 = self.decode_module(initializer_list::<u8>::of({
                    t = [
                        TABLE_SECTION_CODE as u8,
                        9,
                        entry_count!(),
                        FUNC_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        (((1usize << 32) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((((1usize << 32) >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((((1usize << 32) >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((((1usize << 32) >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1usize << 32) >> 28) & ((1 << 7) - 1)) as u8,
                    ];
                    t.p().raw()
                }))
            );
            module.assign_move(t_2);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        98,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            99
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 0),
            table.initial_size.p(),
            c"0u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            101
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            102
        );
        expect_eq!(
            Ptr::to(&mut (1 << 32)),
            table.maximum_size.p(),
            usize,
            usize,
            c"uint64_t{1} << 32",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            103
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            104
        );
        // 10 bytes LEB maximum, maximum 64-bit value.
        {
            let mut t = rt::room!([u8; 16]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_2 = self.decode_module(initializer_list::<u8>::of({
                    t = [
                        TABLE_SECTION_CODE as u8,
                        14,
                        entry_count!(),
                        FUNC_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        ((MAX_UINT64 & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((MAX_UINT64 >> 63) & ((1 << 7) - 1)) as u8,
                    ];
                    t.p().raw()
                }))
            );
            module.assign_move(t_2);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        110,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            111
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 0),
            table.initial_size.p(),
            c"0u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            113
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            114
        );
        expect_eq!(
            MAX_UINT64_STATIC.p(),
            table.maximum_size.p(),
            usize,
            usize,
            c"kMaxUInt64",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            115
        );
        expect_true!(
            gtest_are_,
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            116
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Table64DecodingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TableLimitLEB64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_table64_decoding_test(), SuiteApiResolver::<Table64DecodingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), 49), SuiteApiResolver::<Table64DecodingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTable64DecodingTestTableLimitLEB64Test>(TestFactoryImpl::<Table64DecodingTestTableLimitLEB64Test>::new_table64_decoding_test_table_limit_leb64_test())).0).release().cast())
    };
}

impl Table64DecodingTestTableLimitLEB64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Table64DecodingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TABLE64_DECODING_TEST_TABLE_LIMIT_LEB64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Table64DecodingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTestTableLimitLEB64TestVtable {
    pub destroy: unsafe fn(*mut Table64DecodingTestTableLimitLEB64Test),
    pub delete: unsafe fn(*mut Table64DecodingTestTableLimitLEB64Test),
    pub set_up: unsafe fn(*mut Table64DecodingTestTableLimitLEB64Test),
    pub tear_down: unsafe fn(*mut Table64DecodingTestTableLimitLEB64Test),
    pub test_body: unsafe fn(*mut Table64DecodingTestTableLimitLEB64Test),
    pub setup: unsafe fn(*mut Table64DecodingTestTableLimitLEB64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TABLE64_DECODING_TEST_TABLE_LIMIT_LEB64_TEST_VTABLE: rt::Const<(
    rt::VTable<Table64DecodingTestTableLimitLEB64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Table64DecodingTestTableLimitLEB64TestVtable {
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
pub struct Table64DecodingTestInvalidTableLimitsTest {
    pub base: Table64DecodingTest,
}

rt::derives!(Table64DecodingTestInvalidTableLimitsTest, base: Table64DecodingTest);

impl Table64DecodingTestInvalidTableLimitsTest {
    pub unsafe fn test_body(&self) {
        let invalid_limits: u8 = 0x15;
        rt::object!(Result<shared_ptr<WasmModule>>, mut module = self.decode_module(initializer_list::of(&[TABLE_SECTION_CODE as u8, 5, entry_count!(), FUNC_REF_CODE, invalid_limits, (5 & (1u8 << 7).wrapping_sub(1)) | 0x80, ((5i32 >> 7) & ((1 << 7) - 1)) as u8])));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        123,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        if !module.ok() {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<27>(Ptr::new(rt::literal(b"invalid table limits flags\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"module.error().message()".p(), module.error().message());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(),
                        123,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_table64_decoding_test_invalid_table_limits_test_test_info() {
    *TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Table64DecodingTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidTableLimits".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_type_id_table64_decoding_test(), SuiteApiResolver::<Table64DecodingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), 119), SuiteApiResolver::<Table64DecodingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTable64DecodingTestInvalidTableLimitsTest>(TestFactoryImpl::<Table64DecodingTestInvalidTableLimitsTest>::new_table64_decoding_test_invalid_table_limits_test())).0).release().cast())
    };
}

impl Table64DecodingTestInvalidTableLimitsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Table64DecodingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Table64DecodingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTestInvalidTableLimitsTestVtable {
    pub destroy: unsafe fn(*mut Table64DecodingTestInvalidTableLimitsTest),
    pub delete: unsafe fn(*mut Table64DecodingTestInvalidTableLimitsTest),
    pub set_up: unsafe fn(*mut Table64DecodingTestInvalidTableLimitsTest),
    pub tear_down: unsafe fn(*mut Table64DecodingTestInvalidTableLimitsTest),
    pub test_body: unsafe fn(*mut Table64DecodingTestInvalidTableLimitsTest),
    pub setup: unsafe fn(*mut Table64DecodingTestInvalidTableLimitsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_VTABLE: rt::Const<(
    rt::VTable<Table64DecodingTestInvalidTableLimitsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Table64DecodingTestInvalidTableLimitsTestVtable {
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
pub struct Table64DecodingTestImportedTable64Test {
    pub base: Table64DecodingTest,
}

rt::derives!(Table64DecodingTestImportedTable64Test, base: Table64DecodingTest);

impl Table64DecodingTestImportedTable64Test {
    pub unsafe fn test_body(&self) {
        // 10 bytes LEB (32-bit range), no maximum.
        rt::object!(Result<shared_ptr<WasmModule>>, mut module = self.decode_module(initializer_list::of(&[
            IMPORT_SECTION_CODE as u8,
            18,
            entry_count!(),
            1,
            b'm',
            1,
            b't',
            EXTERNAL_TABLE,
            FUNC_REF_CODE,
            LimitsFlags::Memory64NoMaximum as u8,
            (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((5usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((5usize >> 63) & ((1 << 7) - 1)) as u8,
        ])));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t_2 = Message::construct());
                let a = t_2.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_4 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        131,
                        t_4.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            132
        );
        let mut table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 5),
            table.initial_size.p(),
            c"5u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            134
        );
        expect_false!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            135
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            136
        );
        // 5 bytes LEB (32-bit range), with maximum.
        {
            let mut t_2 = rt::room!([u8; 20]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_3 = self.decode_module(initializer_list::<u8>::of({
                    t_2 = [
                        IMPORT_SECTION_CODE as u8,
                        18,
                        entry_count!(),
                        1,
                        b'm',
                        1,
                        b't',
                        EXTERNAL_TABLE,
                        FUNC_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        (123 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((123usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((123usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((123usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((123usize >> 28) & ((1 << 7) - 1)) as u8,
                        (225 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((225usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((225usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((225usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((225usize >> 28) & ((1 << 7) - 1)) as u8,
                    ];
                    t_2.p().raw()
                }))
            );
            module.assign_move(t_3);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t_2 = Message::construct());
                let a = t_2.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_3 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_4 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        142,
                        t_3.to_basic_string_view()
                    )
                );
                t_4.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            143
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 123),
            table.initial_size.p(),
            c"123u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            145
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            146
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            147
        );
        expect_eq!(
            Ptr::to(&mut 225),
            table.maximum_size.p(),
            u32,
            usize,
            c"225u",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            148
        );
        // 5 bytes LEB maximum, outside 32-bit range.
        {
            let mut t_2 = rt::room!([u8; 20]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_3 = self.decode_module(initializer_list::<u8>::of({
                    t_2 = [
                        IMPORT_SECTION_CODE as u8,
                        18,
                        entry_count!(),
                        1,
                        b'm',
                        1,
                        b't',
                        EXTERNAL_TABLE,
                        FUNC_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((0usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((0usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((0usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((0usize >> 28) & ((1 << 7) - 1)) as u8,
                        (((1usize << 32) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((((1usize << 32) >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((((1usize << 32) >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((((1usize << 32) >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1usize << 32) >> 28) & ((1 << 7) - 1)) as u8,
                    ];
                    t_2.p().raw()
                }))
            );
            module.assign_move(t_3);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t_2 = Message::construct());
                let a = t_2.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_3 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_4 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        155,
                        t_3.to_basic_string_view()
                    )
                );
                t_4.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            156
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 0),
            table.initial_size.p(),
            c"0u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            158
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            159
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            160
        );
        expect_eq!(
            Ptr::to(&mut (1 << 32)),
            table.maximum_size.p(),
            usize,
            usize,
            c"uint64_t{1} << 32",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            161
        );
        // 10 bytes LEB maximum, maximum u64.
        {
            let mut t_2 = rt::room!([u8; 25]);
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                t_3 = self.decode_module(initializer_list::<u8>::of({
                    t_2 = [
                        IMPORT_SECTION_CODE as u8,
                        23,
                        entry_count!(),
                        1,
                        b'm',
                        1,
                        b't',
                        EXTERNAL_TABLE,
                        FUNC_REF_CODE,
                        LimitsFlags::Memory64WithMaximum as u8,
                        (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((0usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((0usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((0usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((0usize >> 28) & ((1 << 7) - 1)) as u8,
                        ((MAX_UINT64 & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((MAX_UINT64 >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((MAX_UINT64 >> 63) & ((1 << 7) - 1)) as u8,
                    ];
                    t_2.p().raw()
                }))
            );
            module.assign_move(t_3);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(module.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t_2 = Message::construct());
                let a = t_2.shl_string(module.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc");
                rt::object!(
                    string,
                    t_3 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"module.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_4 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        167,
                        t_3.to_basic_string_view()
                    )
                );
                t_4.assign(a);
            }
        }
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.value().tables.size()),
            u32,
            usize,
            c"1u",
            c"module.value()->tables.size()",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            168
        );
        table = module.value().tables.index_mut(0);
        expect_eq_3!(
            Ptr::to(&mut 0),
            table.initial_size.p(),
            c"0u",
            c"table->initial_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            170
        );
        expect_true!(
            table.has_maximum_size,
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->has_maximum_size",
            171
        );
        expect_true!(
            table.is_table64(),
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            c"table->is_table64()",
            172
        );
        expect_eq_2!(
            MAX_UINT64_STATIC.p(),
            table.maximum_size.p(),
            usize,
            usize,
            c"kMaxUInt64",
            c"table->maximum_size",
            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc",
            173
        );
    }
}

pub static TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_table64_decoding_test_imported_table64_test_test_info() {
    *TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Table64DecodingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ImportedTable64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_table64_decoding_test(), SuiteApiResolver::<Table64DecodingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), 126), SuiteApiResolver::<Table64DecodingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTable64DecodingTestImportedTable64Test>(TestFactoryImpl::<Table64DecodingTestImportedTable64Test>::new_table64_decoding_test_imported_table64_test())).0).release().cast())
    };
}

impl Table64DecodingTestImportedTable64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Table64DecodingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Table64DecodingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTestImportedTable64TestVtable {
    pub destroy: unsafe fn(*mut Table64DecodingTestImportedTable64Test),
    pub delete: unsafe fn(*mut Table64DecodingTestImportedTable64Test),
    pub set_up: unsafe fn(*mut Table64DecodingTestImportedTable64Test),
    pub tear_down: unsafe fn(*mut Table64DecodingTestImportedTable64Test),
    pub test_body: unsafe fn(*mut Table64DecodingTestImportedTable64Test),
    pub setup: unsafe fn(*mut Table64DecodingTestImportedTable64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_VTABLE: rt::Const<(
    rt::VTable<Table64DecodingTestImportedTable64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Table64DecodingTestImportedTable64TestVtable {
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
