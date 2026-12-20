// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/hostref.cc

use crate::lib::memory::{UniquePtrWasmCapiTestHostRefTest, allocator, make_unique, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_I32};
use crate::src::wasm::wasm_constants::EXTERNAL_TABLE;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_LOCAL_GET, EXPR_TABLE_GET, EXPR_TABLE_SET,
};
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
    Extern, Foreign, Func, FuncType, Global, Ref, Table, Trap, Val, ValKind, ValType, VecValType, destroyer, vec,
};

pub unsafe fn identity_callback(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 0));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestHostRefTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestHostRefTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut rr_reps: [ValueType; 2] = [WASM_EXTERN_REF.base.to_value_type(), WASM_EXTERN_REF.base.to_value_type()];
        let mut ri_reps: [ValueType; 2] = [WASM_EXTERN_REF.base.to_value_type(), WASM_I32.to_value_type()];
        let mut ir_reps: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_EXTERN_REF.base.to_value_type()];
        // Naming convention: result_params_sig.
        let mut r_r_sig = Signature::<ValueType>::new(1, 1, &raw mut rr_reps as *const ValueType);
        let mut v_r_sig = Signature::<ValueType>::new(0, 1, &raw mut rr_reps as *const ValueType);
        let mut r_v_sig = Signature::<ValueType>::new(1, 0, &raw mut rr_reps as *const ValueType);
        let mut v_ir_sig = Signature::<ValueType>::new(0, 2, &raw mut ir_reps as *const ValueType);
        let mut r_i_sig = Signature::<ValueType>::new(1, 1, &raw mut ri_reps as *const ValueType);
        let func_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            &raw const r_r_sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mutable = true;
        let global_index = WasmModuleBuilder::add_exported_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_EXTERN_REF.base.to_value_type(),
            mutable,
            WasmInitExpr::ref_null_const(WASM_EXTERN_REF.to_heap_type()),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"global".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        );
        let table_index = WasmModuleBuilder::add_table(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_EXTERN_REF.base.to_value_type(),
            10,
        );
        WasmModuleBuilder::add_export_import_export_kind_code(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"table".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            EXTERNAL_TABLE,
            table_index,
        );
        let mut global_set_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_GLOBAL_SET as u8, global_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"global.set".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            &raw mut global_set_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut v_r_sig,
        );
        let mut global_get_code: [u8; 2] = [EXPR_GLOBAL_GET as u8, global_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"global.get".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            &raw mut global_get_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut r_v_sig,
        );
        let mut table_set_code: [u8; 6] =
            [EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_TABLE_SET as u8, table_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"table.set".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut table_set_code as *mut u8,
            size_of::<[u8; 6]>(),
            &raw mut v_ir_sig,
        );
        let mut table_get_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_TABLE_GET as u8, table_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"table.get".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut table_get_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut r_i_sig,
        );
        let mut func_call_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, func_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"func.call".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut func_call_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut r_r_sig,
        );
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_3, VecValType);
            rt::temp!(t_4, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, VecValType);
            VecValType::make_with_args(t_3.p(), {
                *t.p() = ValType::make(ValKind::EXTERNREF);
                t.live()
            });
            FuncType::make(t_3.live(), {
                VecValType::make_with_args(t_2.p(), {
                    *t_4.p() = ValType::make(ValKind::EXTERNREF);
                    t_4.live()
                });
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, callback = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), func_type.get(), Some(identity_callback)));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, callback.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let global = WasmCapiTest::get_exported_global(this as *mut WasmCapiTest, 0);
        let table = WasmCapiTest::get_exported_table(this as *mut WasmCapiTest, 1);
        let global_set = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 2) as *const Func;
        let global_get = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 3) as *const Func;
        let table_set = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 4) as *const Func;
        let table_get = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 5) as *const Func;
        let func_call = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 6) as *const Func;
        rt::scoped!(unique_ptr<Foreign, destroyer>, host1 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest)));
        rt::scoped!(unique_ptr<Foreign, destroyer>, host2 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest)));
        Ref::set_host_info(host1.arrow() as *mut Ref, 1usize as *mut rt::c_void, None);
        Ref::set_host_info(host2.arrow() as *mut Ref, 2usize as *mut rt::c_void, None);
        // Basic checks.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Foreign::copy(host1.arrow())).0.arrow() as *const Ref,
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"host1->copy()->same(host1.get())".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Foreign::copy(host2.arrow())).0.arrow() as *const Ref,
                        host2.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"host2->copy()->same(host2.get())".as_ptr(),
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
        let mut val = rt::room!(Val);
        Val::ref_with_x(
            &raw mut val,
            &mut rt::scoped(unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(
                &mut rt::scoped(Foreign::copy(host1.arrow())).0,
            ))
            .0,
        );
        let _val = rt::guard(&raw mut val);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Ref::copy(Val::ref_(&raw const val))).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"val.ref()->copy()->same(host1.get())".as_ptr(),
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
        rt::scoped!(unique_ptr<Ref, destroyer>, ref_ = Val::release_ref(&raw mut val));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"val.ref()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Val::ref_(&raw const val),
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Ref::copy(ref_.arrow())).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref->copy()->same(host1.get())".as_ptr(),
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
        // Interact with the Global.
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut args, 2);
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_args, 0);
        let _empty_args = rt::guard(&raw mut empty_args);
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(global_get, &raw const empty_args, &raw mut results));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, unique_ptr<Foreign, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Foreign::copy(host1.get());
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                t_2.live()
            });
            let a = t_3.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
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
        {
            rt::temp!(t, unique_ptr<Foreign, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Foreign::copy(host2.get());
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                t_2.live()
            });
            let a = t_3.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host2.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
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
        {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            rt::temp!(t_2, Val);
            Val::ref_with_x(t_2.p(), {
                *t.p() = unique_ptr::<Ref, destroyer>::new();
                t.live()
            });
            let a = t_2.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        117,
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
                rt::temp!(t_2, unique_ptr<Ref, destroyer>);
                EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().release_ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    {
                        Global::get(t.p(), global);
                        *t_2.p() = Val::release_ref(t.live());
                        t_2.live()
                    },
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Global::set(
            global,
            &rt::scoped(Val::with_r(
                &mut rt::scoped(unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(
                    &mut rt::scoped(Foreign::copy(host2.arrow())).0,
                ))
                .0,
            ))
            .0,
        );
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host2.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, Val);
                    rt::temp!(t_2, unique_ptr<Ref, destroyer>);
                    Global::get(t.p(), global);
                    *t_2.p() = Val::release_ref(t.live());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Ref::same(
                            (*t_2.live()).arrow(),
                            host2.get() as *const Ref,
                        )),
                        expected_result: true,
                    }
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"global->get().release_ref()->same(host2.get())".as_ptr(),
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
        // Interact with the Table.
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 1);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        {
            rt::temp!(t, unique_ptr<Foreign, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Foreign::copy(host1.get());
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                t_2.live()
            });
            let a = t_3.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 1), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 1);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        {
            rt::temp!(t, unique_ptr<Foreign, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Foreign::copy(host2.get());
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                t_2.live()
            });
            let a = t_3.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 1), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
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
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 1);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host2.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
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
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 0);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            rt::temp!(t_2, Val);
            Val::ref_with_x(t_2.p(), {
                *t.p() = unique_ptr::<Ref, destroyer>::new();
                t.live()
            });
            let a = t_2.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 1), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(2)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 2)).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Table::set(table, 2, host1.get() as *const Ref);
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 2);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Table::get(table, 2)).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->get(2)->same(host1.get())".as_ptr(),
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
        // Interact with the Function.
        {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            rt::temp!(t_2, Val);
            Val::ref_with_x(t_2.p(), {
                *t.p() = unique_ptr::<Ref, destroyer>::new();
                t.live()
            });
            let a = t_2.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(func_call, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Ref, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, unique_ptr<Foreign, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Foreign::copy(host1.get());
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                t_2.live()
            });
            let a = t_3.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(func_call, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host1.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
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
        {
            rt::temp!(t, unique_ptr<Foreign, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Foreign::copy(host2.get());
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                t_2.live()
            });
            let a = t_3.live();
            Val::assign_move(vec::<Val>::index(&raw mut args, 0), a);
        }
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(func_call, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        rt::scoped(Val::release_ref(vec::<Val>::index(&raw mut results, 0))).0.arrow(),
                        host2.get() as *const Ref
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
                            __data: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size: 36,
                            _of: std::marker::PhantomData,
                        },
                        179,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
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
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestHostRefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HostRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                25,
            ),
            UniquePtrWasmCapiTestHostRefTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<WasmCapiTestHostRefTest>>(TestFactoryImplVtable::<
                        WasmCapiTestHostRefTest,
                    >::new_wasm_capi_test_host_ref_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestHostRefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_HOST_REF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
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
        type_info: std::ptr::null(),
        slots: WasmCapiTestHostRefTestVtable {
            destroy: WasmCapiTestHostRefTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestHostRefTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestHostRefTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
