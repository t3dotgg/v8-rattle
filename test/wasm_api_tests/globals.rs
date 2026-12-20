// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/globals.cc

use crate::lib::memory::{UniquePtrWasmCapiTestGlobalsTest, allocator, make_unique, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, WASM_F32, WASM_I64};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_LOCAL_GET};
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
use crate::third_party::wasm_api::wasm::{
    Extern, Func, Global, GlobalType, Mutability, Ref, Trap, Val, ValKind, ValType, destroyer, vec,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestGlobalsTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestGlobalsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mutable = true;
        let immutable = false;
        // Define imported and exported globals in the module.
        let cfi_index = WasmModuleBuilder::add_global_import(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"const f32".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            WASM_F32.to_value_type(),
            immutable,
            basic_string_view::<i8, CharTraitsI8>::new(),
            ImportEncoding::Regular,
        );
        let cii_index = WasmModuleBuilder::add_global_import(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"const i64".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            WASM_I64.to_value_type(),
            immutable,
            basic_string_view::<i8, CharTraitsI8>::new(),
            ImportEncoding::Regular,
        );
        let vfi_index = WasmModuleBuilder::add_global_import(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"var f32".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            WASM_F32.to_value_type(),
            mutable,
            basic_string_view::<i8, CharTraitsI8>::new(),
            ImportEncoding::Regular,
        );
        let vii_index = WasmModuleBuilder::add_global_import(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"var i64".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            WASM_I64.to_value_type(),
            mutable,
            basic_string_view::<i8, CharTraitsI8>::new(),
            ImportEncoding::Regular,
        );
        let num_imported: i32 = 4;
        let cfe_index = (num_imported as u32).wrapping_add(WasmModuleBuilder::add_exported_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_F32.to_value_type(),
            immutable,
            WasmInitExpr::from_f32(5.0),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"const f32".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ));
        let cie_index = (num_imported as u32).wrapping_add(WasmModuleBuilder::add_exported_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_I64.to_value_type(),
            immutable,
            WasmInitExpr::from_isize(6),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"const i64".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ));
        let vfe_index = (num_imported as u32).wrapping_add(WasmModuleBuilder::add_exported_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_F32.to_value_type(),
            mutable,
            WasmInitExpr::from_f32(7.0),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"var f32".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ));
        let vie_index = (num_imported as u32).wrapping_add(WasmModuleBuilder::add_exported_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_I64.to_value_type(),
            mutable,
            WasmInitExpr::from_isize(8),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"var i64".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ));
        // Define functions for inspecting globals.
        let mut f32_type: [ValueType; 1] = [WASM_F32.to_value_type()];
        let mut i64_type: [ValueType; 1] = [WASM_I64.to_value_type()];
        let mut return_f32 = Signature::<ValueType>::new(1, 0, &raw mut f32_type as *const ValueType);
        let mut return_i64 = Signature::<ValueType>::new(1, 0, &raw mut i64_type as *const ValueType);
        let mut gcfi: [u8; 2] = [EXPR_GLOBAL_GET as u8, cfi_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get const f32 import".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcfi as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gcii: [u8; 2] = [EXPR_GLOBAL_GET as u8, cii_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get const i64 import".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcii as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        let mut gvfi: [u8; 2] = [EXPR_GLOBAL_GET as u8, vfi_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get var f32 import".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvfi as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gvii: [u8; 2] = [EXPR_GLOBAL_GET as u8, vii_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get var i64 import".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvii as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        let mut gcfe: [u8; 2] = [EXPR_GLOBAL_GET as u8, cfe_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get const f32 export".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcfe as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gcie: [u8; 2] = [EXPR_GLOBAL_GET as u8, cie_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get const i64 export".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            &raw mut gcie as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        let mut gvfe: [u8; 2] = [EXPR_GLOBAL_GET as u8, vfe_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get var f32 export".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvfe as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_f32,
        );
        let mut gvie: [u8; 2] = [EXPR_GLOBAL_GET as u8, vie_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"get var i64 export".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut gvie as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut return_i64,
        );
        // Define functions for manipulating globals.
        let mut param_f32 = Signature::<ValueType>::new(0, 1, &raw mut f32_type as *const ValueType);
        let mut param_i64 = Signature::<ValueType>::new(0, 1, &raw mut i64_type as *const ValueType);
        let mut svfi: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vfi_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"set var f32 import".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svfi as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_f32,
        );
        let mut svii: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vii_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"set var i64 import".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svii as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_i64,
        );
        let mut svfe: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vfe_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"set var f32 export".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svfe as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_f32,
        );
        let mut svie: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vie_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"set var i64 export".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            &raw mut svie as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut param_i64,
        );
        // Create imported globals.
        rt::scoped!(unique_ptr<GlobalType, destroyer>, const_f32_type = GlobalType::make(&mut rt::scoped(ValType::make(ValKind::F32)).0, Mutability::CONST));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, const_i64_type = GlobalType::make(&mut rt::scoped(ValType::make(ValKind::I64)).0, Mutability::CONST));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, var_f32_type = GlobalType::make(&mut rt::scoped(ValType::make(ValKind::F32)).0, Mutability::VAR));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, var_i64_type = GlobalType::make(&mut rt::scoped(ValType::make(ValKind::I64)).0, Mutability::VAR));
        rt::scoped!(unique_ptr<Global, destroyer>, const_f32_import = {
            rt::temp!(t, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), const_f32_type.get(), {
                Val::f32_with_x(t.p(), 1.0);
                t.live()
            })
        });
        rt::scoped!(unique_ptr<Global, destroyer>, const_i64_import = {
            rt::temp!(t, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), const_i64_type.get(), {
                Val::i64_with_x(t.p(), 2);
                t.live()
            })
        });
        rt::scoped!(unique_ptr<Global, destroyer>, var_f32_import = {
            rt::temp!(t, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), var_f32_type.get(), {
                Val::f32_with_x(t.p(), 3.0);
                t.live()
            })
        });
        rt::scoped!(unique_ptr<Global, destroyer>, var_i64_import = {
            rt::temp!(t, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), var_i64_type.get(), {
                Val::i64_with_x(t.p(), 4);
                t.live()
            })
        });
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_global(
            &raw mut imports,
            const_f32_import.get(),
            const_i64_import.get(),
            var_f32_import.get(),
            var_i64_import.get(),
        );
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        // Extract exports.
        let mut i: usize = 0;
        let const_f32_export = WasmCapiTest::get_exported_global(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let const_i64_export = WasmCapiTest::get_exported_global(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let var_f32_export = WasmCapiTest::get_exported_global(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let var_i64_export = WasmCapiTest::get_exported_global(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_f32_import = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_i64_import = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_f32_import = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_i64_import = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_f32_export = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_const_i64_export = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_f32_export = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let get_var_i64_export = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_f32_import = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_i64_import = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_f32_export = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        let set_var_i64_export = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, i);
        i = i.wrapping_add(1);
        // Try cloning.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Global::copy(var_f32_import.arrow())).0.arrow() as *const Ref,
                        var_f32_import.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"var_f32_import->copy()->same(var_f32_import.get())".as_ptr(),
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
        // Check initial values.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"1.f".as_ptr(),
                    c"const_f32_import->get().f32()".as_ptr(),
                    &1.0,
                    &Val::f32({
                        Global::get(t.p(), const_f32_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"2".as_ptr(),
                    c"const_i64_import->get().i64()".as_ptr(),
                    &2,
                    &Val::i64({
                        Global::get(t.p(), const_i64_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"3.f".as_ptr(),
                    c"var_f32_import->get().f32()".as_ptr(),
                    &3.0,
                    &Val::f32({
                        Global::get(t.p(), var_f32_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"4".as_ptr(),
                    c"var_i64_import->get().i64()".as_ptr(),
                    &4,
                    &Val::i64({
                        Global::get(t.p(), var_i64_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"5.f".as_ptr(),
                    c"const_f32_export->get().f32()".as_ptr(),
                    &5.0,
                    &Val::f32({
                        Global::get(t.p(), const_f32_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"6".as_ptr(),
                    c"const_i64_export->get().i64()".as_ptr(),
                    &6,
                    &Val::i64({
                        Global::get(t.p(), const_i64_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"7.f".as_ptr(),
                    c"var_f32_export->get().f32()".as_ptr(),
                    &7.0,
                    &Val::f32({
                        Global::get(t.p(), var_f32_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"8".as_ptr(),
                    c"var_i64_export->get().i64()".as_ptr(),
                    &8,
                    &Val::i64({
                        Global::get(t.p(), var_i64_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut result = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut result, 1);
        let _result = rt::guard(&raw mut result);
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_args, 0);
        let _empty_args = rt::guard(&raw mut empty_args);
        &mut rt::scoped(Func::call(get_const_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"1.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &1.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_const_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &2,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"3.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &3.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &4,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_const_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"5.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &5.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_const_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &6,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"7.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &7.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"8".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &8,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Modify variables through the API and check again.
        {
            rt::temp!(t, Val);
            Global::set(var_f32_import.arrow(), {
                Val::f32_with_x(t.p(), 33.0);
                t.live()
            });
        }
        {
            rt::temp!(t, Val);
            Global::set(var_i64_import.arrow(), {
                Val::i64_with_x(t.p(), 34);
                t.live()
            });
        }
        {
            rt::temp!(t, Val);
            Val::f32_with_x(t.p(), 35.0);
            Global::set(var_f32_export, t.live());
        }
        {
            rt::temp!(t, Val);
            Val::i64_with_x(t.p(), 36);
            Global::set(var_i64_export, t.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"33.f".as_ptr(),
                    c"var_f32_import->get().f32()".as_ptr(),
                    &33.0,
                    &Val::f32({
                        Global::get(t.p(), var_f32_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"34".as_ptr(),
                    c"var_i64_import->get().i64()".as_ptr(),
                    &34,
                    &Val::i64({
                        Global::get(t.p(), var_i64_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"35.f".as_ptr(),
                    c"var_f32_export->get().f32()".as_ptr(),
                    &35.0,
                    &Val::f32({
                        Global::get(t.p(), var_f32_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"36".as_ptr(),
                    c"var_i64_export->get().i64()".as_ptr(),
                    &36,
                    &Val::i64({
                        Global::get(t.p(), var_i64_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"33.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &33.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"34".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &34,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"35.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &35.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"36".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &36,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Modify variables through calls and check again.
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut args, 1);
        let _args = rt::guard(&raw mut args);
        {
            rt::temp!(t, Val);
            Val::f32_with_x(t.p(), 73.0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(set_var_f32_import, &raw const args, &raw mut empty_rets)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            rt::temp!(t, Val);
            Val::i64_with_x(t.p(), 74);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(set_var_i64_import, &raw const args, &raw mut empty_rets)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            rt::temp!(t, Val);
            Val::f32_with_x(t.p(), 75.0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(set_var_f32_export, &raw const args, &raw mut empty_rets)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            rt::temp!(t, Val);
            Val::i64_with_x(t.p(), 76);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        &mut rt::scoped(Func::call(set_var_i64_export, &raw const args, &raw mut empty_rets)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"73.f".as_ptr(),
                    c"var_f32_import->get().f32()".as_ptr(),
                    &73.0,
                    &Val::f32({
                        Global::get(t.p(), var_f32_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"74".as_ptr(),
                    c"var_i64_import->get().i64()".as_ptr(),
                    &74,
                    &Val::i64({
                        Global::get(t.p(), var_i64_import.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, f32>(
                    &raw mut gtest_ar,
                    c"75.f".as_ptr(),
                    c"var_f32_export->get().f32()".as_ptr(),
                    &75.0,
                    &Val::f32({
                        Global::get(t.p(), var_f32_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, isize>(
                    &raw mut gtest_ar,
                    c"76".as_ptr(),
                    c"var_i64_export->get().i64()".as_ptr(),
                    &76,
                    &Val::i64({
                        Global::get(t.p(), var_i64_export);
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"73.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &73.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_import, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"74".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &74,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_f32_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"75.f".as_ptr(),
                c"result[0].f32()".as_ptr(),
                &75.0,
                &Val::f32(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        &mut rt::scoped(Func::call(get_var_i64_export, &raw const empty_args, &raw mut result)).0
            as *mut unique_ptr<Trap, destroyer>;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"76".as_ptr(),
                c"result[0].i64()".as_ptr(),
                &76,
                &Val::i64(vec::<Val>::index(&raw mut result, 0)),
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
                        c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                        196,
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
        rt::temp!(t_4, UniquePtrWasmCapiTestGlobalsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Globals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/globals.cc".as_ptr(),
                13,
            ),
            UniquePtrWasmCapiTestGlobalsTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<WasmCapiTestGlobalsTest>>(TestFactoryImplVtable::<
                        WasmCapiTestGlobalsTest,
                    >::new_wasm_capi_test_globals_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestGlobalsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_GLOBALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestGlobalsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestGlobalsTest),
    pub delete: unsafe fn(*mut WasmCapiTestGlobalsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestGlobalsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestGlobalsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestGlobalsTest),
    pub setup: unsafe fn(*mut WasmCapiTestGlobalsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_GLOBALS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestGlobalsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestGlobalsTestVtable {
            destroy: WasmCapiTestGlobalsTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestGlobalsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestGlobalsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
