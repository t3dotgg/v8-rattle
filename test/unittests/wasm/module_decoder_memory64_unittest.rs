// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-decoder-memory64-unittest.cc

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_f4b5};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_WasmMemory};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_VectorOf_T_256_c0fd9;
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::wasm_constants::{
    kMemory64NoMaximum, kMemory64WithMaximum, kMemorySectionCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmMemory, WasmModule};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_9569;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_mutrtcvoid_9b64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Memory64DecodingTest;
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
pub struct Memory64DecodingTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64DecodingTest_vtable {
    pub destroy: unsafe fn(*mut Memory64DecodingTest),
    pub delete: unsafe fn(*mut Memory64DecodingTest),
    pub SetUp: unsafe fn(*mut Memory64DecodingTest),
    pub TearDown: unsafe fn(*mut Memory64DecodingTest),
    pub TestBody: unsafe fn(*mut Memory64DecodingTest),
    pub Setup: unsafe fn(*mut Memory64DecodingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Memory64DecodingTest_VTABLE: rt::Const<(rt::VTable<Memory64DecodingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Memory64DecodingTest_vtable {
            destroy: Memory64DecodingTest::dtor,
            delete: |p0| unsafe {
                Memory64DecodingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Memory64DecodingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const Memory64DecodingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn DecodeModule(
        this: *mut Self,
        module_body_bytes: initializer_list<u8>,
    ) -> shared_ptr<WasmModule, *const WasmModule> {
        // Add the wasm magic and version number automatically.
        rt::local!(module_bytes, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(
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
        rt::local!(result, Result_<shared_ptr<WasmModule>>);
        DecodeWasmModule(
            result,
            WasmEnabledFeatures::new(),
            base_VectorOf_T_256_c0fd9::<u8>(module_bytes).to_Vector_const_u8_u8(),
            kValidateFunctions,
            &raw mut detected_features,
        );
        let _result = rt::guard(result);
        let _cmp = CmpEQImpl_9569(
            WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(EnumSet::<WasmDetectedFeature, usize> {
                bits_: 67108864,
                _of: std::marker::PhantomData,
            }),
            detected_features,
        );
        rt::check!(_cmp, V8_Fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::memory64}} == detected_features");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(result)),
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
                        WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(result)),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.ok()".as_ptr(),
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
        shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(
            &mut rt::scoped(if Result_::<shared_ptr<WasmModule>>::ok(result) {
                <shared_ptr<WasmModule>>::__Cr_new_T_8c1f9(Result_::<shared_ptr<WasmModule>>::value(result))
            } else {
                <shared_ptr<WasmModule>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>())
            })
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64DecodingTest_MemoryLimitLEB64_Test {
    pub base: Memory64DecodingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64DecodingTest_MemoryLimitLEB64_Test_vtable {
    pub destroy: unsafe fn(*mut Memory64DecodingTest_MemoryLimitLEB64_Test),
    pub delete: unsafe fn(*mut Memory64DecodingTest_MemoryLimitLEB64_Test),
    pub SetUp: unsafe fn(*mut Memory64DecodingTest_MemoryLimitLEB64_Test),
    pub TearDown: unsafe fn(*mut Memory64DecodingTest_MemoryLimitLEB64_Test),
    pub TestBody: unsafe fn(*mut Memory64DecodingTest_MemoryLimitLEB64_Test),
    pub Setup: unsafe fn(*mut Memory64DecodingTest_MemoryLimitLEB64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Memory64DecodingTest_MemoryLimitLEB64_Test_VTABLE: rt::Const<(
    rt::VTable<Memory64DecodingTest_MemoryLimitLEB64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Memory64DecodingTest_MemoryLimitLEB64_Test_vtable {
        destroy: Memory64DecodingTest_MemoryLimitLEB64_Test::dtor,
        delete: |p0| unsafe {
            Memory64DecodingTest_MemoryLimitLEB64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Memory64DecodingTest_MemoryLimitLEB64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Memory64DecodingTest_MemoryLimitLEB64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Memory64DecodingTest::ctor(this as *mut Memory64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const Memory64DecodingTest_MemoryLimitLEB64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 2 bytes LEB (32-bit range), no maximum.
        let mut module = Memory64DecodingTest::DecodeModule(
            this as *mut Memory64DecodingTest,
            initializer_list::<u8> {
                __begin_: &[
                    kMemorySectionCode as u8,
                    4,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kMemory64NoMaximum,
                    (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((5i32 >> 7) & ((1 << 7) - 1)) as u8,
                ] as *const [u8; 6] as *const u8,
                __size_: 6,
            },
        );
        let _module = rt::guard(&raw mut module);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_9b64(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &vector_WasmMemory::size(&raw const (*module.op_arrow()).memories),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let mut memory = vector_WasmMemory::op_index_const(&raw const (*module.op_arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &5,
                &raw const (*memory).initial_pages,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*memory).has_maximum_pages),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmMemory::is_memory64(memory)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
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
        // 2 bytes LEB (32-bit range), with maximum.
        shared_ptr::<WasmModule, *const WasmModule>::__Cr_op_assign_T_31d8b(
            &raw mut module,
            &mut rt::scoped(Memory64DecodingTest::DecodeModule(
                this as *mut Memory64DecodingTest,
                initializer_list::<u8> {
                    __begin_: &[
                        kMemorySectionCode as u8,
                        6,
                        1 & (1u8 << 7).wrapping_sub(1),
                        kMemory64WithMaximum,
                        (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((7i32 >> 7) & ((1 << 7) - 1)) as u8,
                        (47 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((47i32 >> 7) & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_9b64(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &vector_WasmMemory::size(&raw const (*module.op_arrow()).memories),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        memory = vector_WasmMemory::op_index_const(&raw const (*module.op_arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"7u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &7,
                &raw const (*memory).initial_pages,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*memory).has_maximum_pages),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"47u".as_ptr(),
                c"memory->maximum_pages".as_ptr(),
                &47,
                &raw const (*memory).maximum_pages,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmMemory::is_memory64(memory)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        // 10 bytes LEB, 32-bit range, no maximum.
        shared_ptr::<WasmModule, *const WasmModule>::__Cr_op_assign_T_31d8b(
            &raw mut module,
            &mut rt::scoped(Memory64DecodingTest::DecodeModule(
                this as *mut Memory64DecodingTest,
                initializer_list::<u8> {
                    __begin_: &[
                        kMemorySectionCode as u8,
                        12,
                        1 & (1u8 << 7).wrapping_sub(1),
                        kMemory64NoMaximum,
                        (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((2usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((2usize >> 63) & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 14] as *const u8,
                    __size_: 14,
                },
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_9b64(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &vector_WasmMemory::size(&raw const (*module.op_arrow()).memories),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
                return;
            }
        }
        memory = vector_WasmMemory::op_index_const(&raw const (*module.op_arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &2,
                &raw const (*memory).initial_pages,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*memory).has_maximum_pages),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, basic_string<i8>);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        63,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmMemory::is_memory64(memory)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_54, basic_string<i8>);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        64,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_54.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_54.live()
                        }),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        // 10 bytes LEB, 32-bit range, with maximum.
        shared_ptr::<WasmModule, *const WasmModule>::__Cr_op_assign_T_31d8b(
            &raw mut module,
            &mut rt::scoped(Memory64DecodingTest::DecodeModule(
                this as *mut Memory64DecodingTest,
                initializer_list::<u8> {
                    __begin_: &[
                        kMemorySectionCode as u8,
                        22u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                        kMemory64WithMaximum,
                        (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((2usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((2usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((2usize >> 63) & ((1 << 7) - 1)) as u8,
                        (6 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((6usize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((6usize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((6usize >> 63) & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 24] as *const u8,
                    __size_: 24,
                },
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_9b64(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &vector_WasmMemory::size(&raw const (*module.op_arrow()).memories),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
                return;
            }
        }
        memory = vector_WasmMemory::op_index_const(&raw const (*module.op_arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &2,
                &raw const (*memory).initial_pages,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*memory).has_maximum_pages),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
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
                c"6u".as_ptr(),
                c"memory->maximum_pages".as_ptr(),
                &6,
                &raw const (*memory).maximum_pages,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmMemory::is_memory64(memory)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        // TODO(clemensb): Test numbers outside the 32-bit range once that's
        // supported.
    }
}

pub static Memory64DecodingTest_MemoryLimitLEB64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Memory64DecodingTest_MemoryLimitLEB64_Test_test_info_() {
    *Memory64DecodingTest_MemoryLimitLEB64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f4b5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Memory64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemoryLimitLEB64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_Memory64DecodingTest(),
            SuiteApiResolver::<Memory64DecodingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Memory64DecodingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_f4b5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Memory64DecodingTest_MemoryLimitLEB64_Test>>(
                    TestFactoryImpl::<Memory64DecodingTest_MemoryLimitLEB64_Test>::internal_new_7a1ed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Memory64DecodingTest_MemoryLimitLEB64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Memory64DecodingTest::dtor(this as *mut Memory64DecodingTest); }
}
