// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/memory.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmCapiTestMemoryTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_I32};
use crate::src::wasm::wasm_constants::EXTERNAL_MEMORY;
use crate::src::wasm::wasm_opcodes::{EXPR_LOCAL_GET, EXPR_MEMORY_SIZE};
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_eq_3, expect_eq_6, expect_ne,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{Extern, Limits, Memory, MemoryType, Trap, Val, destroyer, vec};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMemoryTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestMemoryTest, base: WasmCapiTest);

impl WasmCapiTestMemoryTest {
    pub unsafe fn test_body(&self) {
        self.builder().add_memory_with_max_pages(2, 3);
        self.builder().add_export_import_export_kind_code(string_view::of(c"memory"), EXTERNAL_MEMORY, 0);
        let mut i32_type: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
        let mut return_i32 = FunctionSig::new(1, 0, i32_type.p().cast());
        let mut param_i32_return_i32 = FunctionSig::new(1, 1, i32_type.p().cast());
        let mut param_i32_i32 = FunctionSig::new(0, 2, i32_type.p().cast());
        let mut size_code: [u8; 2] = [EXPR_MEMORY_SIZE as u8, 0];
        self.add_exported_function(
            string_view::of(c"size"),
            size_code.p().cast(),
            rt::len(size_code.p()),
            return_i32.p(),
        );
        let mut load_code: [u8; 5] =
            [EXPR_LOCAL_GET as u8, 0, load_store_opcode_of(MachineType::Int8(), false) as u8, 0, 0];
        self.add_exported_function(
            string_view::of(c"load"),
            load_code.p().cast(),
            rt::len(load_code.p()),
            param_i32_return_i32.p(),
        );
        let mut store_code: [u8; 7] = [
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            load_store_opcode_of(MachineType::Int8(), true) as u8,
            0,
            0,
        ];
        self.add_exported_function(
            string_view::of(c"store"),
            store_code.p().cast(),
            rt::len(store_code.p()),
            param_i32_i32.p(),
        );
        let mut data: [u8; 4] = [1, 2, 3, 4];
        self.builder().add_data_segment(data.p().cast(), rt::len(data.p()) as u32, 0x1000);
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_uninitialized(0));
        self.instantiate(imports.p());
        let memory = self.get_exported_memory(0);
        let size_func = self.get_exported_function(1);
        let load_func = self.get_exported_function(2);
        let store_func = self.get_exported_function(3);
        // Try cloning.
        expect_true!(
            rt::scoped(memory.copy()).0.same(memory.cast()),
            c"../../test/wasm-api-tests/memory.cc",
            c"memory->copy()->same(memory)",
            43
        );
        // Check initial state.
        expect_eq_3!(
            Ptr::to(&mut 2),
            Ptr::to(&mut memory.size()),
            c"2u",
            c"memory->size()",
            c"../../test/wasm-api-tests/memory.cc",
            46
        );
        expect_eq!(
            Ptr::to(&mut 0x20000),
            Ptr::to(&mut memory.data_size()),
            u32,
            usize,
            c"0x20000u",
            c"memory->data_size()",
            c"../../test/wasm-api-tests/memory.cc",
            47
        );
        expect_eq!(
            Ptr::to(&mut 0),
            memory.data().add(0),
            i32,
            i8,
            c"0",
            c"memory->data()[0]",
            c"../../test/wasm-api-tests/memory.cc",
            48
        );
        expect_eq!(
            Ptr::to(&mut 1),
            memory.data().add(0x1000),
            i32,
            i8,
            c"1",
            c"memory->data()[0x1000]",
            c"../../test/wasm-api-tests/memory.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut 4),
            memory.data().add(0x1003),
            i32,
            i8,
            c"4",
            c"memory->data()[0x1003]",
            c"../../test/wasm-api-tests/memory.cc",
            50
        );
        rt::object!(mut args = vec::<Val>::make_uninitialized(2));
        rt::object!(mut result = vec::<Val>::make_uninitialized(1));
        // size == 2
        rt::object!(mut empty_args = vec::<Val>::make_uninitialized(0));
        rt::object!(mut empty_rets = vec::<Val>::make_uninitialized(0));
        Ptr::to(&mut rt::scoped(size_func.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"2",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            58
        );
        // load(0) == 0
        {
            rt::object!(t = Val::i32_with_i32(0));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"0",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            62
        );
        // load(0x1000) == 1
        {
            rt::object!(t = Val::i32_with_i32(0x1000));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"1",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            66
        );
        // load(0x1003) == 4
        {
            rt::object!(t = Val::i32_with_i32(0x1003));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"4",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            70
        );
        // load(0x1FFFF) == 0
        {
            rt::object!(t = Val::i32_with_i32(0x1FFFF));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"0",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            74
        );
        // load(0x20000) -> trap
        {
            rt::object!(t = Val::i32_with_i32(0x20000));
            args.index_mut(0).assign_move(t);
        }
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = load_func.call(args.p(), result.p()));
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut trap.get()),
            Trap,
            c"trap.get()",
            c"../../test/wasm-api-tests/memory.cc",
            78
        );
        // Mutate memory.
        *memory.data().add(0x1003).m() = 5;
        {
            rt::object!(t = Val::i32_with_i32(0x1002));
            args.index_mut(0).assign_move(t);
        }
        {
            rt::object!(t = Val::i32_with_i32(6));
            args.index_mut(1).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(store_func.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::null(), trap.get(), Trap, c"trap.get()", c"../../test/wasm-api-tests/memory.cc", 85);
        {
            rt::object!(t = Val::i32_with_i32(0x20000));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(store_func.call(args.p(), empty_rets.p())).0));
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut trap.get()),
            Trap,
            c"trap.get()",
            c"../../test/wasm-api-tests/memory.cc",
            88
        );
        expect_eq!(
            Ptr::to(&mut 6),
            memory.data().add(0x1002),
            i32,
            i8,
            c"6",
            c"memory->data()[0x1002]",
            c"../../test/wasm-api-tests/memory.cc",
            89
        );
        expect_eq!(
            Ptr::to(&mut 5),
            memory.data().add(0x1003),
            i32,
            i8,
            c"5",
            c"memory->data()[0x1003]",
            c"../../test/wasm-api-tests/memory.cc",
            90
        );
        {
            rt::object!(t = Val::i32_with_i32(0x1002));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"6",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            93
        );
        {
            rt::object!(t = Val::i32_with_i32(0x1003));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"5",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            96
        );
        // Grow memory.
        expect_eq!(
            Ptr::to(&mut true),
            Ptr::to(&mut memory.grow(1)),
            bool,
            bool,
            c"true",
            c"memory->grow(1)",
            c"../../test/wasm-api-tests/memory.cc",
            99
        );
        expect_eq_3!(
            Ptr::to(&mut 3),
            Ptr::to(&mut memory.size()),
            c"3u",
            c"memory->size()",
            c"../../test/wasm-api-tests/memory.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut 0x30000),
            Ptr::to(&mut memory.data_size()),
            u32,
            usize,
            c"0x30000u",
            c"memory->data_size()",
            c"../../test/wasm-api-tests/memory.cc",
            101
        );
        {
            rt::object!(t = Val::i32_with_i32(0x20000));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0));
        expect_eq_6!(Ptr::null(), trap.get(), Trap, c"trap.get()", c"../../test/wasm-api-tests/memory.cc", 104);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut result.index_mut(0).i32()),
            i32,
            i32,
            c"0",
            c"result[0].i32()",
            c"../../test/wasm-api-tests/memory.cc",
            105
        );
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(store_func.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::null(), trap.get(), Trap, c"trap.get()", c"../../test/wasm-api-tests/memory.cc", 107);
        {
            rt::object!(t = Val::i32_with_i32(0x30000));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(load_func.call(args.p(), result.p())).0));
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut trap.get()),
            Trap,
            c"trap.get()",
            c"../../test/wasm-api-tests/memory.cc",
            110
        );
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(store_func.call(args.p(), empty_rets.p())).0));
        expect_ne!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut trap.get()),
            Trap,
            c"trap.get()",
            c"../../test/wasm-api-tests/memory.cc",
            112
        );
        expect_eq!(
            Ptr::to(&mut false),
            Ptr::to(&mut memory.grow(1)),
            bool,
            bool,
            c"false",
            c"memory->grow(1)",
            c"../../test/wasm-api-tests/memory.cc",
            113
        );
        expect_eq!(
            Ptr::to(&mut true),
            Ptr::to(&mut memory.grow(0)),
            bool,
            bool,
            c"true",
            c"memory->grow(0)",
            c"../../test/wasm-api-tests/memory.cc",
            114
        );
        // Create standalone memory.
        // TODO(wasm): Once Wasm allows multiple memories, turn this into an import.
        rt::scoped!(unique_ptr<MemoryType, destroyer>, mem_type = MemoryType::make(Limits::new(5, 5)));
        rt::scoped!(unique_ptr<Memory, destroyer>, memory2 = Memory::make(self.store(), mem_type.get()));
        expect_eq_3!(
            Ptr::to(&mut 5),
            Ptr::to(&mut memory2.size()),
            c"5u",
            c"memory2->size()",
            c"../../test/wasm-api-tests/memory.cc",
            120
        );
        expect_eq!(
            Ptr::to(&mut false),
            Ptr::to(&mut memory2.grow(1)),
            bool,
            bool,
            c"false",
            c"memory2->grow(1)",
            c"../../test/wasm-api-tests/memory.cc",
            121
        );
        expect_eq_2!(
            Ptr::to(&mut true),
            Ptr::to(&mut memory2.grow(0)),
            bool,
            bool,
            c"true",
            c"memory2->grow(0)",
            c"../../test/wasm-api-tests/memory.cc",
            122
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Memory".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/memory.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/memory.cc".p(), 14),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/memory.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestMemoryTest>(TestFactoryImpl::<
                    WasmCapiTestMemoryTest,
                >::new_wasm_capi_test_memory_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMemoryTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestMemoryTest),
    pub delete: unsafe fn(*mut WasmCapiTestMemoryTest),
    pub set_up: unsafe fn(*mut WasmCapiTestMemoryTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestMemoryTest),
    pub test_body: unsafe fn(*mut WasmCapiTestMemoryTest),
    pub setup: unsafe fn(*mut WasmCapiTestMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_MEMORY_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestMemoryTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestMemoryTestVtable {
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
