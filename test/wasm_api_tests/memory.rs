// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/memory.cc

use crate::lib::memory::{UniquePtrWasmCapiTestMemoryTest, allocator, make_unique, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, WASM_I32};
use crate::src::wasm::wasm_constants::EXTERNAL_MEMORY;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::wasm::wasm_opcodes::{EXPR_LOCAL_GET, EXPR_MEMORY_SIZE};
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::wasm_api::wasm::{Extern, Func, Limits, Memory, MemoryType, Ref, Trap, Val, destroyer, vec};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMemoryTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmModuleBuilder::add_memory_with_max_pages(WasmCapiTest::builder(this as *mut WasmCapiTest), 2, 3);
        WasmModuleBuilder::add_export_import_export_kind_code(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"memory".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            EXTERNAL_MEMORY,
            0,
        );
        let mut i32_type: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
        let mut return_i32 = Signature::<ValueType>::new(1, 0, &raw mut i32_type as *const ValueType);
        let mut param_i32_return_i32 = Signature::<ValueType>::new(1, 1, &raw mut i32_type as *const ValueType);
        let mut param_i32_i32 = Signature::<ValueType>::new(0, 2, &raw mut i32_type as *const ValueType);
        let mut size_code: [u8; 2] = [EXPR_MEMORY_SIZE as u8, 0];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"size".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            &raw mut size_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i32,
        );
        let mut load_code: [u8; 5] =
            [EXPR_LOCAL_GET as u8, 0, load_store_opcode_of(MachineType::Int8(), false) as u8, 0, 0];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"load".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            &raw mut load_code as *mut u8,
            size_of::<[u8; 5]>(),
            &raw mut param_i32_return_i32,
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
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"store".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            &raw mut store_code as *mut u8,
            size_of::<[u8; 7]>(),
            &raw mut param_i32_i32,
        );
        let mut data: [u8; 4] = [1, 2, 3, 4];
        WasmModuleBuilder::add_data_segment(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            &raw mut data as *const u8,
            size_of::<[u8; 4]>() as u32,
            0x1000,
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_uninitialized(&raw mut imports, 0);
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let memory = WasmCapiTest::get_exported_memory(this as *mut WasmCapiTest, 0);
        let size_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 1);
        let load_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 2);
        let store_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 3);
        // Try cloning.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Memory::copy(memory)).0.arrow() as *const Ref,
                        memory as *const Ref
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
                            __data: c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                            __size: 35,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->copy()->same(memory)".as_ptr(),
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
        // Check initial state.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"memory->size()".as_ptr(),
                &2,
                &Memory::size(memory),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0x20000u".as_ptr(),
                c"memory->data_size()".as_ptr(),
                &0x20000,
                &Memory::data_size(memory),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i8>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memory->data()[0]".as_ptr(),
                &0,
                Memory::data(memory).add(0),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i8>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"memory->data()[0x1000]".as_ptr(),
                &1,
                Memory::data(memory).add(0x1000),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i8>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"memory->data()[0x1003]".as_ptr(),
                &4,
                Memory::data(memory).add(0x1003),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut args, 2);
        let _args = rt::guard(&raw mut args);
        let mut result = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut result, 1);
        let _result = rt::guard(&raw mut result);
        // size == 2
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_args, 0);
        let _empty_args = rt::guard(&raw mut empty_args);
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        &mut rt::scoped(Func::call(size_func, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &2,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // load(0) == 0
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0 as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &0,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // load(0x1000) == 1
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x1000);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0 as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &1,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // load(0x1003) == 4
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x1003);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0 as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &4,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // load(0x1FFFF) == 0
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x1FFFF);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0 as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &0,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // load(0x20000) -> trap
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x20000);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(load_func, &raw const args, &raw mut result));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Mutate memory.
        *Memory::data(memory).add(0x1003) = 5;
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x1002);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 6);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 1), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x20000);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i8>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"memory->data()[0x1002]".as_ptr(),
                &6,
                Memory::data(memory).add(0x1002),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i8>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"memory->data()[0x1003]".as_ptr(),
                &5,
                Memory::data(memory).add(0x1003),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x1002);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0 as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &6,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x1003);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0 as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &5,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Grow memory.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"memory->grow(1)".as_ptr(),
                &true,
                &Memory::grow(memory, 1),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"memory->size()".as_ptr(),
                &3,
                &Memory::size(memory),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0x30000u".as_ptr(),
                c"memory->data_size()".as_ptr(),
                &0x30000,
                &Memory::data_size(memory),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x20000);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &0,
                &Val::i32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0x30000);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"memory->grow(1)".as_ptr(),
                &false,
                &Memory::grow(memory, 1),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"memory->grow(0)".as_ptr(),
                &true,
                &Memory::grow(memory, 0),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Create standalone memory.
        // TODO(wasm): Once Wasm allows multiple memories, turn this into an import.
        rt::scoped!(unique_ptr<MemoryType, destroyer>, mem_type = MemoryType::make(Limits::new(5, 5)));
        rt::scoped!(unique_ptr<Memory, destroyer>, memory2 = Memory::make(WasmCapiTest::store(this as *mut WasmCapiTest), mem_type.get()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"memory2->size()".as_ptr(),
                &5,
                &Memory::size(memory2.arrow()),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"memory2->grow(1)".as_ptr(),
                &false,
                &Memory::grow(memory2.arrow(), 1),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"memory2->grow(0)".as_ptr(),
                &true,
                &Memory::grow(memory2.arrow(), 0),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrWasmCapiTestMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Memory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                14,
            ),
            UniquePtrWasmCapiTestMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestMemoryTest>>(TestFactoryImplVtable::<
                    WasmCapiTestMemoryTest,
                >::new_wasm_capi_test_memory_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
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
        type_info: std::ptr::null(),
        slots: WasmCapiTestMemoryTestVtable {
            destroy: WasmCapiTestMemoryTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestMemoryTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestMemoryTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
