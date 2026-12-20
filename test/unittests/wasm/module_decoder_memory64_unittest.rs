// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-decoder-memory64-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrMemory64DecodingTestMemoryLimitLEB64Test, allocator, make_unique, shared_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorWasmMemory, VectorWasmType};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::v8_fatal;
use crate::src::base::vector::vector_of;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::wasm_constants::{LimitsFlags, MEMORY_SECTION_CODE, WASM_MAGIC, WASM_VERSION};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmMemory, WasmModule};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::test_::common::wasm::wasm_macro_gen::entry_count;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_wasm_detected_features;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_wasm_module;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_memory64_decoding_test;
use crate::test_::unittests::test_utils::WithZoneMixinTestWithIsolate;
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
pub struct Memory64DecodingTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl Memory64DecodingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const MEMORY64_DECODING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn decode_module(
        this: *mut Self,
        module_body_bytes: initializer_list<u8>,
    ) -> shared_ptr<WasmModule, *const WasmModule> {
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
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::new(),
                vector_of::<VectorWasmType, u8>(module_bytes).to_u8_vector(),
                validate_functions,
                &raw mut detected_features
            )
        );
        let _cmp = cmp_eq_impl_wasm_detected_features(
            WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                bits: 67108864,
                _of: std::marker::PhantomData,
            }),
            detected_features,
        );
        rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::memory64}} == detected_features");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(result)),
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
                        WasmError::message(Result::<shared_ptr<WasmModule>>::error(result)),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.ok()".as_ptr(),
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
        shared_ptr::from_shared_ptr_move(
            &mut rt::scoped(if Result::<shared_ptr<WasmModule>>::ok(result) {
                <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_mut(result))
            } else {
                <shared_ptr<WasmModule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            })
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64DecodingTestVtable {
    pub destroy: unsafe fn(*mut Memory64DecodingTest),
    pub delete: unsafe fn(*mut Memory64DecodingTest),
    pub set_up: unsafe fn(*mut Memory64DecodingTest),
    pub tear_down: unsafe fn(*mut Memory64DecodingTest),
    pub test_body: unsafe fn(*mut Memory64DecodingTest),
    pub setup: unsafe fn(*mut Memory64DecodingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY64_DECODING_TEST_VTABLE: rt::Const<(rt::VTable<Memory64DecodingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Memory64DecodingTestVtable {
            destroy: Memory64DecodingTest::destroy,
            delete: |p0| unsafe {
                Memory64DecodingTest::destroy(p0);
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
pub struct Memory64DecodingTestMemoryLimitLEB64Test {
    pub base: Memory64DecodingTest,
}

impl Memory64DecodingTestMemoryLimitLEB64Test {
    pub unsafe fn test_body(this: *mut Self) {
        // 2 bytes LEB (32-bit range), no maximum.
        rt::scoped!(shared_ptr<WasmModule, *const WasmModule>, module = Memory64DecodingTest::decode_module(this as *mut Memory64DecodingTest, initializer_list::<u8> { __begin: &[MEMORY_SECTION_CODE as u8, 4, entry_count!(), LimitsFlags::Memory64NoMaximum as u8, (5 & (1u8 << 7).wrapping_sub(1)) | 0x80, ((5i32 >> 7) & ((1 << 7) - 1)) as u8] as *const [u8; 6] as *const u8, __size: 6 }));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_module(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &VectorWasmMemory::size(&raw const (*module.arrow()).memories),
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut memory = VectorWasmMemory::index_const(&raw const (*module.arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &5,
                &raw const (*memory).initial_pages,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        41,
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
                    assertion_result: AssertionResult::from_bool((*memory).has_maximum_pages),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(WasmMemory::is_memory64(memory)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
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
        // 2 bytes LEB (32-bit range), with maximum.
        shared_ptr::<WasmModule, *const WasmModule>::assign_move(
            &raw mut module,
            &mut rt::scoped(Memory64DecodingTest::decode_module(
                this as *mut Memory64DecodingTest,
                initializer_list::<u8> {
                    __begin: &[
                        MEMORY_SECTION_CODE as u8,
                        6,
                        entry_count!(),
                        LimitsFlags::Memory64WithMaximum as u8,
                        (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((7i32 >> 7) & ((1 << 7) - 1)) as u8,
                        (47 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((47i32 >> 7) & ((1 << 7) - 1)) as u8,
                    ] as *const [u8; 8] as *const u8,
                    __size: 8,
                },
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_module(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &VectorWasmMemory::size(&raw const (*module.arrow()).memories),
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        memory = VectorWasmMemory::index_const(&raw const (*module.arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"7u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &7,
                &raw const (*memory).initial_pages,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        51,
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
                    assertion_result: AssertionResult::from_bool((*memory).has_maximum_pages),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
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
                c"47u".as_ptr(),
                c"memory->maximum_pages".as_ptr(),
                &47,
                &raw const (*memory).maximum_pages,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        53,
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
                    assertion_result: AssertionResult::from_bool(WasmMemory::is_memory64(memory)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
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
        // 10 bytes LEB, 32-bit range, no maximum.
        shared_ptr::<WasmModule, *const WasmModule>::assign_move(
            &raw mut module,
            &mut rt::scoped(Memory64DecodingTest::decode_module(
                this as *mut Memory64DecodingTest,
                initializer_list::<u8> {
                    __begin: &[
                        MEMORY_SECTION_CODE as u8,
                        12,
                        entry_count!(),
                        LimitsFlags::Memory64NoMaximum as u8,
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
                    __size: 14,
                },
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_module(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &VectorWasmMemory::size(&raw const (*module.arrow()).memories),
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        memory = VectorWasmMemory::index_const(&raw const (*module.arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &2,
                &raw const (*memory).initial_pages,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        62,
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
                    assertion_result: AssertionResult::from_bool((*memory).has_maximum_pages),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        63,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(WasmMemory::is_memory64(memory)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        64,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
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
        // 10 bytes LEB, 32-bit range, with maximum.
        shared_ptr::<WasmModule, *const WasmModule>::assign_move(
            &raw mut module,
            &mut rt::scoped(Memory64DecodingTest::decode_module(
                this as *mut Memory64DecodingTest,
                initializer_list::<u8> {
                    __begin: &[
                        MEMORY_SECTION_CODE as u8,
                        22u8,
                        entry_count!(),
                        LimitsFlags::Memory64WithMaximum as u8,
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
                    __size: 24,
                },
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wasm_module(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"module".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const module,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"module->memories.size()".as_ptr(),
                &1,
                &VectorWasmMemory::size(&raw const (*module.arrow()).memories),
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        memory = VectorWasmMemory::index_const(&raw const (*module.arrow()).memories, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"memory->initial_pages".as_ptr(),
                &2,
                &raw const (*memory).initial_pages,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        72,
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
                    assertion_result: AssertionResult::from_bool((*memory).has_maximum_pages),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->has_maximum_pages".as_ptr(),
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
                c"6u".as_ptr(),
                c"memory->maximum_pages".as_ptr(),
                &6,
                &raw const (*memory).maximum_pages,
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
                        c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                        74,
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
                    assertion_result: AssertionResult::from_bool(WasmMemory::is_memory64(memory)),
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
                            __data: c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->is_memory64()".as_ptr(),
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
        // TODO(clemensb): Test numbers outside the 32-bit range once that's
        // supported.
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemory64DecodingTestMemoryLimitLEB64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Memory64DecodingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemoryLimitLEB64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_memory64_decoding_test(),
            SuiteApiResolver::<Memory64DecodingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Memory64DecodingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrMemory64DecodingTestMemoryLimitLEB64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Memory64DecodingTestMemoryLimitLEB64Test>>(TestFactoryImplVtable::<Memory64DecodingTestMemoryLimitLEB64Test>::new_memory64_decoding_test_memory_limit_leb64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Memory64DecodingTestMemoryLimitLEB64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Memory64DecodingTest::construct(this as *mut Memory64DecodingTest);
        *(this as *mut *const rt::Table) =
            &raw const MEMORY64_DECODING_TEST_MEMORY_LIMIT_LEB64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Memory64DecodingTest::destroy(this as *mut Memory64DecodingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64DecodingTestMemoryLimitLEB64TestVtable {
    pub destroy: unsafe fn(*mut Memory64DecodingTestMemoryLimitLEB64Test),
    pub delete: unsafe fn(*mut Memory64DecodingTestMemoryLimitLEB64Test),
    pub set_up: unsafe fn(*mut Memory64DecodingTestMemoryLimitLEB64Test),
    pub tear_down: unsafe fn(*mut Memory64DecodingTestMemoryLimitLEB64Test),
    pub test_body: unsafe fn(*mut Memory64DecodingTestMemoryLimitLEB64Test),
    pub setup: unsafe fn(*mut Memory64DecodingTestMemoryLimitLEB64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY64_DECODING_TEST_MEMORY_LIMIT_LEB64_TEST_VTABLE: rt::Const<(
    rt::VTable<Memory64DecodingTestMemoryLimitLEB64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Memory64DecodingTestMemoryLimitLEB64TestVtable {
        destroy: Memory64DecodingTestMemoryLimitLEB64Test::destroy,
        delete: |p0| unsafe {
            Memory64DecodingTestMemoryLimitLEB64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Memory64DecodingTestMemoryLimitLEB64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
