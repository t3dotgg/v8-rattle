// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/table.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_63e2};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, kNoSuperType, kWasmFuncRef, kWasmI32};
use crate::src::wasm::wasm_constants::kExternalTable;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::wasm::wasm_opcodes::{kExprCallIndirect, kExprI32Const, kExprLocalGet};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::common::wasm::wasm_macro_gen::ToByte_ModuleTypeIndex;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239,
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
use crate::third_party::wasm_api::wasm::{
    Extern, Func, Limits, Ref, Table, TableType, Trap, Val, ValType, destroyer, val_kind, vec,
};

pub unsafe fn Negate(args: *const vec<Val>, results: *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    {
        rt::temp!(t_2, Val);
        *t_2.p() = Val::new_i32(Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0)).wrapping_neg());
        let a_1 = t_2.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_1);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn ExpectTrap(func: *const Func, arg1: i32, arg2: i32) {
    let mut args = rt::room!(vec<Val>);
    {
        rt::temp!(t_1, Val);
        rt::temp!(t_2, Val);
        Val::i32_(t_1.p(), arg1);
        vec::<Val>::make_Val_Val(&raw mut args, t_1.live(), {
            Val::i32_(t_2.p(), arg2);
            t_2.live()
        });
    }
    let _args = rt::guard(&raw mut args);
    let mut results = rt::room!(vec<Val>);
    vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
    let _results = rt::guard(&raw mut results);
    let mut trap = Func::call(func, &raw const args, &raw mut results);
    let _trap = rt::guard(&raw mut trap);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Trap>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"trap".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const trap,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_3, Message);
                rt::temp!(t_5, AssertHelper);
                Message::ctor(t_3.p());
                let a_4 = t_3.live() as *const Message;
                AssertHelper::ctor(
                    t_5.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/wasm-api-tests/table.cc".as_ptr(),
                    27,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_5.live(), a_4);
            }
        }
    }
}

pub unsafe fn ExpectResult(expected: i32, func: *const Func, arg1: i32, arg2: i32) {
    let mut args = rt::room!(vec<Val>);
    {
        rt::temp!(t_1, Val);
        rt::temp!(t_2, Val);
        Val::i32_(t_1.p(), arg1);
        vec::<Val>::make_Val_Val(&raw mut args, t_1.live(), {
            Val::i32_(t_2.p(), arg2);
            t_2.live()
        });
    }
    let _args = rt::guard(&raw mut args);
    let mut results = rt::room!(vec<Val>);
    vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
    let _results = rt::guard(&raw mut results);
    let mut trap = Func::call(func, &raw const args, &raw mut results);
    let _trap = rt::guard(&raw mut trap);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"trap".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const trap,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_3, Message);
                rt::temp!(t_5, AssertHelper);
                Message::ctor(t_3.p());
                let a_4 = t_3.live() as *const Message;
                AssertHelper::ctor(
                    t_5.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/wasm-api-tests/table.cc".as_ptr(),
                    34,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_5.live(), a_4);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(
            &raw mut gtest_ar,
            c"expected".as_ptr(),
            c"results[0].i32()".as_ptr(),
            &raw const expected,
            &Val::i32__const(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_6, Message);
                rt::temp!(t_8, AssertHelper);
                Message::ctor(t_6.p());
                let a_7 = t_6.live() as *const Message;
                AssertHelper::ctor(
                    t_8.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/wasm-api-tests/table.cc".as_ptr(),
                    35,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_8.live(), a_7);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Table_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Table_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Table_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Table_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Table_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Table_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Table_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Table_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Table_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Table_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Table_Test_vtable {
            destroy: WasmCapiTest_Table_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Table_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Table_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Table_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let table_index = WasmModuleBuilder::AddTable_ValueType_u32_u32_AddressType(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmFuncRef.base.to_ValueType(),
            2,
            10,
            address_type::kI32,
        );
        WasmModuleBuilder::AddExport_ImportExportKindCode(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"table".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            kExternalTable,
            table_index,
        );
        let sig_i_i_index = WasmModuleBuilder::AddSignature(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            true,
            kNoSuperType,
        );
        let mut reps: [ValueType; 3] = [kWasmI32.to_ValueType(), kWasmI32.to_ValueType(), kWasmI32.to_ValueType()];
        let mut call_sig = Signature::<ValueType>::new(1, 2, &raw mut reps as *const ValueType);
        let mut call_code: [u8; 7] = [
            kExprLocalGet as u8,
            0,
            kExprLocalGet as u8,
            1,
            kExprCallIndirect as u8,
            ToByte_ModuleTypeIndex(sig_i_i_index),
            0,
        ];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"call_indirect".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            &raw mut call_code as *mut u8,
            size_of::<[u8; 7]>(),
            &raw mut call_sig,
        );
        let mut f_code: [u8; 2] = [kExprLocalGet as u8, 0];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            &raw mut f_code as *mut u8,
            size_of::<[u8; 2]>(),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
        let mut g_code: [u8; 2] = [kExprI32Const as u8, 42 & (1u8 << 7).wrapping_sub(1)];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"g".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            &raw mut g_code as *mut u8,
            size_of::<[u8; 2]>(),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
        // Set table[1] to {f}, which has function index 1.
        WasmModuleBuilder::SetIndirectFunction(WasmCapiTest::builder(this as *mut WasmCapiTest), table_index, 1, 1);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::wasm_make_uninitialized_usize_5e58d(&raw mut imports, 0);
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let table = WasmCapiTest::GetExportedTable(this as *mut WasmCapiTest, 0);
        let call_indirect = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 1);
        let f = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 2);
        let g = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 3);
        let mut h = Func::make(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest),
            Some(Negate),
        );
        let _h = rt::guard(&raw mut h);
        // Try cloning.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Table::copy(table)).0.op_arrow() as *const Ref,
                    table as *const Ref,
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
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->copy()->same(table)".as_ptr(),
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
        // Check initial table state.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"table->size()".as_ptr(),
                &2,
                &Table::size(table),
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
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(0)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 0)).0,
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
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(1)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 1)).0,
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
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        ExpectTrap(call_indirect, 0, 0);
        ExpectResult(7, call_indirect, 7, 1);
        ExpectTrap(call_indirect, 0, 2);
        // Mutate table.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::set(table, 0, g as *const Ref)),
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
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->set(0, g)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::set(table, 1, std::ptr::null::<Ref>())),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->set(1, nullptr)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::set(table, 2, f as *const Ref)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->set(2, f)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(0)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 0)).0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(1)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 1)).0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        ExpectResult(42, call_indirect, 7, 0);
        ExpectTrap(call_indirect, 0, 1);
        ExpectTrap(call_indirect, 0, 2);
        // Grow table.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::grow(table, 3, std::ptr::null::<Ref>())),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->grow(3)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"table->size()".as_ptr(),
                &5,
                &Table::size(table),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::set(table, 2, f as *const Ref)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->set(2, f)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::set(table, 3, h.get() as *const Ref)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->set(3, h.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::set(table, 5, std::ptr::null::<Ref>())),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->set(5, nullptr)".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(2)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 2)).0,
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
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(3)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 3)).0,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(4)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 4)).0,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        ExpectResult(5, call_indirect, 5, 2);
        ExpectResult(-6, call_indirect, 6, 3);
        ExpectTrap(call_indirect, 0, 4);
        ExpectTrap(call_indirect, 0, 5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::grow(table, 2, f as *const Ref)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_63, basic_string<i8>);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_62.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        100,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_63.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->grow(2, f)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_63.live()
                        }),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"7u".as_ptr(),
                c"table->size()".as_ptr(),
                &7,
                &Table::size(table),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(5)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 5)).0,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(6)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 6)).0,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::grow(table, 5, std::ptr::null::<Ref>())),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, basic_string<i8>);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->grow(5)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::grow(table, 3, std::ptr::null::<Ref>())),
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
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->grow(3)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Table::grow(table, 0, std::ptr::null::<Ref>())),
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
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->grow(0)".as_ptr(),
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
        // Create standalone table.
        // TODO(wasm+): Once Wasm allows multiple tables, turn this into import.
        let mut tabletype = TableType::make(&mut rt::scoped(ValType::make(val_kind::FUNCREF)).0, Limits::new(5, 5));
        let _tabletype = rt::guard(&raw mut tabletype);
        let mut table2 =
            Table::make(WasmCapiTest::store(this as *mut WasmCapiTest), tabletype.get(), std::ptr::null::<Ref>());
        let _table2 = rt::guard(&raw mut table2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"table2->size()".as_ptr(),
                &5,
                &Table::size(table2.op_arrow()),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table2->get(0)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table2.op_arrow(), 0)).0,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::grow(
                    table2.op_arrow(),
                    1,
                    std::ptr::null::<Ref>(),
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_94, basic_string<i8>);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_94.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table2->grow(1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_94.live()
                        }),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Table::grow(
                    table2.op_arrow(),
                    0,
                    std::ptr::null::<Ref>(),
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_95, Message);
                    rt::temp!(t_98, basic_string<i8>);
                    rt::temp!(t_97, AssertHelper);
                    Message::ctor(t_95.p());
                    let a_96 = t_95.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_97.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_98.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table2->grow(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_98.live()
                        }),
                    );
                    AssertHelper::op_assign(t_97.live(), a_96);
                }
            }
        }
        let mut table3 = Table::make(WasmCapiTest::store(this as *mut WasmCapiTest), tabletype.get(), f as *const Ref);
        let _table3 = rt::guard(&raw mut table3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table3->get(0)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table3.op_arrow(), 0)).0,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor(
                        t_101.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/wasm-api-tests/table.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    f as *const Ref,
                    rt::scoped(Table::get(table3.op_arrow(), 0)).0.get(),
                )),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_102, Message);
                    rt::temp!(t_105, basic_string<i8>);
                    rt::temp!(t_104, AssertHelper);
                    Message::ctor(t_102.p());
                    let a_103 = t_102.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_104.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_105.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->same(table3->get(0).get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_105.live()
                        }),
                    );
                    AssertHelper::op_assign(t_104.live(), a_103);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Table_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Table_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Table_Test_test_info_() {
    *WasmCapiTest_Table_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Table".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/table.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/table.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/table.cc".as_ptr(),
                40,
            ),
            unique_ptr_63e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Table_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Table_Test,
                >::internal_new_3878d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Table_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
