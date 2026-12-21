// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/globals.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmCapiTestGlobalsTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_F32, WASM_I64};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_LOCAL_GET};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{Extern, Global, GlobalType, Mutability, Val, ValKind, ValType, destroyer, vec};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestGlobalsTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestGlobalsTest, base: WasmCapiTest);

impl WasmCapiTestGlobalsTest {
    pub unsafe fn test_body(&self) {
        let mutable = true;
        let immutable = false;
        // Define imported and exported globals in the module.
        let cfi_index = self.builder().add_global_import(
            string_view::of(c"const f32"),
            WASM_F32.to_value_type(),
            immutable,
            string_view::new(),
            ImportEncoding::Regular,
        );
        let cii_index = self.builder().add_global_import(
            string_view::of(c"const i64"),
            WASM_I64.to_value_type(),
            immutable,
            string_view::new(),
            ImportEncoding::Regular,
        );
        let vfi_index = self.builder().add_global_import(
            string_view::of(c"var f32"),
            WASM_F32.to_value_type(),
            mutable,
            string_view::new(),
            ImportEncoding::Regular,
        );
        let vii_index = self.builder().add_global_import(
            string_view::of(c"var i64"),
            WASM_I64.to_value_type(),
            mutable,
            string_view::new(),
            ImportEncoding::Regular,
        );
        let num_imported: i32 = 4;
        let cfe_index = (num_imported as u32).wrapping_add(self.builder().add_exported_global(
            WASM_F32.to_value_type(),
            immutable,
            WasmInitExpr::from_f32(5.0),
            string_view::of(c"const f32"),
        ));
        let cie_index = (num_imported as u32).wrapping_add(self.builder().add_exported_global(
            WASM_I64.to_value_type(),
            immutable,
            WasmInitExpr::from_isize(6),
            string_view::of(c"const i64"),
        ));
        let vfe_index = (num_imported as u32).wrapping_add(self.builder().add_exported_global(
            WASM_F32.to_value_type(),
            mutable,
            WasmInitExpr::from_f32(7.0),
            string_view::of(c"var f32"),
        ));
        let vie_index = (num_imported as u32).wrapping_add(self.builder().add_exported_global(
            WASM_I64.to_value_type(),
            mutable,
            WasmInitExpr::from_isize(8),
            string_view::of(c"var i64"),
        ));
        // Define functions for inspecting globals.
        let mut f32_type: [ValueType; 1] = [WASM_F32.to_value_type()];
        let mut i64_type: [ValueType; 1] = [WASM_I64.to_value_type()];
        let mut return_f32 = FunctionSig::new(1, 0, f32_type.p().cast());
        let mut return_i64 = FunctionSig::new(1, 0, i64_type.p().cast());
        let mut gcfi: [u8; 2] = [EXPR_GLOBAL_GET as u8, cfi_index as u8];
        self.add_exported_function(
            string_view::of(c"get const f32 import"),
            gcfi.p().cast(),
            rt::len(gcfi.p()),
            return_f32.p(),
        );
        let mut gcii: [u8; 2] = [EXPR_GLOBAL_GET as u8, cii_index as u8];
        self.add_exported_function(
            string_view::of(c"get const i64 import"),
            gcii.p().cast(),
            rt::len(gcii.p()),
            return_i64.p(),
        );
        let mut gvfi: [u8; 2] = [EXPR_GLOBAL_GET as u8, vfi_index as u8];
        self.add_exported_function(
            string_view::of(c"get var f32 import"),
            gvfi.p().cast(),
            rt::len(gvfi.p()),
            return_f32.p(),
        );
        let mut gvii: [u8; 2] = [EXPR_GLOBAL_GET as u8, vii_index as u8];
        self.add_exported_function(
            string_view::of(c"get var i64 import"),
            gvii.p().cast(),
            rt::len(gvii.p()),
            return_i64.p(),
        );
        let mut gcfe: [u8; 2] = [EXPR_GLOBAL_GET as u8, cfe_index as u8];
        self.add_exported_function(
            string_view::of(c"get const f32 export"),
            gcfe.p().cast(),
            rt::len(gcfe.p()),
            return_f32.p(),
        );
        let mut gcie: [u8; 2] = [EXPR_GLOBAL_GET as u8, cie_index as u8];
        self.add_exported_function(
            string_view::of(c"get const i64 export"),
            gcie.p().cast(),
            rt::len(gcie.p()),
            return_i64.p(),
        );
        let mut gvfe: [u8; 2] = [EXPR_GLOBAL_GET as u8, vfe_index as u8];
        self.add_exported_function(
            string_view::of(c"get var f32 export"),
            gvfe.p().cast(),
            rt::len(gvfe.p()),
            return_f32.p(),
        );
        let mut gvie: [u8; 2] = [EXPR_GLOBAL_GET as u8, vie_index as u8];
        self.add_exported_function(
            string_view::of(c"get var i64 export"),
            gvie.p().cast(),
            rt::len(gvie.p()),
            return_i64.p(),
        );
        // Define functions for manipulating globals.
        let mut param_f32 = FunctionSig::new(0, 1, f32_type.p().cast());
        let mut param_i64 = FunctionSig::new(0, 1, i64_type.p().cast());
        let mut svfi: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vfi_index as u8];
        self.add_exported_function(
            string_view::of(c"set var f32 import"),
            svfi.p().cast(),
            rt::len(svfi.p()),
            param_f32.p(),
        );
        let mut svii: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vii_index as u8];
        self.add_exported_function(
            string_view::of(c"set var i64 import"),
            svii.p().cast(),
            rt::len(svii.p()),
            param_i64.p(),
        );
        let mut svfe: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vfe_index as u8];
        self.add_exported_function(
            string_view::of(c"set var f32 export"),
            svfe.p().cast(),
            rt::len(svfe.p()),
            param_f32.p(),
        );
        let mut svie: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, vie_index as u8];
        self.add_exported_function(
            string_view::of(c"set var i64 export"),
            svie.p().cast(),
            rt::len(svie.p()),
            param_i64.p(),
        );
        // Create imported globals.
        rt::scoped!(unique_ptr<GlobalType, destroyer>, const_f32_type = GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::F32)).0), Mutability::CONST));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, const_i64_type = GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::I64)).0), Mutability::CONST));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, var_f32_type = GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::F32)).0), Mutability::VAR));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, var_i64_type = GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::I64)).0), Mutability::VAR));
        rt::scoped!(unique_ptr<Global, destroyer>, const_f32_import = {
            let a = self.store();
            let a_2 = const_f32_type.get();
            rt::object!(t = Val::f32_with_f32(1.0));
            Global::make(a, a_2, t)
        });
        rt::scoped!(unique_ptr<Global, destroyer>, const_i64_import = {
            let a = self.store();
            let a_2 = const_i64_type.get();
            rt::object!(t = Val::i64_with_isize(2));
            Global::make(a, a_2, t)
        });
        rt::scoped!(unique_ptr<Global, destroyer>, var_f32_import = {
            let a = self.store();
            let a_2 = var_f32_type.get();
            rt::object!(t = Val::f32_with_f32(3.0));
            Global::make(a, a_2, t)
        });
        rt::scoped!(unique_ptr<Global, destroyer>, var_i64_import = {
            let a = self.store();
            let a_2 = var_i64_type.get();
            rt::object!(t = Val::i64_with_isize(4));
            Global::make(a, a_2, t)
        });
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_global(const_f32_import.get(), const_i64_import.get(), var_f32_import.get(), var_i64_import.get()));
        self.instantiate(imports.p());
        // Extract exports.
        let mut i: usize = 0;
        let const_f32_export = self.get_exported_global(i);
        i = i.wrapping_add(1);
        let const_i64_export = self.get_exported_global(i);
        i = i.wrapping_add(1);
        let var_f32_export = self.get_exported_global(i);
        i = i.wrapping_add(1);
        let var_i64_export = self.get_exported_global(i);
        i = i.wrapping_add(1);
        let get_const_f32_import = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_const_i64_import = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_var_f32_import = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_var_i64_import = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_const_f32_export = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_const_i64_export = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_var_f32_export = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let get_var_i64_export = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let set_var_f32_import = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let set_var_i64_import = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let set_var_f32_export = self.get_exported_function(i);
        i = i.wrapping_add(1);
        let set_var_i64_export = self.get_exported_function(i);
        i = i.wrapping_add(1);
        // Try cloning.
        expect_true!(
            rt::scoped(var_f32_import.copy()).0.same(var_f32_import.get().cast()),
            c"../../test/wasm-api-tests/globals.cc",
            c"var_f32_import->copy()->same(var_f32_import.get())",
            121
        );
        // Check initial values.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"1.f".p(),
                    c"const_f32_import->get().f32()".p(),
                    Ptr::to(&mut 1.0),
                    Ptr::to(
                        &mut ({
                            const_f32_import.arrow().get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        124,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"2".p(),
                    c"const_i64_import->get().i64()".p(),
                    Ptr::to(&mut 2),
                    Ptr::to(
                        &mut ({
                            const_i64_import.arrow().get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        125,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"3.f".p(),
                    c"var_f32_import->get().f32()".p(),
                    Ptr::to(&mut 3.0),
                    Ptr::to(
                        &mut ({
                            var_f32_import.arrow().get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        126,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"4".p(),
                    c"var_i64_import->get().i64()".p(),
                    Ptr::to(&mut 4),
                    Ptr::to(
                        &mut ({
                            var_i64_import.arrow().get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        127,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"5.f".p(),
                    c"const_f32_export->get().f32()".p(),
                    Ptr::to(&mut 5.0),
                    Ptr::to(
                        &mut ({
                            const_f32_export.get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        128,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"6".p(),
                    c"const_i64_export->get().i64()".p(),
                    Ptr::to(&mut 6),
                    Ptr::to(
                        &mut ({
                            const_i64_export.get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        129,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"7.f".p(),
                    c"var_f32_export->get().f32()".p(),
                    Ptr::to(&mut 7.0),
                    Ptr::to(
                        &mut ({
                            var_f32_export.get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        130,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"8".p(),
                    c"var_i64_export->get().i64()".p(),
                    Ptr::to(&mut 8),
                    Ptr::to(
                        &mut ({
                            var_i64_export.get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        131,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(mut result = vec::<Val>::make_uninitialized(1));
        rt::object!(mut empty_args = vec::<Val>::make_uninitialized(0));
        Ptr::to(&mut rt::scoped(get_const_f32_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"1.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            136
        );
        Ptr::to(&mut rt::scoped(get_const_i64_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"2",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            138
        );
        Ptr::to(&mut rt::scoped(get_var_f32_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 3.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"3.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            140
        );
        Ptr::to(&mut rt::scoped(get_var_i64_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"4",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            142
        );
        Ptr::to(&mut rt::scoped(get_const_f32_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 5.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"5.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            144
        );
        Ptr::to(&mut rt::scoped(get_const_i64_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"6",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            146
        );
        Ptr::to(&mut rt::scoped(get_var_f32_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 7.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"7.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            148
        );
        Ptr::to(&mut rt::scoped(get_var_i64_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"8",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            150
        );
        // Modify variables through the API and check again.
        {
            rt::temp!(t, Val);
            var_f32_import.set({
                Val::f32_with_f32(t.p(), 33.0);
                t.live()
            });
        }
        {
            rt::temp!(t, Val);
            var_i64_import.set({
                Val::i64_with_isize(t.p(), 34);
                t.live()
            });
        }
        {
            rt::object!(t = Val::f32_with_f32(35.0));
            var_f32_export.set(t);
        }
        {
            rt::object!(t = Val::i64_with_isize(36));
            var_i64_export.set(t);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"33.f".p(),
                    c"var_f32_import->get().f32()".p(),
                    Ptr::to(&mut 33.0),
                    Ptr::to(
                        &mut ({
                            var_f32_import.arrow().get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        158,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"34".p(),
                    c"var_i64_import->get().i64()".p(),
                    Ptr::to(&mut 34),
                    Ptr::to(
                        &mut ({
                            var_i64_import.arrow().get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        159,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"35.f".p(),
                    c"var_f32_export->get().f32()".p(),
                    Ptr::to(&mut 35.0),
                    Ptr::to(
                        &mut ({
                            var_f32_export.get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        160,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"36".p(),
                    c"var_i64_export->get().i64()".p(),
                    Ptr::to(&mut 36),
                    Ptr::to(
                        &mut ({
                            var_i64_export.get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        161,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        Ptr::to(&mut rt::scoped(get_var_f32_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 33.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"33.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            164
        );
        Ptr::to(&mut rt::scoped(get_var_i64_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 34),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"34",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            166
        );
        Ptr::to(&mut rt::scoped(get_var_f32_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 35.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"35.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            168
        );
        Ptr::to(&mut rt::scoped(get_var_i64_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 36),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"36",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            170
        );
        // Modify variables through calls and check again.
        rt::object!(mut empty_rets = vec::<Val>::make_uninitialized(0));
        rt::object!(mut args = vec::<Val>::make_uninitialized(1));
        {
            rt::object!(t = Val::f32_with_f32(73.0));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(set_var_f32_import.call(args.p(), empty_rets.p())).0);
        {
            rt::object!(t = Val::i64_with_isize(74));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(set_var_i64_import.call(args.p(), empty_rets.p())).0);
        {
            rt::object!(t = Val::f32_with_f32(75.0));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(set_var_f32_export.call(args.p(), empty_rets.p())).0);
        {
            rt::object!(t = Val::i64_with_isize(76));
            args.index_mut(0).assign_move(t);
        }
        Ptr::to(&mut rt::scoped(set_var_i64_export.call(args.p(), empty_rets.p())).0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"73.f".p(),
                    c"var_f32_import->get().f32()".p(),
                    Ptr::to(&mut 73.0),
                    Ptr::to(
                        &mut ({
                            var_f32_import.arrow().get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        184,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"74".p(),
                    c"var_i64_import->get().i64()".p(),
                    Ptr::to(&mut 74),
                    Ptr::to(
                        &mut ({
                            var_i64_import.arrow().get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        185,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<f32, _, ()>(
                    gtest_ar.p(),
                    c"75.f".p(),
                    c"var_f32_export->get().f32()".p(),
                    Ptr::to(&mut 75.0),
                    Ptr::to(
                        &mut ({
                            var_f32_export.get(t.p());
                            t.live()
                        })
                        .f32(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        186,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare::<i32, _, ()>(
                    gtest_ar.p(),
                    c"76".p(),
                    c"var_i64_export->get().i64()".p(),
                    Ptr::to(&mut 76),
                    Ptr::to(
                        &mut ({
                            var_i64_export.get(t.p());
                            t.live()
                        })
                        .i64(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/globals.cc".p(),
                        187,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        Ptr::to(&mut rt::scoped(get_var_f32_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 73.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"73.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            190
        );
        Ptr::to(&mut rt::scoped(get_var_i64_import.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 74),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"74",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            192
        );
        Ptr::to(&mut rt::scoped(get_var_f32_export.call(empty_args.p(), result.p())).0);
        expect_eq!(
            Ptr::to(&mut 75.0),
            Ptr::to(&mut result.index_mut(0).f32()),
            f32,
            f32,
            c"75.f",
            c"result[0].f32()",
            c"../../test/wasm-api-tests/globals.cc",
            194
        );
        Ptr::to(&mut rt::scoped(get_var_i64_export.call(empty_args.p(), result.p())).0);
        expect_eq_2!(
            Ptr::to(&mut 76),
            Ptr::to(&mut result.index_mut(0).i64()),
            i32,
            isize,
            c"76",
            c"result[0].i64()",
            c"../../test/wasm-api-tests/globals.cc",
            196
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Globals".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/globals.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    13,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/globals.cc".p(), 13),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/globals.cc".p(),
                13,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestGlobalsTest>(TestFactoryImpl::<
                    WasmCapiTestGlobalsTest,
                >::new_wasm_capi_test_globals_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestGlobalsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_GLOBALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiTestGlobalsTestVtable {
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
