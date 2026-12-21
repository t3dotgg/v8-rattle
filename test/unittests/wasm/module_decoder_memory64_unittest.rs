// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/module-decoder-memory64-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrMemory64DecodingTestMemoryLimitLEB64Test, allocator, make_unique, shared_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::v8_fatal;
use crate::src::base::vector::vector_of;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::wasm_constants::{LimitsFlags, MEMORY_SECTION_CODE, WASM_MAGIC, WASM_VERSION};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_result::Result;
use crate::test_::common::wasm::wasm_macro_gen::entry_count;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_wasm_detected_features;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_memory64_decoding_test;
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_ne_4, expect_eq, expect_eq_3,
    expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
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
pub struct Memory64DecodingTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(Memory64DecodingTest, base: TestWithIsolateAndZone);

impl Memory64DecodingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMORY64_DECODING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn decode_module(&self, module_body_bytes: initializer_list<u8>) -> shared_ptr<WasmModule> {
        // Add the wasm magic and version number automatically.
        rt::scoped!(vector<u8, allocator<u8>>, module_bytes = vector::from_initializer_list(initializer_list::of(&[WASM_MAGIC as u8, (WASM_MAGIC >> 8) as u8, (WASM_MAGIC >> 16) as u8, (WASM_MAGIC >> 24) as u8, WASM_VERSION as u8, (WASM_VERSION >> 8) as u8, (WASM_VERSION >> 16) as u8, (WASM_VERSION >> 24) as u8])));
        module_bytes.insert_str(__wrap_iter::from_ptr(module_bytes.end_mut()), module_body_bytes);
        let validate_functions = true;
        let mut detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::new(),
                vector_of(module_bytes.p()).to_vector(),
                validate_functions,
                detected_features.p()
            )
        );
        let _cmp = cmp_eq_impl_wasm_detected_features(
            WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::<WasmDetectedFeature, usize> {
                bits: 67108864,
                _of: PhantomData,
            }),
            detected_features,
        );
        rt::check!(_cmp, v8_fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::memory64}} == detected_features");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.ok()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = t.shl_string(result.error().message());
                let a_2 = string_view::of(c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"result.ok()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a_2,
                        29,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(a);
            }
        }
        shared_ptr::from_shared_ptr_2(Ptr::to(
            &mut rt::scoped(if result.ok() {
                shared_ptr::new_move(result.value_move())
            } else {
                <shared_ptr<WasmModule>>::from_ptrrtcvoid(Ptr::null())
            })
            .0,
        ))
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
        type_info: ptr::null(),
        slots: Memory64DecodingTestVtable {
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
pub struct Memory64DecodingTestMemoryLimitLEB64Test {
    pub base: Memory64DecodingTest,
}

rt::derives!(Memory64DecodingTestMemoryLimitLEB64Test, base: Memory64DecodingTest);

impl Memory64DecodingTestMemoryLimitLEB64Test {
    pub unsafe fn test_body(&self) {
        // 2 bytes LEB (32-bit range), no maximum.
        rt::scoped!(
            shared_ptr<WasmModule>,
            module = self.decode_module(initializer_list::of(&[
                MEMORY_SECTION_CODE as u8,
                4,
                entry_count!(),
                LimitsFlags::Memory64NoMaximum as u8,
                (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((5i32 >> 7) & ((1 << 7) - 1)) as u8
            ]))
        );
        assert_ne_4!(Ptr::to(&mut Ptr::null()), module.p(), 38);
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.memories.size()),
            u32,
            usize,
            c"1u",
            c"module->memories.size()",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            39
        );
        let mut memory = module.memories.index(0);
        expect_eq_3!(
            Ptr::to(&mut 5),
            memory.initial_pages.p(),
            c"5u",
            c"memory->initial_pages",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            41
        );
        expect_false!(
            memory.has_maximum_pages,
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->has_maximum_pages",
            42
        );
        expect_true!(
            memory.is_memory64(),
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->is_memory64()",
            43
        );
        // 2 bytes LEB (32-bit range), with maximum.
        module.assign_move(Ptr::to(
            &mut rt::scoped(self.decode_module(initializer_list::of(&[
                MEMORY_SECTION_CODE as u8,
                6,
                entry_count!(),
                LimitsFlags::Memory64WithMaximum as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((7i32 >> 7) & ((1 << 7) - 1)) as u8,
                (47 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((47i32 >> 7) & ((1 << 7) - 1)) as u8,
            ])))
            .0,
        ));
        assert_ne_4!(Ptr::to(&mut Ptr::null()), module.p(), 48);
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.memories.size()),
            u32,
            usize,
            c"1u",
            c"module->memories.size()",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            49
        );
        memory = module.memories.index(0);
        expect_eq_3!(
            Ptr::to(&mut 7),
            memory.initial_pages.p(),
            c"7u",
            c"memory->initial_pages",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            51
        );
        expect_true!(
            memory.has_maximum_pages,
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->has_maximum_pages",
            52
        );
        expect_eq!(
            Ptr::to(&mut 47),
            memory.maximum_pages.p(),
            u32,
            usize,
            c"47u",
            c"memory->maximum_pages",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            53
        );
        expect_true!(
            memory.is_memory64(),
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->is_memory64()",
            54
        );
        // 10 bytes LEB, 32-bit range, no maximum.
        module.assign_move(Ptr::to(
            &mut rt::scoped(self.decode_module(initializer_list::of(&[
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
            ])))
            .0,
        ));
        assert_ne_4!(Ptr::to(&mut Ptr::null()), module.p(), 59);
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.memories.size()),
            u32,
            usize,
            c"1u",
            c"module->memories.size()",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            60
        );
        memory = module.memories.index(0);
        expect_eq_3!(
            Ptr::to(&mut 2),
            memory.initial_pages.p(),
            c"2u",
            c"memory->initial_pages",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            62
        );
        expect_false!(
            memory.has_maximum_pages,
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->has_maximum_pages",
            63
        );
        expect_true!(
            memory.is_memory64(),
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->is_memory64()",
            64
        );
        // 10 bytes LEB, 32-bit range, with maximum.
        module.assign_move(Ptr::to(
            &mut rt::scoped(self.decode_module(initializer_list::of(&[
                MEMORY_SECTION_CODE as u8,
                22,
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
            ])))
            .0,
        ));
        assert_ne_4!(Ptr::to(&mut Ptr::null()), module.p(), 69);
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut module.memories.size()),
            u32,
            usize,
            c"1u",
            c"module->memories.size()",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            70
        );
        memory = module.memories.index(0);
        expect_eq_3!(
            Ptr::to(&mut 2),
            memory.initial_pages.p(),
            c"2u",
            c"memory->initial_pages",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            72
        );
        expect_true!(
            memory.has_maximum_pages,
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->has_maximum_pages",
            73
        );
        expect_eq!(
            Ptr::to(&mut 6),
            memory.maximum_pages.p(),
            u32,
            usize,
            c"6u",
            c"memory->maximum_pages",
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            74
        );
        expect_true!(
            memory.is_memory64(),
            c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc",
            c"memory->is_memory64()",
            75
        );
        // TODO(clemensb): Test numbers outside the 32-bit range once that's
        // supported.
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"Memory64DecodingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemoryLimitLEB64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 34)).0), get_type_id_memory64_decoding_test(), SuiteApiResolver::<Memory64DecodingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".p(), 34), SuiteApiResolver::<Memory64DecodingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/module-decoder-memory64-unittest.cc".p(), 34), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemory64DecodingTestMemoryLimitLEB64Test>(TestFactoryImpl::<Memory64DecodingTestMemoryLimitLEB64Test>::new_memory64_decoding_test_memory_limit_leb64_test())).0).release().cast())
    };
}

impl Memory64DecodingTestMemoryLimitLEB64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Memory64DecodingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY64_DECODING_TEST_MEMORY_LIMIT_LEB64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Memory64DecodingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: Memory64DecodingTestMemoryLimitLEB64TestVtable {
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
