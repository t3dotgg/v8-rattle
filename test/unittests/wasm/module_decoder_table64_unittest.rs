// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-decoder-table64-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrTable64DecodingTestImportedTable64Test, UniquePtrTable64DecodingTestInvalidTableLimitsTest,
    UniquePtrTable64DecodingTestTableLimitLEB64Test, allocator, make_unique, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorWasmTable, VectorWasmType};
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
use crate::src::wasm::wasm_module::{WasmModule, WasmTable};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::test_::common::wasm::wasm_macro_gen::entry_count;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_wasm_detected_features;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_table64_decoding_test;
use crate::test_::unittests::test_utils::WithZoneMixinTestWithIsolate;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, has_substr, make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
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
pub struct Table64DecodingTest {
    pub base: WithZoneMixinTestWithIsolate,
    /// Table64 is part of the Memory64 proposal, enabled via WASM_FEATURE_SCOPE
    /// for individual tests.
    pub enabled_features: WasmEnabledFeatures,
}

impl Table64DecodingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const TABLE64_DECODING_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).enabled_features = WasmEnabledFeatures::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn decode_module(
        ret: *mut Result<shared_ptr<WasmModule>>,
        this: *mut Self,
        module_body_bytes: initializer_list<u8>,
    ) {
        // Add the wasm magic and version number automatically.
        rt::object!(
            module_bytes = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    WASM_MAGIC as u8,
                    (WASM_MAGIC >> 8) as u8,
                    (WASM_MAGIC >> 16) as u8,
                    (WASM_MAGIC >> 24) as u8,
                    WASM_VERSION as u8,
                    (WASM_VERSION >> 8) as u8,
                    (WASM_VERSION >> 16) as u8,
                    (WASM_VERSION >> 24) as u8
                ] as *const [u8; 8] as *const u8,
                __size: 8
            })
        );
        VectorWasmType::insert_str(
            module_bytes,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(module_bytes)),
            module_body_bytes,
        );
        let validate_functions = true;
        let mut detected_features = WasmDetectedFeatures::new();
        decode_wasm_module(
            ret,
            (*this).enabled_features,
            vector_of::<VectorWasmType, u8>(module_bytes).to_u8_vector(),
            validate_functions,
            &raw mut detected_features,
        );
        let _result = rt::guard(ret);
        let _cmp = cmp_eq_impl_wasm_detected_features(
            WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                bits: 67108864,
                _of: std::marker::PhantomData,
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
        type_info: std::ptr::null(),
        slots: Table64DecodingTestVtable {
            destroy: Table64DecodingTest::destroy,
            delete: |p0| unsafe {
                Table64DecodingTest::destroy(p0);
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
pub struct Table64DecodingTestTableLimitLEB64Test {
    pub base: Table64DecodingTest,
}

impl Table64DecodingTestTableLimitLEB64Test {
    pub unsafe fn test_body(this: *mut Self) {
        // 2 bytes LEB (32-bit range), no maximum.
        let mut module = rt::room!(Result<shared_ptr<WasmModule>>);
        Table64DecodingTest::decode_module(
            &raw mut module,
            this as *mut Table64DecodingTest,
            initializer_list::<u8> {
                __begin: &[
                    TABLE_SECTION_CODE as u8,
                    5,
                    entry_count!(),
                    FUNC_REF_CODE,
                    LimitsFlags::Memory64NoMaximum as u8,
                    (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((5i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size: 7,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                    let a = Message::shl_string(
                        t.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        ) as *const WasmTable;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &5,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 3 bytes LEB (32-bit range), with maximum.
        {
            let mut t = rt::room!([u8; 11]);
            rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_2.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t
                    } as *const u8,
                    __size: 11,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_2.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                    let a = Message::shl_string(
                        t.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        64,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"12u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &12,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"123u".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &123,
                &raw const (*table).maximum_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 5 bytes LEB (32-bit range), no maximum.
        {
            let mut t = rt::room!([u8; 10]);
            rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_2.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t
                    } as *const u8,
                    __size: 10,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_2.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                    let a = Message::shl_string(
                        t.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"7u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &7,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 10 bytes LEB (32-bit range), with maximum.
        {
            let mut t = rt::room!([u8; 25]);
            rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_2.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t
                    } as *const u8,
                    __size: 25,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_2.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                    let a = Message::shl_string(
                        t.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &4,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1234u".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &1234,
                &raw const (*table).maximum_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 5 bytes LEB maximum, outside 32-bit range (2^32).
        {
            let mut t = rt::room!([u8; 11]);
            rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_2.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t
                    } as *const u8,
                    __size: 11,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_2.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                    let a = Message::shl_string(
                        t.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"uint64_t{1} << 32".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &(1 << 32),
                &raw const (*table).maximum_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 10 bytes LEB maximum, maximum 64-bit value.
        {
            let mut t = rt::room!([u8; 16]);
            rt::temp!(t_2, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_2.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t
                    } as *const u8,
                    __size: 16,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_2.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                    let a = Message::shl_string(
                        t.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMaxUInt64".as_ptr(),
                c"table->maximum_size".as_ptr(),
                MAX_UINT64_STATIC.p(),
                &raw const (*table).maximum_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        rt::temp!(t_4, UniquePtrTable64DecodingTestTableLimitLEB64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Table64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TableLimitLEB64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_table64_decoding_test(),
            SuiteApiResolver::<Table64DecodingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Table64DecodingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrTable64DecodingTestTableLimitLEB64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Table64DecodingTestTableLimitLEB64Test>>(TestFactoryImplVtable::<Table64DecodingTestTableLimitLEB64Test>::new_table64_decoding_test_table_limit_leb64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Table64DecodingTestTableLimitLEB64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Table64DecodingTest::construct(this as *mut Table64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const TABLE64_DECODING_TEST_TABLE_LIMIT_LEB64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Table64DecodingTest::destroy(this as *mut Table64DecodingTest); }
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
    type_info: std::ptr::null(),
    slots: Table64DecodingTestTableLimitLEB64TestVtable {
        destroy: Table64DecodingTestTableLimitLEB64Test::destroy,
        delete: |p0| unsafe {
            Table64DecodingTestTableLimitLEB64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Table64DecodingTestTableLimitLEB64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTestInvalidTableLimitsTest {
    pub base: Table64DecodingTest,
}

impl Table64DecodingTestInvalidTableLimitsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let invalid_limits: u8 = 0x15;
        let mut module = rt::room!(Result<shared_ptr<WasmModule>>);
        Table64DecodingTest::decode_module(
            &raw mut module,
            this as *mut Table64DecodingTest,
            initializer_list::<u8> {
                __begin: &[
                    TABLE_SECTION_CODE as u8,
                    5,
                    entry_count!(),
                    FUNC_REF_CODE,
                    invalid_limits,
                    (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((5i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size: 7,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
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
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
        if !Result::<shared_ptr<WasmModule>>::ok(&raw const module) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                    make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                        has_substr::<27>(t.p(), rt::literal(b"invalid table limits flags\0"));
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"module.error().message()".as_ptr(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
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
                            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            123,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_table64_decoding_test_invalid_table_limits_test_test_info() {
    *TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTable64DecodingTestInvalidTableLimitsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Table64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidTableLimits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            get_type_id_table64_decoding_test(),
            SuiteApiResolver::<Table64DecodingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Table64DecodingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrTable64DecodingTestInvalidTableLimitsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Table64DecodingTestInvalidTableLimitsTest>>(TestFactoryImplVtable::<Table64DecodingTestInvalidTableLimitsTest>::new_table64_decoding_test_invalid_table_limits_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Table64DecodingTestInvalidTableLimitsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Table64DecodingTest::construct(this as *mut Table64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const TABLE64_DECODING_TEST_INVALID_TABLE_LIMITS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Table64DecodingTest::destroy(this as *mut Table64DecodingTest); }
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
    type_info: std::ptr::null(),
    slots: Table64DecodingTestInvalidTableLimitsTestVtable {
        destroy: Table64DecodingTestInvalidTableLimitsTest::destroy,
        delete: |p0| unsafe {
            Table64DecodingTestInvalidTableLimitsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Table64DecodingTestInvalidTableLimitsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTestImportedTable64Test {
    pub base: Table64DecodingTest,
}

impl Table64DecodingTestImportedTable64Test {
    pub unsafe fn test_body(this: *mut Self) {
        // 10 bytes LEB (32-bit range), no maximum.
        let mut module = rt::room!(Result<shared_ptr<WasmModule>>);
        Table64DecodingTest::decode_module(
            &raw mut module,
            this as *mut Table64DecodingTest,
            initializer_list::<u8> {
                __begin: &[
                    IMPORT_SECTION_CODE as u8,
                    18u8,
                    entry_count!(),
                    1u8,
                    b'm',
                    1u8,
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
                ] as *const [u8; 20] as *const u8,
                __size: 20,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = Message::shl_string(
                        t_2.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        ) as *const WasmTable;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &5,
                &raw const (*table).initial_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // 5 bytes LEB (32-bit range), with maximum.
        {
            let mut t_2 = rt::room!([u8; 20]);
            rt::temp!(t_3, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_3.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t_2
                    } as *const u8,
                    __size: 20,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_3.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = Message::shl_string(
                        t_2.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"123u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &123,
                &raw const (*table).initial_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"225u".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &225,
                &raw const (*table).maximum_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 5 bytes LEB maximum, outside 32-bit range.
        {
            let mut t_2 = rt::room!([u8; 20]);
            rt::temp!(t_3, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_3.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t_2
                    } as *const u8,
                    __size: 20,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_3.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = Message::shl_string(
                        t_2.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"uint64_t{1} << 32".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &(1 << 32),
                &raw const (*table).maximum_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 10 bytes LEB maximum, maximum u64.
        {
            let mut t_2 = rt::room!([u8; 25]);
            rt::temp!(t_3, Result<shared_ptr<WasmModule>>);
            Table64DecodingTest::decode_module(
                t_3.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin: {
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
                        &raw const t_2
                    } as *const u8,
                    __size: 25,
                },
            );
            Result::<shared_ptr<WasmModule>>::assign_move(&raw mut module, t_3.live());
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(
                        &raw const module
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = Message::shl_string(
                        t_2.live(),
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(&raw const module)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &VectorWasmTable::size(
                    &raw const (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        table = VectorWasmTable::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(&raw const module)).arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*table).has_maximum_size),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WasmTable::is_table64(table)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMaxUInt64".as_ptr(),
                c"table->maximum_size".as_ptr(),
                MAX_UINT64_STATIC.p(),
                &raw const (*table).maximum_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_table64_decoding_test_imported_table64_test_test_info() {
    *TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTable64DecodingTestImportedTable64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Table64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ImportedTable64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_table64_decoding_test(),
            SuiteApiResolver::<Table64DecodingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<Table64DecodingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrTable64DecodingTestImportedTable64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Table64DecodingTestImportedTable64Test>>(TestFactoryImplVtable::<Table64DecodingTestImportedTable64Test>::new_table64_decoding_test_imported_table64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Table64DecodingTestImportedTable64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Table64DecodingTest::construct(this as *mut Table64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const TABLE64_DECODING_TEST_IMPORTED_TABLE64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Table64DecodingTest::destroy(this as *mut Table64DecodingTest); }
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
    type_info: std::ptr::null(),
    slots: Table64DecodingTestImportedTable64TestVtable {
        destroy: Table64DecodingTestImportedTable64Test::destroy,
        delete: |p0| unsafe {
            Table64DecodingTestImportedTable64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Table64DecodingTestImportedTable64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
