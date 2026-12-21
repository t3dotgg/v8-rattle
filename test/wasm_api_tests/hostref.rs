// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/hostref.cc

use std::ptr;
use crate::lib::memory::{UniquePtrWasmCapiTestHostRefTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_I32};
use crate::src::wasm::wasm_constants::EXTERNAL_TABLE;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_LOCAL_GET, EXPR_TABLE_GET, EXPR_TABLE_SET,
};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_6, expect_true, expect_true_2,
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
use crate::third_party::wasm_api::wasm::{
    Extern, Foreign, Func, FuncType, Ref, Trap, Val, ValKind, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn identity_callback(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    {
        rt::object!(Val, t = args.index(0).copy());
        results.index_mut(0).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn identity_callback_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    identity_callback(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestHostRefTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestHostRefTest, base: WasmCapiTest);

impl WasmCapiTestHostRefTest {
    pub unsafe fn test_body(&self) {
        let mut rr_reps: [ValueType; 2] = [WASM_EXTERN_REF.to_value_type(), WASM_EXTERN_REF.to_value_type()];
        let mut ri_reps: [ValueType; 2] = [WASM_EXTERN_REF.to_value_type(), WASM_I32.to_value_type()];
        let mut ir_reps: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_EXTERN_REF.to_value_type()];
        // Naming convention: result_params_sig.
        let mut r_r_sig = FunctionSig::new(1, 1, rr_reps.p().cast());
        let mut v_r_sig = FunctionSig::new(0, 1, rr_reps.p().cast());
        let mut r_v_sig = FunctionSig::new(1, 0, rr_reps.p().cast());
        let mut v_ir_sig = FunctionSig::new(0, 2, ir_reps.p().cast());
        let mut r_i_sig = FunctionSig::new(1, 1, ri_reps.p().cast());
        let func_index = self.builder().add_import_function_sig(
            string_view::of(c"f"),
            r_r_sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mutable = true;
        let global_index = self.builder().add_exported_global(
            WASM_EXTERN_REF.to_value_type(),
            mutable,
            WasmInitExpr::ref_null_const(WASM_EXTERN_REF.to_heap_type()),
            string_view::of(c"global"),
        );
        let table_index = self.builder().add_table(WASM_EXTERN_REF.to_value_type(), 10);
        self.builder().add_export_import_export_kind_code(string_view::of(c"table"), EXTERNAL_TABLE, table_index);
        let mut global_set_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, global_index as u8];
        self.add_exported_function(
            string_view::of(c"global.set"),
            global_set_code.p().cast(),
            rt::len(global_set_code.p()),
            v_r_sig.p(),
        );
        let mut global_get_code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global_index as u8];
        self.add_exported_function(
            string_view::of(c"global.get"),
            global_get_code.p().cast(),
            rt::len(global_get_code.p()),
            r_v_sig.p(),
        );
        let mut table_set_code: [u8; 6] =
            [EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_TABLE_SET as u8, table_index as u8];
        self.add_exported_function(
            string_view::of(c"table.set"),
            table_set_code.p().cast(),
            rt::len(table_set_code.p()),
            v_ir_sig.p(),
        );
        let mut table_get_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_TABLE_GET as u8, table_index as u8];
        self.add_exported_function(
            string_view::of(c"table.get"),
            table_get_code.p().cast(),
            rt::len(table_get_code.p()),
            r_i_sig.p(),
        );
        let mut func_call_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, func_index as u8];
        self.add_exported_function(
            string_view::of(c"func.call"),
            func_call_code.p().cast(),
            rt::len(func_call_code.p()),
            r_r_sig.p(),
        );
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::EXTERNREF));
            rt::object!(t_3 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t.p()));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::EXTERNREF));
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t_4.p()));
            FuncType::make(t_3, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, callback = Func::make(self.store(), func_type.get(), Some(identity_callback_plain)));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(callback.get()));
        self.instantiate(imports.p());
        let global = self.get_exported_global(0);
        let table = self.get_exported_table(1);
        let global_set = self.get_exported_function(2);
        let global_get = self.get_exported_function(3);
        let table_set = self.get_exported_function(4);
        let table_get = self.get_exported_function(5);
        let func_call = self.get_exported_function(6);
        rt::scoped!(unique_ptr<Foreign, destroyer>, host1 = Foreign::make(self.store()));
        rt::scoped!(unique_ptr<Foreign, destroyer>, host2 = Foreign::make(self.store()));
        host1.set_host_info(Ptr::new(1usize as *mut rt::c_void), None);
        host2.set_host_info(Ptr::new(2usize as *mut rt::c_void), None);
        // Basic checks.
        expect_true!(
            rt::scoped(host1.copy()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"host1->copy()->same(host1.get())",
            82
        );
        expect_true!(
            rt::scoped(host2.copy()).0.same(host2.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"host2->copy()->same(host2.get())",
            83
        );
        rt::object!(mut val = Val::ref_with_ref(Ptr::to(&mut rt::scoped(unique_ptr::<Ref, destroyer>::from_unique_ptr(Ptr::to(&mut rt::scoped(host1.copy()).0))).0)));
        expect_true!(
            rt::scoped(val.ref_().copy()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"val.ref()->copy()->same(host1.get())",
            85
        );
        rt::scoped!(unique_ptr<Ref, destroyer>, ref_ = val.release_ref());
        expect_eq_6!(Ptr::null(), val.ref_(), Ref, c"val.ref()", c"../../test/wasm-api-tests/hostref.cc", 87);
        expect_true!(
            rt::scoped(ref_.copy()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"ref->copy()->same(host1.get())",
            88
        );
        // Interact with the Global.
        rt::object!(mut args = vec::<Val>::make_uninitialized(2));
        rt::object!(mut results = vec::<Val>::make_uninitialized(1));
        rt::object!(mut empty_args = vec::<Val>::make_uninitialized(0));
        rt::object!(mut empty_rets = vec::<Val>::make_uninitialized(0));
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = global_get.call(empty_args.p(), results.p()));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 98);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(results.index_mut(0).release_ref()).0), unique_ptr<Ref, destroyer>, c"nullptr", c"results[0].release_ref()", c"../../test/wasm-api-tests/hostref.cc", 99);
        {
            rt::scoped!(unique_ptr<Foreign, destroyer>, t = host1.get().copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            args.index_mut(0).assign_move(t_3);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_set.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 102);
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_get.call(empty_args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 104);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host1.get())",
            105
        );
        {
            rt::scoped!(unique_ptr<Foreign, destroyer>, t = host2.get().copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            args.index_mut(0).assign_move(t_3);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_set.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 108);
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_get.call(empty_args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 110);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host2.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host2.get())",
            111
        );
        {
            rt::scoped!(unique_ptr<Ref, destroyer>, t = unique_ptr::<Ref, destroyer>::new());
            rt::object!(t_2 = Val::ref_with_ref(t.p()));
            args.index_mut(0).assign_move(t_2);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_set.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 114);
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_get.call(empty_args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 116);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(results.index_mut(0).release_ref()).0), unique_ptr<Ref, destroyer>, c"nullptr", c"results[0].release_ref()", c"../../test/wasm-api-tests/hostref.cc", 117);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                rt::temp!(t_2, unique_ptr<Ref, destroyer>);
                EqHelper::compare::<Ptr<rt::c_void>, unique_ptr<Ref, destroyer>, ()>(
                    gtest_ar.p(),
                    c"nullptr".p(),
                    c"global->get().release_ref()".p(),
                    Ptr::to(&mut Ptr::null()),
                    {
                        global.get(t.p());
                        *t_2.p().m() = t.live().release_ref();
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".p(),
                        119,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        global.set(Ptr::to(
            &mut rt::scoped(Val::with_ref(Ptr::to(
                &mut rt::scoped(unique_ptr::<Ref, destroyer>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(host2.copy()).0,
                )))
                .0,
            )))
            .0,
        ));
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(global_get.call(empty_args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 122);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host2.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host2.get())",
            123
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, Val);
                    global.get(t.p());
                    rt::temp!(t_2, unique_ptr<Ref, destroyer>);
                    *t_2.p().m() = t.live().release_ref();
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.live().same(host2.get().cast())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/wasm-api-tests/hostref.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"global->get().release_ref()->same(host2.get())".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        124,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Interact with the Table.
        {
            rt::object!(t = Val::i32_with_i32(0));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_get.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 129);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(results.index_mut(0).release_ref()).0), unique_ptr<Ref, destroyer>, c"nullptr", c"results[0].release_ref()", c"../../test/wasm-api-tests/hostref.cc", 130);
        {
            rt::object!(t = Val::i32_with_i32(1));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_get.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 133);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(results.index_mut(0).release_ref()).0), unique_ptr<Ref, destroyer>, c"nullptr", c"results[0].release_ref()", c"../../test/wasm-api-tests/hostref.cc", 134);
        {
            rt::object!(t = Val::i32_with_i32(0));
            args.index_mut(0).assign_move(t);
        }
        {
            rt::scoped!(unique_ptr<Foreign, destroyer>, t = host1.get().copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            args.index_mut(1).assign_move(t_3);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_set.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 138);
        {
            rt::object!(t = Val::i32_with_i32(1));
            args.index_mut(0).assign_move(t);
        }
        {
            rt::scoped!(unique_ptr<Foreign, destroyer>, t = host2.get().copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            args.index_mut(1).assign_move(t_3);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_set.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 142);
        {
            rt::object!(t = Val::i32_with_i32(0));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_get.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 145);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host1.get())",
            146
        );
        {
            rt::object!(t = Val::i32_with_i32(1));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_get.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 149);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host2.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host2.get())",
            150
        );
        {
            rt::object!(t = Val::i32_with_i32(0));
            args.index_mut(0).assign_move(t);
        }
        {
            rt::scoped!(unique_ptr<Ref, destroyer>, t = unique_ptr::<Ref, destroyer>::new());
            rt::object!(t_2 = Val::ref_with_ref(t.p()));
            args.index_mut(1).assign_move(t_2);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_set.call(args.p(), empty_rets.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 154);
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_get.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 156);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(results.index_mut(0).release_ref()).0), unique_ptr<Ref, destroyer>, c"nullptr", c"results[0].release_ref()", c"../../test/wasm-api-tests/hostref.cc", 157);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(table.get(2)).0), unique_ptr<Ref, destroyer>, c"nullptr", c"table->get(2)", c"../../test/wasm-api-tests/hostref.cc", 159);
        table.set(2, host1.get().cast());
        {
            rt::object!(t = Val::i32_with_i32(2));
            args.index_mut(0).assign_move(t);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(table_get.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 163);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host1.get())",
            164
        );
        expect_true!(
            rt::scoped(table.get(2)).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"table->get(2)->same(host1.get())",
            165
        );
        // Interact with the Function.
        {
            rt::scoped!(unique_ptr<Ref, destroyer>, t = unique_ptr::<Ref, destroyer>::new());
            rt::object!(t_2 = Val::ref_with_ref(t.p()));
            args.index_mut(0).assign_move(t_2);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(func_call.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 170);
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(results.index_mut(0).release_ref()).0), unique_ptr<Ref, destroyer>, c"nullptr", c"results[0].release_ref()", c"../../test/wasm-api-tests/hostref.cc", 171);
        {
            rt::scoped!(unique_ptr<Foreign, destroyer>, t = host1.get().copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            args.index_mut(0).assign_move(t_3);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(func_call.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 174);
        expect_true!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host1.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host1.get())",
            175
        );
        {
            rt::scoped!(unique_ptr<Foreign, destroyer>, t = host2.get().copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            args.index_mut(0).assign_move(t_3);
        }
        trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(func_call.call(args.p(), results.p())).0));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/hostref.cc", 178);
        expect_true_2!(
            rt::scoped(results.index_mut(0).release_ref()).0.same(host2.get().cast()),
            c"../../test/wasm-api-tests/hostref.cc",
            c"results[0].release_ref()->same(host2.get())",
            179
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HostRef".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/hostref.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    25,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/hostref.cc".p(), 25),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/hostref.cc".p(),
                25,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestHostRefTest>(TestFactoryImpl::<
                    WasmCapiTestHostRefTest,
                >::new_wasm_capi_test_host_ref_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestHostRefTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_HOST_REF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestHostRefTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestHostRefTest),
    pub delete: unsafe fn(*mut WasmCapiTestHostRefTest),
    pub set_up: unsafe fn(*mut WasmCapiTestHostRefTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestHostRefTest),
    pub test_body: unsafe fn(*mut WasmCapiTestHostRefTest),
    pub setup: unsafe fn(*mut WasmCapiTestHostRefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_HOST_REF_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestHostRefTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestHostRefTestVtable {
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
