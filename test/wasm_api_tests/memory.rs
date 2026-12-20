// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/memory.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_1ca6};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, kWasmI32};
use crate::src::wasm::wasm_constants::kExternalMemory;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::wasm::wasm_opcodes::{kExprLocalGet, kExprMemorySize};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5,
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
use crate::third_party::wasm_api::wasm::{Extern, Func, Limits, Memory, MemoryType, Ref, Trap, Val, destroyer, vec};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Memory_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Memory_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Memory_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Memory_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Memory_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Memory_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Memory_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Memory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Memory_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Memory_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Memory_Test_vtable {
            destroy: WasmCapiTest_Memory_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Memory_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Memory_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Memory_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WasmModuleBuilder::AddMemory_u32(WasmCapiTest::builder(this as *mut WasmCapiTest), 2, 3);
        WasmModuleBuilder::AddExport_ImportExportKindCode(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"memory".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            kExternalMemory,
            0,
        );
        let mut i32_type: [ValueType; 2] = [kWasmI32.to_ValueType(), kWasmI32.to_ValueType()];
        let mut return_i32 = Signature::<ValueType>::new(1, 0, &raw mut i32_type as *const ValueType);
        let mut param_i32_return_i32 = Signature::<ValueType>::new(1, 1, &raw mut i32_type as *const ValueType);
        let mut param_i32_i32 = Signature::<ValueType>::new(0, 2, &raw mut i32_type as *const ValueType);
        let mut size_code: [u8; 2] = [kExprMemorySize as u8, 0];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"size".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            &raw mut size_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i32,
        );
        let mut load_code: [u8; 5] =
            [kExprLocalGet as u8, 0, LoadStoreOpcodeOf(MachineType::Int8(), false) as u8, 0, 0];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"load".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            &raw mut load_code as *mut u8,
            size_of::<[u8; 5]>(),
            &raw mut param_i32_return_i32,
        );
        let mut store_code: [u8; 7] =
            [kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, LoadStoreOpcodeOf(MachineType::Int8(), true) as u8, 0, 0];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"store".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            &raw mut store_code as *mut u8,
            size_of::<[u8; 7]>(),
            &raw mut param_i32_i32,
        );
        let mut data: [u8; 4] = [1, 2, 3, 4];
        WasmModuleBuilder::AddDataSegment(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            &raw mut data as *const u8,
            size_of::<[u8; 4]>() as u32,
            0x1000,
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::wasm_make_uninitialized_usize_5e58d(&raw mut imports, 0);
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let memory = WasmCapiTest::GetExportedMemory(this as *mut WasmCapiTest, 0);
        let size_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 1);
        let load_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 2);
        let store_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 3);
        // Try cloning.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Memory::copy(memory)).0.op_arrow() as *const Ref,
                    memory as *const Ref,
                )),
                expected_result: true,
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
                            __data_: c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                            __size_: 35,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"memory->copy()->same(memory)".as_ptr(),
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
        // Check initial state.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"memory->size()".as_ptr(),
                &2,
                &Memory::size(memory),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0x20000u".as_ptr(),
                c"memory->data_size()".as_ptr(),
                &0x20000,
                &Memory::data_size(memory),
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
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memory->data()[0]".as_ptr(),
                &0,
                Memory::data(memory).add(0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"memory->data()[0x1000]".as_ptr(),
                &1,
                Memory::data(memory).add(0x1000),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"memory->data()[0x1003]".as_ptr(),
                &4,
                Memory::data(memory).add(0x1003),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut args, 2);
        let _args = rt::guard(&raw mut args);
        let mut result = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut result, 1);
        let _result = rt::guard(&raw mut result);
        // size == 2
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_args, 0);
        let _empty_args = rt::guard(&raw mut empty_args);
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        &mut rt::scoped(Func::call(size_func, &raw const empty_args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &2,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        // load(0) == 0
        {
            rt::temp!(t_23, Val);
            Val::i32_(t_23.p(), 0);
            let a_24 = t_23.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_24);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &0,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        // load(0x1000) == 1
        {
            rt::temp!(t_28, Val);
            Val::i32_(t_28.p(), 0x1000);
            let a_29 = t_28.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_29);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &1,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        // load(0x1003) == 4
        {
            rt::temp!(t_33, Val);
            Val::i32_(t_33.p(), 0x1003);
            let a_34 = t_33.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_34);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &4,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        // load(0x1FFFF) == 0
        {
            rt::temp!(t_38, Val);
            Val::i32_(t_38.p(), 0x1FFFF);
            let a_39 = t_38.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_39);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &0,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // load(0x20000) -> trap
        {
            rt::temp!(t_43, Val);
            Val::i32_(t_43.p(), 0x20000);
            let a_44 = t_43.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_44);
        }
        let mut trap = Func::call(load_func, &raw const args, &raw mut result);
        let _trap = rt::guard(&raw mut trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        // Mutate memory.
        *Memory::data(memory).add(0x1003) = 5;
        {
            rt::temp!(t_48, Val);
            Val::i32_(t_48.p(), 0x1002);
            let a_49 = t_48.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_49);
        }
        {
            rt::temp!(t_50, Val);
            Val::i32_(t_50.p(), 6);
            let a_51 = t_50.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 1), a_51);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                trap.get(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            rt::temp!(t_55, Val);
            Val::i32_(t_55.p(), 0x20000);
            let a_56 = t_55.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_56);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"memory->data()[0x1002]".as_ptr(),
                &6,
                Memory::data(memory).add(0x1002),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor(
                        t_62.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"memory->data()[0x1003]".as_ptr(),
                &5,
                Memory::data(memory).add(0x1003),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_63, Message);
                    rt::temp!(t_65, AssertHelper);
                    Message::ctor(t_63.p());
                    let a_64 = t_63.live() as *const Message;
                    AssertHelper::ctor(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        {
            rt::temp!(t_66, Val);
            Val::i32_(t_66.p(), 0x1002);
            let a_67 = t_66.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_67);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &6,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            rt::temp!(t_71, Val);
            Val::i32_(t_71.p(), 0x1003);
            let a_72 = t_71.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_72);
        }
        &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &5,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        // Grow memory.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"memory->grow(1)".as_ptr(),
                &true,
                &Memory::grow(memory, 1),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"memory->size()".as_ptr(),
                &3,
                &Memory::size(memory),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0x30000u".as_ptr(),
                c"memory->data_size()".as_ptr(),
                &0x30000,
                &Memory::data_size(memory),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            rt::temp!(t_85, Val);
            Val::i32_(t_85.p(), 0x20000);
            let a_86 = t_85.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_86);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                trap.get(),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"result[0].i32()".as_ptr(),
                &0,
                &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut result, 0)),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                trap.get(),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            rt::temp!(t_96, Val);
            Val::i32_(t_96.p(), 0x30000);
            let a_97 = t_96.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_97);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(load_func, &raw const args, &raw mut result)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(store_func, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &trap.get(),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"memory->grow(1)".as_ptr(),
                &false,
                &Memory::grow(memory, 1),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"memory->grow(0)".as_ptr(),
                &true,
                &Memory::grow(memory, 0),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        // Create standalone memory.
        // TODO(wasm): Once Wasm allows multiple memories, turn this into an import.
        let mut mem_type = MemoryType::make(Limits::new(5, 5));
        let _mem_type = rt::guard(&raw mut mem_type);
        let mut memory2 = Memory::make(WasmCapiTest::store(this as *mut WasmCapiTest), mem_type.get());
        let _memory2 = rt::guard(&raw mut memory2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"memory2->size()".as_ptr(),
                &5,
                &Memory::size(memory2.op_arrow()),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"memory2->grow(1)".as_ptr(),
                &false,
                &Memory::grow(memory2.op_arrow(), 1),
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"memory2->grow(0)".as_ptr(),
                &true,
                &Memory::grow(memory2.op_arrow(), 0),
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_116, Message);
                    rt::temp!(t_118, AssertHelper);
                    Message::ctor(t_116.p());
                    let a_117 = t_116.live() as *const Message;
                    AssertHelper::ctor(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Memory_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Memory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Memory_Test_test_info_() {
    *WasmCapiTest_Memory_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ca6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Memory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/memory.cc".as_ptr(),
                14,
            ),
            unique_ptr_1ca6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Memory_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Memory_Test,
                >::internal_new_66238(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Memory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
