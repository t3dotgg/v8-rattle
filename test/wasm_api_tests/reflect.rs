// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/reflect.cc

use crate::imports::strncmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_de2d};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI32, kWasmI64};
use crate::src::wasm::wasm_constants::{kExternalMemory, kExternalTable};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::wasm::wasm_opcodes::kExprUnreachable;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::wasm_api::wasm::{
    ExportType, Extern, ExternType, Func, FuncType, GlobalType, MemoryType, Module, TableType, ValType, extern_kind,
    mutability, val_kind, vec, vec_unique_ptr_ExportType_destroyer, vec_unique_ptr_Extern_destroyer,
    vec_unique_ptr_ValType_destroyer,
};

pub static kFuncName: rt::Global<*const i8> = rt::Global::new(c"func1".as_ptr());

pub static kGlobalName: rt::Global<*const i8> = rt::Global::new(c"global2".as_ptr());

pub static kTableName: rt::Global<*const i8> = rt::Global::new(c"table3".as_ptr());

pub static kMemoryName: rt::Global<*const i8> = rt::Global::new(c"memory4".as_ptr());

pub unsafe fn ExpectName(expected: *const i8, name: *const vec<i8>) {
    let len: usize = rt::strlen(expected);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"len".as_ptr(),
            c"name.size()".as_ptr(),
            &raw const len,
            &vec::<i8>::size(name),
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
                    TestPartResult::kNonFatalFailure,
                    c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                    30,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"strncmp(expected, name.get(), len)".as_ptr(),
            &0,
            &strncmp(expected, vec::<i8>::get_const(name), len),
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
                    TestPartResult::kNonFatalFailure,
                    c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                    31,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Reflect_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Reflect_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Reflect_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Reflect_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Reflect_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Reflect_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Reflect_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Reflect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Reflect_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Reflect_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Reflect_Test_vtable {
            destroy: WasmCapiTest_Reflect_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Reflect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Reflect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Reflect_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Create a module exporting a function, a global, a table, and a memory.
        let mut code: [u8; 1] = [kExprUnreachable as u8];
        let mut types: [ValueType; 6] = [
            kWasmI32.to_ValueType(),
            kWasmExternRef.base.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmF32.to_ValueType(),
            kWasmF64.to_ValueType(),
        ];
        let mut sig = Signature::<ValueType>::new(2, 4, &raw mut types as *const ValueType);
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*kFuncName.p()),
            &raw mut code as *mut u8,
            size_of::<[u8; 1]>(),
            &raw mut sig,
        );
        WasmModuleBuilder::AddExportedGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmF64.to_ValueType(),
            false,
            WasmInitExpr::new_f64(0.0),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*kGlobalName.p()),
        );
        WasmModuleBuilder::AddTable_ValueType_u32_u32_AddressType(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmFuncRef.base.to_ValueType(),
            12,
            12,
            address_type::kI32,
        );
        WasmModuleBuilder::AddExport_ImportExportKindCode(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*kTableName.p()),
            kExternalTable,
            0,
        );
        WasmModuleBuilder::AddMemory(WasmCapiTest::builder(this as *mut WasmCapiTest), 1);
        WasmModuleBuilder::AddExport_ImportExportKindCode(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*kMemoryName.p()),
            kExternalMemory,
            0,
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::wasm_make_uninitialized_usize_5e58d(&raw mut imports, 0);
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        rt::local!(export_types, vec_unique_ptr_ExportType_destroyer);
        Module::exports(export_types, WasmCapiTest::module(this as *mut WasmCapiTest));
        let _export_types = rt::guard(export_types);
        let exports = WasmCapiTest::exports(this as *mut WasmCapiTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"exports.size()".as_ptr(),
                c"export_types.size()".as_ptr(),
                &vec_unique_ptr_Extern_destroyer::size(exports),
                &vec_unique_ptr_ExportType_destroyer::size(export_types),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"exports.size()".as_ptr(),
                &4,
                &vec_unique_ptr_Extern_destroyer::size(exports),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut i: usize = 0;
        while i < vec_unique_ptr_Extern_destroyer::size(exports) {
            let kind = Extern::kind(
                (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_const_964e9(exports, i)).op_arrow(),
            );
            let extern_type = ExportType::type_(
                (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                    &raw mut gtest_ar,
                    c"kind".as_ptr(),
                    c"extern_type->kind()".as_ptr(),
                    &raw const kind,
                    &ExternType::kind(extern_type),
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
                            c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            if kind == extern_kind::FUNC {
                ExpectName(
                    *kFuncName.p(),
                    ExportType::name(
                        (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
                    ),
                );
                let type_ = ExternType::func_const(extern_type);
                let params = FuncType::params(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"4u".as_ptr(),
                        c"params.size()".as_ptr(),
                        &4,
                        &vec_unique_ptr_ValType_destroyer::size(params),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_10, Message);
                            rt::temp!(t_12, AssertHelper);
                            Message::ctor(t_10.p());
                            let a_11 = t_10.live() as *const Message;
                            AssertHelper::ctor(
                                t_12.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                67,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::I32".as_ptr(),
                        c"params[0]->kind()".as_ptr(),
                        &val_kind::I32,
                        &ValType::kind(
                            (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(params, 0)).op_arrow(),
                        ),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor(
                                t_15.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                68,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::I64".as_ptr(),
                        c"params[1]->kind()".as_ptr(),
                        &val_kind::I64,
                        &ValType::kind(
                            (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(params, 1)).op_arrow(),
                        ),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor(
                                t_18.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                69,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::F32".as_ptr(),
                        c"params[2]->kind()".as_ptr(),
                        &val_kind::F32,
                        &ValType::kind(
                            (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(params, 2)).op_arrow(),
                        ),
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_19, Message);
                            rt::temp!(t_21, AssertHelper);
                            Message::ctor(t_19.p());
                            let a_20 = t_19.live() as *const Message;
                            AssertHelper::ctor(
                                t_21.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                70,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_21.live(), a_20);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::F64".as_ptr(),
                        c"params[3]->kind()".as_ptr(),
                        &val_kind::F64,
                        &ValType::kind(
                            (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(params, 3)).op_arrow(),
                        ),
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                71,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                let results = FuncType::results(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"results.size()".as_ptr(),
                        &2,
                        &vec_unique_ptr_ValType_destroyer::size(results),
                    );
                    let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_25, Message);
                            rt::temp!(t_27, AssertHelper);
                            Message::ctor(t_25.p());
                            let a_26 = t_25.live() as *const Message;
                            AssertHelper::ctor(
                                t_27.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                73,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_27.live(), a_26);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::I32".as_ptr(),
                        c"results[0]->kind()".as_ptr(),
                        &val_kind::I32,
                        &ValType::kind(
                            (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(results, 0)).op_arrow(),
                        ),
                    );
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_28, Message);
                            rt::temp!(t_30, AssertHelper);
                            Message::ctor(t_28.p());
                            let a_29 = t_28.live() as *const Message;
                            AssertHelper::ctor(
                                t_30.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                74,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_30.live(), a_29);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::EXTERNREF".as_ptr(),
                        c"results[1]->kind()".as_ptr(),
                        &val_kind::EXTERNREF,
                        &ValType::kind(
                            (*vec_unique_ptr_ValType_destroyer::wasm_op_index_usize_const_964e9(results, 1)).op_arrow(),
                        ),
                    );
                    let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_31, Message);
                            rt::temp!(t_33, AssertHelper);
                            Message::ctor(t_31.p());
                            let a_32 = t_31.live() as *const Message;
                            AssertHelper::ctor(
                                t_33.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                75,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_33.live(), a_32);
                        }
                    }
                }
                let func = Extern::func(
                    (*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_const_964e9(exports, i)).op_arrow(),
                ) as *const Func;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"4u".as_ptr(),
                        c"func->param_arity()".as_ptr(),
                        &4,
                        &Func::param_arity(func),
                    );
                    let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_34, Message);
                            rt::temp!(t_36, AssertHelper);
                            Message::ctor(t_34.p());
                            let a_35 = t_34.live() as *const Message;
                            AssertHelper::ctor(
                                t_36.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                78,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_36.live(), a_35);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"func->result_arity()".as_ptr(),
                        &2,
                        &Func::result_arity(func),
                    );
                    let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_37, Message);
                            rt::temp!(t_39, AssertHelper);
                            Message::ctor(t_37.p());
                            let a_38 = t_37.live() as *const Message;
                            AssertHelper::ctor(
                                t_39.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                79,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_39.live(), a_38);
                        }
                    }
                }
            } else if kind == extern_kind::GLOBAL {
                ExpectName(
                    *kGlobalName.p(),
                    ExportType::name(
                        (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
                    ),
                );
                let type_ = ExternType::global_const(extern_type);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::F64".as_ptr(),
                        c"type->content()->kind()".as_ptr(),
                        &val_kind::F64,
                        &ValType::kind(GlobalType::content(type_)),
                    );
                    let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_40, Message);
                            rt::temp!(t_42, AssertHelper);
                            Message::ctor(t_40.p());
                            let a_41 = t_40.live() as *const Message;
                            AssertHelper::ctor(
                                t_42.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                84,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_42.live(), a_41);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::Mutability::CONST".as_ptr(),
                        c"type->mutability()".as_ptr(),
                        &mutability::CONST,
                        &GlobalType::mutability(type_),
                    );
                    let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_43, Message);
                            rt::temp!(t_45, AssertHelper);
                            Message::ctor(t_43.p());
                            let a_44 = t_43.live() as *const Message;
                            AssertHelper::ctor(
                                t_45.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                85,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_45.live(), a_44);
                        }
                    }
                }
            } else if kind == extern_kind::TABLE {
                ExpectName(
                    *kTableName.p(),
                    ExportType::name(
                        (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
                    ),
                );
                let type_ = ExternType::table_const(extern_type);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::FUNCREF".as_ptr(),
                        c"type->element()->kind()".as_ptr(),
                        &val_kind::FUNCREF,
                        &ValType::kind(TableType::element(type_)),
                    );
                    let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_46, Message);
                            rt::temp!(t_48, AssertHelper);
                            Message::ctor(t_46.p());
                            let a_47 = t_46.live() as *const Message;
                            AssertHelper::ctor(
                                t_48.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                90,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_48.live(), a_47);
                        }
                    }
                }
                let limits = *TableType::limits(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_u32(
                        &raw mut gtest_ar,
                        c"12u".as_ptr(),
                        c"limits.min".as_ptr(),
                        &12,
                        &raw const limits.min,
                    );
                    let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_49, Message);
                            rt::temp!(t_51, AssertHelper);
                            Message::ctor(t_49.p());
                            let a_50 = t_49.live() as *const Message;
                            AssertHelper::ctor(
                                t_51.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                92,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_51.live(), a_50);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_u32(
                        &raw mut gtest_ar,
                        c"12u".as_ptr(),
                        c"limits.max".as_ptr(),
                        &12,
                        &raw const limits.max,
                    );
                    let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_52, Message);
                            rt::temp!(t_54, AssertHelper);
                            Message::ctor(t_52.p());
                            let a_53 = t_52.live() as *const Message;
                            AssertHelper::ctor(
                                t_54.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                93,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_54.live(), a_53);
                        }
                    }
                }
            } else if kind == extern_kind::MEMORY {
                ExpectName(
                    *kMemoryName.p(),
                    ExportType::name(
                        (*vec_unique_ptr_ExportType_destroyer::wasm_op_index_usize_9cb95(export_types, i)).op_arrow(),
                    ),
                );
                let type_ = ExternType::memory_const(extern_type);
                let limits = *MemoryType::limits(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_u32(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"limits.min".as_ptr(),
                        &1,
                        &raw const limits.min,
                    );
                    let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_55, Message);
                            rt::temp!(t_57, AssertHelper);
                            Message::ctor(t_55.p());
                            let a_56 = t_55.live() as *const Message;
                            AssertHelper::ctor(
                                t_57.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                99,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_57.live(), a_56);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_u32(
                        &raw mut gtest_ar,
                        c"std::numeric_limits<uint32_t>::max()".as_ptr(),
                        c"limits.max".as_ptr(),
                        &u32::MAX,
                        &raw const limits.max,
                    );
                    let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_58, Message);
                            rt::temp!(t_60, AssertHelper);
                            Message::ctor(t_58.p());
                            let a_59 = t_58.live() as *const Message;
                            AssertHelper::ctor(
                                t_60.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                100,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_60.live(), a_59);
                        }
                    }
                }
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Reflect_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Reflect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Reflect_Test_test_info_() {
    *WasmCapiTest_Reflect_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Reflect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    36,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                36,
            ),
            unique_ptr_de2d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Reflect_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Reflect_Test,
                >::internal_new_3dfe0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Reflect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
