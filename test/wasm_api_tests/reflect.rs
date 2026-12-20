// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/reflect.cc

use crate::imports::strncmp;
use crate::lib::memory::{UniquePtrWasmCapiTestReflectTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::unreachable;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_constants::{EXTERNAL_MEMORY, EXTERNAL_TABLE};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder;
use crate::src::wasm::wasm_opcodes::EXPR_UNREACHABLE;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    ExportType, Extern, ExternKind, ExternType, Func, FuncType, GlobalType, MemoryType, Module, Mutability, Name,
    TableType, ValKind, ValType, destroyer, vec,
};

pub static FUNC_NAME: rt::Global<*const i8> = rt::Global::new(c"func1".as_ptr());

pub static GLOBAL_NAME: rt::Global<*const i8> = rt::Global::new(c"global2".as_ptr());

pub static TABLE_NAME: rt::Global<*const i8> = rt::Global::new(c"table3".as_ptr());

pub static MEMORY_NAME: rt::Global<*const i8> = rt::Global::new(c"memory4".as_ptr());

pub unsafe fn expect_name(expected: *const i8, name: *const Name) {
    let len: usize = rt::strlen(expected);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"len".as_ptr(),
            c"name.size()".as_ptr(),
            &raw const len,
            &Name::size(name),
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
                    c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                    30,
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
            c"strncmp(expected, name.get(), len)".as_ptr(),
            &0,
            &strncmp(expected, Name::get(name), len),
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
                    c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                    31,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestReflectTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestReflectTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create a module exporting a function, a global, a table, and a memory.
        let mut code: [u8; 1] = [EXPR_UNREACHABLE as u8];
        let mut types: [ValueType; 6] = [
            WASM_I32.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
        ];
        let mut sig = FunctionSig::new(2, 4, &raw mut types as *const ValueType);
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            string_view::from_s(*FUNC_NAME.p()),
            &raw mut code as *mut u8,
            rt::len(&raw const code),
            &raw mut sig,
        );
        WasmModuleBuilder::add_exported_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_F64.to_value_type(),
            false,
            WasmInitExpr::from_f64(0.0),
            string_view::from_s(*GLOBAL_NAME.p()),
        );
        WasmModuleBuilder::add_table_with_max_size(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_FUNC_REF.base.to_value_type(),
            12,
            12,
            AddressType::I32,
        );
        WasmModuleBuilder::add_export_import_export_kind_code(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            string_view::from_s(*TABLE_NAME.p()),
            EXTERNAL_TABLE,
            0,
        );
        WasmModuleBuilder::add_memory(WasmCapiTest::builder(this as *mut WasmCapiTest), 1);
        WasmModuleBuilder::add_export_import_export_kind_code(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            string_view::from_s(*MEMORY_NAME.p()),
            EXTERNAL_MEMORY,
            0,
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_uninitialized(&raw mut imports, 0);
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        rt::object!(
            vec<unique_ptr<ExportType, destroyer>>,
            export_types = Module::exports(WasmCapiTest::module(this as *mut WasmCapiTest))
        );
        let exports = WasmCapiTest::exports(this as *mut WasmCapiTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"exports.size()".as_ptr(),
                c"export_types.size()".as_ptr(),
                &vec::<unique_ptr<Extern, destroyer>>::size(exports),
                &vec::<unique_ptr<ExportType, destroyer>>::size(export_types),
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
                        c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                        57,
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
                c"4u".as_ptr(),
                c"exports.size()".as_ptr(),
                &4,
                &vec::<unique_ptr<Extern, destroyer>>::size(exports),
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
                        c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i: usize = 0;
        while i < vec::<unique_ptr<Extern, destroyer>>::size(exports) {
            let kind = Extern::kind((*vec::<unique_ptr<Extern, destroyer>>::index(exports, i)).arrow());
            let extern_type =
                ExportType::type_((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ExternKind, ExternKind>(
                    &raw mut gtest_ar,
                    c"kind".as_ptr(),
                    c"extern_type->kind()".as_ptr(),
                    &raw const kind,
                    &ExternType::kind(extern_type),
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
                            c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if matches!(kind, ExternKind::FUNC) {
                expect_name(
                    *FUNC_NAME.p(),
                    ExportType::name((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow()),
                );
                let type_ = ExternType::func(extern_type);
                let params = FuncType::params(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"4u".as_ptr(),
                        c"params.size()".as_ptr(),
                        &4,
                        &vec::<unique_ptr<ValType, destroyer>>::size(params),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                67,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::I32".as_ptr(),
                        c"params[0]->kind()".as_ptr(),
                        &ValKind::I32,
                        &ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(params, 0)).arrow()),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                68,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::I64".as_ptr(),
                        c"params[1]->kind()".as_ptr(),
                        &ValKind::I64,
                        &ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(params, 1)).arrow()),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                69,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::F32".as_ptr(),
                        c"params[2]->kind()".as_ptr(),
                        &ValKind::F32,
                        &ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(params, 2)).arrow()),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                70,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::F64".as_ptr(),
                        c"params[3]->kind()".as_ptr(),
                        &ValKind::F64,
                        &ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(params, 3)).arrow()),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                71,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                let results = FuncType::results(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"results.size()".as_ptr(),
                        &2,
                        &vec::<unique_ptr<ValType, destroyer>>::size(results),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                73,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::I32".as_ptr(),
                        c"results[0]->kind()".as_ptr(),
                        &ValKind::I32,
                        &ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(results, 0)).arrow()),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                74,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::EXTERNREF".as_ptr(),
                        c"results[1]->kind()".as_ptr(),
                        &ValKind::EXTERNREF,
                        &ValType::kind((*vec::<unique_ptr<ValType, destroyer>>::index(results, 1)).arrow()),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                75,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                let func =
                    Extern::func_mut((*vec::<unique_ptr<Extern, destroyer>>::index(exports, i)).arrow()) as *const Func;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"4u".as_ptr(),
                        c"func->param_arity()".as_ptr(),
                        &4,
                        &Func::param_arity(func),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                78,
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
                        c"2u".as_ptr(),
                        c"func->result_arity()".as_ptr(),
                        &2,
                        &Func::result_arity(func),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                79,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else if matches!(kind, ExternKind::GLOBAL) {
                expect_name(
                    *GLOBAL_NAME.p(),
                    ExportType::name((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow()),
                );
                let type_ = ExternType::global(extern_type);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::F64".as_ptr(),
                        c"type->content()->kind()".as_ptr(),
                        &ValKind::F64,
                        &ValType::kind(GlobalType::content(type_)),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                84,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<Mutability, Mutability>(
                        &raw mut gtest_ar,
                        c"::wasm::Mutability::CONST".as_ptr(),
                        c"type->mutability()".as_ptr(),
                        &Mutability::CONST,
                        &GlobalType::mutability(type_),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                85,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else if matches!(kind, ExternKind::TABLE) {
                expect_name(
                    *TABLE_NAME.p(),
                    ExportType::name((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow()),
                );
                let type_ = ExternType::table(extern_type);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValKind, ValKind>(
                        &raw mut gtest_ar,
                        c"::wasm::ValKind::FUNCREF".as_ptr(),
                        c"type->element()->kind()".as_ptr(),
                        &ValKind::FUNCREF,
                        &ValType::kind(TableType::element(type_)),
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                90,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                let limits = *TableType::limits(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_u32(
                        &raw mut gtest_ar,
                        c"12u".as_ptr(),
                        c"limits.min".as_ptr(),
                        &12,
                        &raw const limits.min,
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                92,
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
                        c"12u".as_ptr(),
                        c"limits.max".as_ptr(),
                        &12,
                        &raw const limits.max,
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                93,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else if matches!(kind, ExternKind::MEMORY) {
                expect_name(
                    *MEMORY_NAME.p(),
                    ExportType::name((*vec::<unique_ptr<ExportType, destroyer>>::index_mut(export_types, i)).arrow()),
                );
                let type_ = ExternType::memory(extern_type);
                let limits = *MemoryType::limits(type_);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_u32(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"limits.min".as_ptr(),
                        &1,
                        &raw const limits.min,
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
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
                        c"std::numeric_limits<uint32_t>::max()".as_ptr(),
                        c"limits.max".as_ptr(),
                        &u32::MAX,
                        &raw const limits.max,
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
                                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                                100,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                unreachable!();
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Reflect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                36,
            ))
            .0,
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/reflect.cc".as_ptr(),
                36,
            ),
            UniquePtrWasmCapiTestReflectTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WasmCapiTestReflectTest>,
                    UniquePtrWasmCapiTestReflectTest,
                >(
                    TestFactoryImpl::<WasmCapiTestReflectTest>::new_wasm_capi_test_reflect_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestReflectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = rt::table!(WASM_CAPI_TEST_REFLECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestReflectTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestReflectTest),
    pub delete: unsafe fn(*mut WasmCapiTestReflectTest),
    pub set_up: unsafe fn(*mut WasmCapiTestReflectTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestReflectTest),
    pub test_body: unsafe fn(*mut WasmCapiTestReflectTest),
    pub setup: unsafe fn(*mut WasmCapiTestReflectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_REFLECT_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestReflectTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestReflectTestVtable {
            destroy: WasmCapiTestReflectTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestReflectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestReflectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
