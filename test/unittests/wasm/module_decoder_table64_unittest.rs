// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-decoder-table64-unittest.cc

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_5d75, unique_ptr_64e7, unique_ptr_fd73};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_WasmTable};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_256_c0fd9;
use crate::src::common::globals::{kMaxUInt64, kMaxUInt64_};
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::wasm_constants::{
    kExternRefCode, kExternalTable, kFuncRefCode, kImportSectionCode, kMemory64NoMaximum, kMemory64WithMaximum,
    kTableSectionCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmModule, WasmTable};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_9569;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    HasSubstrMatcher_string, MakePredicateFormatterFromMatcher_6e65,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Table64DecodingTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    HasSubstr, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
    /// Table64 is part of the Memory64 proposal, enabled via WASM_FEATURE_SCOPE
    /// for individual tests.
    pub enabled_features_: WasmEnabledFeatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_vtable {
    pub destroy: unsafe fn(*mut Table64DecodingTest),
    pub delete: unsafe fn(*mut Table64DecodingTest),
    pub SetUp: unsafe fn(*mut Table64DecodingTest),
    pub TearDown: unsafe fn(*mut Table64DecodingTest),
    pub TestBody: unsafe fn(*mut Table64DecodingTest),
    pub Setup: unsafe fn(*mut Table64DecodingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Table64DecodingTest_VTABLE: rt::Const<(rt::VTable<Table64DecodingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Table64DecodingTest_vtable {
            destroy: Table64DecodingTest::dtor,
            delete: |p0| unsafe {
                Table64DecodingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Table64DecodingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const Table64DecodingTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).enabled_features_ = WasmEnabledFeatures::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn DecodeModule(
        ret: *mut Result_<shared_ptr<WasmModule>>,
        this: *mut Self,
        module_body_bytes: initializer_list<u8>,
    ) {
        // Add the wasm magic and version number automatically.
        rt::local!(module_bytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_494ed(
            module_bytes,
            initializer_list::<u8> {
                __begin_: &[
                    kWasmMagic as u8,
                    (kWasmMagic >> 8) as u8,
                    (kWasmMagic >> 16) as u8,
                    (kWasmMagic >> 24) as u8,
                    kWasmVersion as u8,
                    (kWasmVersion >> 8) as u8,
                    (kWasmVersion >> 16) as u8,
                    (kWasmVersion >> 24) as u8,
                ] as *const [u8; 8] as *const u8,
                __size_: 8,
            },
        );
        let _module_bytes = rt::guard(module_bytes);
        vector_JsType::insert___wrap_iter_const_u8_ptr_initializer_list_u8(
            module_bytes,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(module_bytes)),
            module_body_bytes,
        );
        let kValidateFunctions = true;
        let mut detected_features = WasmDetectedFeatures::new();
        DecodeWasmModule(
            ret,
            (*this).enabled_features_,
            base_VectorOf_T_256_c0fd9::<u8>(module_bytes).to_Vector_const_u8_u8(),
            kValidateFunctions,
            &raw mut detected_features,
        );
        let _result = rt::guard(ret);
        let _cmp = CmpEQImpl_9569(
            WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(EnumSet::<WasmDetectedFeature, usize> {
                bits_: 67108864,
                _of: std::marker::PhantomData,
            }),
            detected_features,
        );
        rt::check!(_cmp, V8_Fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::memory64}} == detected_features");
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_TableLimitLEB64_Test {
    pub base: Table64DecodingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_TableLimitLEB64_Test_vtable {
    pub destroy: unsafe fn(*mut Table64DecodingTest_TableLimitLEB64_Test),
    pub delete: unsafe fn(*mut Table64DecodingTest_TableLimitLEB64_Test),
    pub SetUp: unsafe fn(*mut Table64DecodingTest_TableLimitLEB64_Test),
    pub TearDown: unsafe fn(*mut Table64DecodingTest_TableLimitLEB64_Test),
    pub TestBody: unsafe fn(*mut Table64DecodingTest_TableLimitLEB64_Test),
    pub Setup: unsafe fn(*mut Table64DecodingTest_TableLimitLEB64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Table64DecodingTest_TableLimitLEB64_Test_VTABLE: rt::Const<(
    rt::VTable<Table64DecodingTest_TableLimitLEB64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Table64DecodingTest_TableLimitLEB64_Test_vtable {
        destroy: Table64DecodingTest_TableLimitLEB64_Test::dtor,
        delete: |p0| unsafe {
            Table64DecodingTest_TableLimitLEB64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Table64DecodingTest_TableLimitLEB64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Table64DecodingTest_TableLimitLEB64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Table64DecodingTest::ctor(this as *mut Table64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const Table64DecodingTest_TableLimitLEB64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 2 bytes LEB (32-bit range), no maximum.
        let mut module = rt::room!(Result_<shared_ptr<WasmModule>>);
        Table64DecodingTest::DecodeModule(
            &raw mut module,
            this as *mut Table64DecodingTest,
            initializer_list::<u8> {
                __begin_: &[
                    kTableSectionCode as u8,
                    5,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kFuncRefCode,
                    kMemory64NoMaximum,
                    ((5i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((5i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_string(
                        t_1.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let mut table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        ) as *const WasmTable;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &5,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 3 bytes LEB (32-bit range), with maximum.
        {
            let mut t_20 = rt::room!([u8; 11]);
            rt::temp!(t_19, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_19.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_20 = [
                            kTableSectionCode as u8,
                            9,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            kExternRefCode,
                            kMemory64WithMaximum,
                            ((12i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((12i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((12i32 >> 14) & ((1 << 7) - 1)) as u8,
                            ((123i32 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((123i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((123i32 >> 14) & ((1 << 7) - 1)) as u8,
                        ];
                        &raw const t_20
                    } as *const u8,
                    __size_: 11,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_19.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = Message::op_shl_string(
                        t_21.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        64,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"12u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &12,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"123u".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &123,
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        // 5 bytes LEB (32-bit range), no maximum.
        {
            let mut t_43 = rt::room!([u8; 10]);
            rt::temp!(t_42, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_42.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_43 = [
                            kTableSectionCode as u8,
                            8,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            kExternRefCode,
                            kMemory64NoMaximum,
                            ((7usize & ((1 << 7) - 1)) | 0x80) as u8,
                            (((7usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((7usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((7usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((7usize >> 28) & ((1 << 7) - 1)) as u8,
                        ];
                        &raw const t_43
                    } as *const u8,
                    __size_: 10,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_42.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, basic_string<i8>);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = Message::op_shl_string(
                        t_44.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"7u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &7,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, basic_string<i8>);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        // 10 bytes LEB (32-bit range), with maximum.
        {
            let mut t_63 = rt::room!([u8; 25]);
            rt::temp!(t_62, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_62.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_63 = [
                            kTableSectionCode as u8,
                            23,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            kFuncRefCode,
                            kMemory64WithMaximum,
                            ((4usize & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((4usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((4usize >> 63) & ((1 << 7) - 1)) as u8,
                            ((1234usize & ((1 << 7) - 1)) | 0x80) as u8,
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
                        &raw const t_63
                    } as *const u8,
                    __size_: 25,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_62.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = Message::op_shl_string(
                        t_64.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &4,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_77, basic_string<i8>);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_77.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_77.live()
                        }),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1234u".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &1234,
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, basic_string<i8>);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        // 5 bytes LEB maximum, outside 32-bit range (2^32).
        {
            let mut t_86 = rt::room!([u8; 11]);
            rt::temp!(t_85, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_85.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_86 = [
                            kTableSectionCode as u8,
                            9,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            kFuncRefCode,
                            kMemory64WithMaximum,
                            (0u32 & ((1 << 7) - 1)) as u8,
                            (((1usize << 32) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((((1usize << 32) >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((((1usize << 32) >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((((1usize << 32) >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((1usize << 32) >> 28) & ((1 << 7) - 1)) as u8,
                        ];
                        &raw const t_86
                    } as *const u8,
                    __size_: 11,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_85.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_90, basic_string<i8>);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = Message::op_shl_string(
                        t_87.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_90.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_90.live()
                        }),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, basic_string<i8>);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"uint64_t{1} << 32".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &(1 << 32),
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_107, basic_string<i8>);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_107.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_107.live()
                        }),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        // 10 bytes LEB maximum, maximum 64-bit value.
        {
            let mut t_109 = rt::room!([u8; 16]);
            rt::temp!(t_108, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_108.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_109 = [
                            kTableSectionCode as u8,
                            14,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            kFuncRefCode,
                            kMemory64WithMaximum,
                            (0u32 & ((1 << 7) - 1)) as u8,
                            ((kMaxUInt64 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((kMaxUInt64 >> 63) & ((1 << 7) - 1)) as u8,
                        ];
                        &raw const t_109
                    } as *const u8,
                    __size_: 16,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_108.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_113, basic_string<i8>);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = Message::op_shl_string(
                        t_110.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_113.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_113.live()
                        }),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_114, Message);
                    rt::temp!(t_116, AssertHelper);
                    Message::ctor(t_114.p());
                    let a_115 = t_114.live() as *const Message;
                    AssertHelper::ctor(
                        t_116.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_116.live(), a_115);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_120, Message);
                    rt::temp!(t_123, basic_string<i8>);
                    rt::temp!(t_122, AssertHelper);
                    Message::ctor(t_120.p());
                    let a_121 = t_120.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_122.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_123.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_123.live()
                        }),
                    );
                    AssertHelper::op_assign(t_122.live(), a_121);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMaxUInt64".as_ptr(),
                c"table->maximum_size".as_ptr(),
                kMaxUInt64_.p(),
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_130, basic_string<i8>);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_130.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_130.live()
                        }),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
    }
}

pub static Table64DecodingTest_TableLimitLEB64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Table64DecodingTest_TableLimitLEB64_Test_test_info_() {
    *Table64DecodingTest_TableLimitLEB64_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5d75);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Table64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TableLimitLEB64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_Table64DecodingTest(),
                SuiteApiResolver::<Table64DecodingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                    49,
                ),
                SuiteApiResolver::<Table64DecodingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                    49,
                ),
                unique_ptr_5d75::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<Table64DecodingTest_TableLimitLEB64_Test>>(
                        TestFactoryImpl::<Table64DecodingTest_TableLimitLEB64_Test>::internal_new_32450(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl Table64DecodingTest_TableLimitLEB64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Table64DecodingTest::dtor(this as *mut Table64DecodingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_InvalidTableLimits_Test {
    pub base: Table64DecodingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_InvalidTableLimits_Test_vtable {
    pub destroy: unsafe fn(*mut Table64DecodingTest_InvalidTableLimits_Test),
    pub delete: unsafe fn(*mut Table64DecodingTest_InvalidTableLimits_Test),
    pub SetUp: unsafe fn(*mut Table64DecodingTest_InvalidTableLimits_Test),
    pub TearDown: unsafe fn(*mut Table64DecodingTest_InvalidTableLimits_Test),
    pub TestBody: unsafe fn(*mut Table64DecodingTest_InvalidTableLimits_Test),
    pub Setup: unsafe fn(*mut Table64DecodingTest_InvalidTableLimits_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Table64DecodingTest_InvalidTableLimits_Test_VTABLE: rt::Const<(
    rt::VTable<Table64DecodingTest_InvalidTableLimits_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Table64DecodingTest_InvalidTableLimits_Test_vtable {
        destroy: Table64DecodingTest_InvalidTableLimits_Test::dtor,
        delete: |p0| unsafe {
            Table64DecodingTest_InvalidTableLimits_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Table64DecodingTest_InvalidTableLimits_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Table64DecodingTest_InvalidTableLimits_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Table64DecodingTest::ctor(this as *mut Table64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const Table64DecodingTest_InvalidTableLimits_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kInvalidLimits: u8 = 0x15;
        let mut module = rt::room!(Result_<shared_ptr<WasmModule>>);
        Table64DecodingTest::DecodeModule(
            &raw mut module,
            this as *mut Table64DecodingTest,
            initializer_list::<u8> {
                __begin_: &[
                    kTableSectionCode as u8,
                    5,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    kFuncRefCode,
                    kInvalidLimits,
                    ((5i32 & ((1 << 7) - 1)) | 0x80) as u8,
                    ((5i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 7] as *const u8,
                __size_: 7,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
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
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
        if !Result_::<shared_ptr<WasmModule>>::ok(&raw const module) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher_string>);
                    rt::temp!(t_5, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                    MakePredicateFormatterFromMatcher_6e65(t_5.p(), {
                        HasSubstr::<27>(t_6.p(), c"invalid table limits flags".as_ptr() as *const [i8; 27]);
                        t_6.live()
                    });
                    PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_5.live(), c"module.error().message()".as_ptr(), WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)));
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            123,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }
}

pub static Table64DecodingTest_InvalidTableLimits_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Table64DecodingTest_InvalidTableLimits_Test_test_info_() {
    *Table64DecodingTest_InvalidTableLimits_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Table64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidTableLimits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_Table64DecodingTest(),
            SuiteApiResolver::<Table64DecodingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Table64DecodingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_64e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Table64DecodingTest_InvalidTableLimits_Test>>(
                    TestFactoryImpl::<Table64DecodingTest_InvalidTableLimits_Test>::internal_new_c1b46(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Table64DecodingTest_InvalidTableLimits_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Table64DecodingTest::dtor(this as *mut Table64DecodingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_ImportedTable64_Test {
    pub base: Table64DecodingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Table64DecodingTest_ImportedTable64_Test_vtable {
    pub destroy: unsafe fn(*mut Table64DecodingTest_ImportedTable64_Test),
    pub delete: unsafe fn(*mut Table64DecodingTest_ImportedTable64_Test),
    pub SetUp: unsafe fn(*mut Table64DecodingTest_ImportedTable64_Test),
    pub TearDown: unsafe fn(*mut Table64DecodingTest_ImportedTable64_Test),
    pub TestBody: unsafe fn(*mut Table64DecodingTest_ImportedTable64_Test),
    pub Setup: unsafe fn(*mut Table64DecodingTest_ImportedTable64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Table64DecodingTest_ImportedTable64_Test_VTABLE: rt::Const<(
    rt::VTable<Table64DecodingTest_ImportedTable64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Table64DecodingTest_ImportedTable64_Test_vtable {
        destroy: Table64DecodingTest_ImportedTable64_Test::dtor,
        delete: |p0| unsafe {
            Table64DecodingTest_ImportedTable64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Table64DecodingTest_ImportedTable64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Table64DecodingTest_ImportedTable64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Table64DecodingTest::ctor(this as *mut Table64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const Table64DecodingTest_ImportedTable64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 10 bytes LEB (32-bit range), no maximum.
        let mut module = rt::room!(Result_<shared_ptr<WasmModule>>);
        Table64DecodingTest::DecodeModule(
            &raw mut module,
            this as *mut Table64DecodingTest,
            initializer_list::<u8> {
                __begin_: &[
                    kImportSectionCode as u8,
                    18u8,
                    (1i32 & ((1 << 7) - 1)) as u8,
                    1u8,
                    b'm',
                    1u8,
                    b't',
                    kExternalTable,
                    kFuncRefCode,
                    kMemory64NoMaximum,
                    ((5usize & ((1 << 7) - 1)) | 0x80) as u8,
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
                __size_: 20,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_string(
                        t_1.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let mut table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        ) as *const WasmTable;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &5,
                &raw const (*table).initial_size,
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
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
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
        // 5 bytes LEB (32-bit range), with maximum.
        {
            let mut t_20 = rt::room!([u8; 20]);
            rt::temp!(t_19, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_19.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_20 = [
                            kImportSectionCode as u8,
                            18,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            1,
                            b'm',
                            1,
                            b't',
                            kExternalTable,
                            kFuncRefCode,
                            kMemory64WithMaximum,
                            ((123usize & ((1 << 7) - 1)) | 0x80) as u8,
                            (((123usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((123usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((123usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((123usize >> 28) & ((1 << 7) - 1)) as u8,
                            ((225usize & ((1 << 7) - 1)) | 0x80) as u8,
                            (((225usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((225usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((225usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((225usize >> 28) & ((1 << 7) - 1)) as u8,
                        ];
                        &raw const t_20
                    } as *const u8,
                    __size_: 20,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_19.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = Message::op_shl_string(
                        t_21.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"123u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &123,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"225u".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &225,
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        // 5 bytes LEB maximum, outside 32-bit range.
        {
            let mut t_43 = rt::room!([u8; 20]);
            rt::temp!(t_42, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_42.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_43 = [
                            kImportSectionCode as u8,
                            18,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            1,
                            b'm',
                            1,
                            b't',
                            kExternalTable,
                            kFuncRefCode,
                            kMemory64WithMaximum,
                            ((0usize & ((1 << 7) - 1)) | 0x80) as u8,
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
                        &raw const t_43
                    } as *const u8,
                    __size_: 20,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_42.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_47, basic_string<i8>);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = Message::op_shl_string(
                        t_44.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_47.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_47.live()
                        }),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, basic_string<i8>);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"uint64_t{1} << 32".as_ptr(),
                c"table->maximum_size".as_ptr(),
                &(1 << 32),
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        // 10 bytes LEB maximum, maximum u64.
        {
            let mut t_66 = rt::room!([u8; 25]);
            rt::temp!(t_65, Result_<shared_ptr<WasmModule>>);
            Table64DecodingTest::DecodeModule(
                t_65.p(),
                this as *mut Table64DecodingTest,
                initializer_list::<u8> {
                    __begin_: {
                        t_66 = [
                            kImportSectionCode as u8,
                            23,
                            (1i32 & ((1 << 7) - 1)) as u8,
                            1,
                            b'm',
                            1,
                            b't',
                            kExternalTable,
                            kFuncRefCode,
                            kMemory64WithMaximum,
                            ((0usize & ((1 << 7) - 1)) | 0x80) as u8,
                            (((0usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((0usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((0usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((0usize >> 28) & ((1 << 7) - 1)) as u8,
                            ((kMaxUInt64 & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((kMaxUInt64 >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((kMaxUInt64 >> 63) & ((1 << 7) - 1)) as u8,
                        ];
                        &raw const t_66
                    } as *const u8,
                    __size_: 25,
                },
            );
            Result_::<shared_ptr<WasmModule>>::op_assign(&raw mut module, t_65.live());
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(&raw const module)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_70, basic_string<i8>);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = Message::op_shl_string(
                        t_67.live(),
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(&raw const module)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_70.p(),
                                &raw const gtest_are_.assertion_result,
                                c"module.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_70.live()
                        }),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module.value()->tables.size()".as_ptr(),
                &1,
                &vector_WasmTable::size(
                    &raw const (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow())
                        .tables,
                ),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
                return;
            }
        }
        table = vector_WasmTable::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(&raw const module)).op_arrow()).tables,
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table->initial_size".as_ptr(),
                &0,
                &raw const (*table).initial_size,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*table).has_maximum_size),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, basic_string<i8>);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->has_maximum_size".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmTable::is_table64(table)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, basic_string<i8>);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->is_table64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMaxUInt64".as_ptr(),
                c"table->maximum_size".as_ptr(),
                kMaxUInt64_.p(),
                &raw const (*table).maximum_size,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
    }
}

pub static Table64DecodingTest_ImportedTable64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Table64DecodingTest_ImportedTable64_Test_test_info_() {
    *Table64DecodingTest_ImportedTable64_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fd73);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Table64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ImportedTable64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_Table64DecodingTest(),
                SuiteApiResolver::<Table64DecodingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                    126,
                ),
                SuiteApiResolver::<Table64DecodingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/module-decoder-table64-unittest.cc".as_ptr(),
                    126,
                ),
                unique_ptr_fd73::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<Table64DecodingTest_ImportedTable64_Test>>(
                        TestFactoryImpl::<Table64DecodingTest_ImportedTable64_Test>::internal_new_2d318(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl Table64DecodingTest_ImportedTable64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Table64DecodingTest::dtor(this as *mut Table64DecodingTest); }
}
