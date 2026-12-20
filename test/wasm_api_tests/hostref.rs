// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/hostref.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, __Cr_unique_ptr_9213_b9213, make_unique_T_712};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, kWasmExternRef, kWasmI32};
use crate::src::wasm::wasm_constants::kExternalTable;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprGlobalGet, kExprGlobalSet, kExprLocalGet, kExprTableGet, kExprTableSet,
};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
    Extern, Foreign, Func, FuncType, Global, Ref, Table, Trap, Val, ValType, destroyer, val_kind, vec,
    vec_unique_ptr_ValType_destroyer,
};

pub unsafe fn IdentityCallback(
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    {
        rt::temp!(t_1, Val);
        Val::copy(t_1.p(), vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
        let a_2 = t_1.live();
        Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(results, 0), a_2);
    }
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_HostRef_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_HostRef_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_HostRef_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_HostRef_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_HostRef_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_HostRef_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_HostRef_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_HostRef_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_HostRef_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_HostRef_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_HostRef_Test_vtable {
            destroy: WasmCapiTest_HostRef_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_HostRef_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_HostRef_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_HostRef_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut rr_reps: [ValueType; 2] = [kWasmExternRef.base.to_ValueType(), kWasmExternRef.base.to_ValueType()];
        let mut ri_reps: [ValueType; 2] = [kWasmExternRef.base.to_ValueType(), kWasmI32.to_ValueType()];
        let mut ir_reps: [ValueType; 2] = [kWasmI32.to_ValueType(), kWasmExternRef.base.to_ValueType()];
        // Naming convention: result_params_sig.
        let mut r_r_sig = Signature::<ValueType>::new(1, 1, &raw mut rr_reps as *const ValueType);
        let mut v_r_sig = Signature::<ValueType>::new(0, 1, &raw mut rr_reps as *const ValueType);
        let mut r_v_sig = Signature::<ValueType>::new(1, 0, &raw mut rr_reps as *const ValueType);
        let mut v_ir_sig = Signature::<ValueType>::new(0, 2, &raw mut ir_reps as *const ValueType);
        let mut r_i_sig = Signature::<ValueType>::new(1, 1, &raw mut ri_reps as *const ValueType);
        let func_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            &raw const r_r_sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let kMutable = true;
        let global_index = WasmModuleBuilder::AddExportedGlobal(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmExternRef.base.to_ValueType(),
            kMutable,
            WasmInitExpr::RefNullConst(kWasmExternRef.to_HeapType()),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"global".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        );
        let table_index = WasmModuleBuilder::AddTable(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            kWasmExternRef.base.to_ValueType(),
            10,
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
        let mut global_set_code: [u8; 4] = [kExprLocalGet as u8, 0, kExprGlobalSet as u8, global_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"global.set".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            &raw mut global_set_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut v_r_sig,
        );
        let mut global_get_code: [u8; 2] = [kExprGlobalGet as u8, global_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"global.get".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            &raw mut global_get_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut r_v_sig,
        );
        let mut table_set_code: [u8; 6] =
            [kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprTableSet as u8, table_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"table.set".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut table_set_code as *mut u8,
            size_of::<[u8; 6]>(),
            &raw mut v_ir_sig,
        );
        let mut table_get_code: [u8; 4] = [kExprLocalGet as u8, 0, kExprTableGet as u8, table_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"table.get".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut table_get_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut r_i_sig,
        );
        let mut func_call_code: [u8; 4] = [kExprLocalGet as u8, 0, kExprCallFunction as u8, func_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"func.call".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut func_call_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut r_r_sig,
        );
        let mut func_type: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_4, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_1.p(), {
                *t_3.p() = ValType::make(val_kind::EXTERNREF);
                t_3.live()
            });
            FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_2.p(), {
                    *t_4.p() = ValType::make(val_kind::EXTERNREF);
                    t_4.live()
                });
                t_2.live()
            })
        };
        let _func_type = rt::guard(&raw mut func_type);
        let mut callback =
            Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), func_type.get(), Some(IdentityCallback));
        let _callback = rt::guard(&raw mut callback);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut imports, callback.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let global = WasmCapiTest::GetExportedGlobal(this as *mut WasmCapiTest, 0);
        let table = WasmCapiTest::GetExportedTable(this as *mut WasmCapiTest, 1);
        let global_set = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 2) as *const Func;
        let global_get = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 3) as *const Func;
        let table_set = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 4) as *const Func;
        let table_get = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 5) as *const Func;
        let func_call = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 6) as *const Func;
        let mut host1 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest));
        let _host1 = rt::guard(&raw mut host1);
        let mut host2 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest));
        let _host2 = rt::guard(&raw mut host2);
        Ref::set_host_info(host1.op_arrow() as *mut Ref, 1usize as *mut rt::c_void, None);
        Ref::set_host_info(host2.op_arrow() as *mut Ref, 2usize as *mut rt::c_void, None);
        // Basic checks.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Foreign::copy(host1.op_arrow())).0.op_arrow() as *const Ref,
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"host1->copy()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Foreign::copy(host2.op_arrow())).0.op_arrow() as *const Ref,
                    host2.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"host2->copy()->same(host2.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let mut val = rt::room!(Val);
        Val::ref__unique_ptr_Ref_destroyer_ref(
            &raw mut val,
            &mut rt::scoped(__Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(
                &mut rt::scoped(Foreign::copy(host1.op_arrow())).0,
            ))
            .0,
        );
        let _val = rt::guard(&raw mut val);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Ref::copy(Val::ref_(&raw const val))).0.op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"val.ref()->copy()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut ref_ = Val::release_ref(&raw mut val);
        let _ref = rt::guard(&raw mut ref_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"val.ref()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Val::ref_(&raw const val),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Ref::copy(ref_.op_arrow())).0.op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref->copy()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        // Interact with the Global.
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut args, 2);
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_args, 0);
        let _empty_args = rt::guard(&raw mut empty_args);
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        let mut trap = Func::call(global_get, &raw const empty_args, &raw mut results);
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
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0))).0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            rt::temp!(t_32, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
            rt::temp!(t_33, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_30, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_30.p(), {
                *t_32.p() = Foreign::copy(host1.get());
                *t_33.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_32.live());
                t_33.live()
            });
            let a_31 = t_30.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_31);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_43, basic_string<i8>);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_43.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_43.live()
                        }),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            rt::temp!(t_46, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
            rt::temp!(t_47, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_44, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_44.p(), {
                *t_46.p() = Foreign::copy(host2.get());
                *t_47.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_46.live());
                t_47.live()
            });
            let a_45 = t_44.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_45);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host2.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            rt::temp!(t_60, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_58, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_58.p(), {
                *t_60.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
                t_60.live()
            });
            let a_59 = t_58.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_59);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0))).0,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_70, Val);
                rt::temp!(t_71, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().release_ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    {
                        Global::get(t_70.p(), global);
                        *t_71.p() = Val::release_ref(t_70.live());
                        t_71.live()
                    },
                );
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor(
                        t_74.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
            }
        }
        Global::set(
            global,
            &rt::scoped(Val::new_unique_ptr_Ref_destroyer_ref(
                &mut rt::scoped(__Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(
                    &mut rt::scoped(Foreign::copy(host2.op_arrow())).0,
                ))
                .0,
            ))
            .0,
        );
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(global_get, &raw const empty_args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host2.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_82, Val);
                rt::temp!(t_83, __Cr_unique_ptr_3dab3<Ref, destroyer>);
                Global::get(t_82.p(), global);
                *t_83.p() = Val::release_ref(t_82.live());
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Ref::same(
                        (*t_83.live()).op_arrow(),
                        host2.get() as *const Ref,
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_84, Message);
                    rt::temp!(t_87, basic_string<i8>);
                    rt::temp!(t_86, AssertHelper);
                    Message::ctor(t_84.p());
                    let a_85 = t_84.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_86.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_87.p(),
                                &raw const gtest_are_.assertion_result,
                                c"global->get().release_ref()->same(host2.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_87.live()
                        }),
                    );
                    AssertHelper::op_assign(t_86.live(), a_85);
                }
            }
        }
        // Interact with the Table.
        {
            rt::temp!(t_88, Val);
            Val::i32_(t_88.p(), 0);
            let a_89 = t_88.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_89);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0))).0,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            rt::temp!(t_96, Val);
            Val::i32_(t_96.p(), 1);
            let a_97 = t_96.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_97);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0))).0,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            rt::temp!(t_104, Val);
            Val::i32_(t_104.p(), 0);
            let a_105 = t_104.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_105);
        }
        {
            rt::temp!(t_108, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
            rt::temp!(t_109, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_106, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_106.p(), {
                *t_108.p() = Foreign::copy(host1.get());
                *t_109.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_108.live());
                t_109.live()
            });
            let a_107 = t_106.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 1), a_107);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            rt::temp!(t_113, Val);
            Val::i32_(t_113.p(), 1);
            let a_114 = t_113.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_114);
        }
        {
            rt::temp!(t_117, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
            rt::temp!(t_118, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_115, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_115.p(), {
                *t_117.p() = Foreign::copy(host2.get());
                *t_118.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_117.live());
                t_118.live()
            });
            let a_116 = t_115.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 1), a_116);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_119, Message);
                    rt::temp!(t_121, AssertHelper);
                    Message::ctor(t_119.p());
                    let a_120 = t_119.live() as *const Message;
                    AssertHelper::ctor(
                        t_121.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_121.live(), a_120);
                }
            }
        }
        {
            rt::temp!(t_122, Val);
            Val::i32_(t_122.p(), 0);
            let a_123 = t_122.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_123);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_130, basic_string<i8>);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_130.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_130.live()
                        }),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        {
            rt::temp!(t_131, Val);
            Val::i32_(t_131.p(), 1);
            let a_132 = t_131.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_132);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host2.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_139, basic_string<i8>);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_139.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_139.live()
                        }),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
        {
            rt::temp!(t_140, Val);
            Val::i32_(t_140.p(), 0);
            let a_141 = t_140.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_141);
        }
        {
            rt::temp!(t_144, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_142, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_142.p(), {
                *t_144.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
                t_144.live()
            });
            let a_143 = t_142.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 1), a_143);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_set, &raw const args, &raw mut empty_rets)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0))).0,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_151, Message);
                    rt::temp!(t_153, AssertHelper);
                    Message::ctor(t_151.p());
                    let a_152 = t_151.live() as *const Message;
                    AssertHelper::ctor(
                        t_153.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_153.live(), a_152);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"table->get(2)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Table::get(table, 2)).0,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        Table::set(table, 2, host1.get() as *const Ref);
        {
            rt::temp!(t_157, Val);
            Val::i32_(t_157.p(), 2);
            let a_158 = t_157.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_158);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(table_get, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_159, Message);
                    rt::temp!(t_161, AssertHelper);
                    Message::ctor(t_159.p());
                    let a_160 = t_159.live() as *const Message;
                    AssertHelper::ctor(
                        t_161.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_161.live(), a_160);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_162, Message);
                    rt::temp!(t_165, basic_string<i8>);
                    rt::temp!(t_164, AssertHelper);
                    Message::ctor(t_162.p());
                    let a_163 = t_162.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_164.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_165.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_165.live()
                        }),
                    );
                    AssertHelper::op_assign(t_164.live(), a_163);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Table::get(table, 2)).0.op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_166, Message);
                    rt::temp!(t_169, basic_string<i8>);
                    rt::temp!(t_168, AssertHelper);
                    Message::ctor(t_166.p());
                    let a_167 = t_166.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_169.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table->get(2)->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_169.live()
                        }),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        // Interact with the Function.
        {
            rt::temp!(t_172, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_170, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_170.p(), {
                *t_172.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::new_157();
                t_172.live()
            });
            let a_171 = t_170.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_171);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(func_call, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].release_ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0))).0,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_176, Message);
                    rt::temp!(t_178, AssertHelper);
                    Message::ctor(t_176.p());
                    let a_177 = t_176.live() as *const Message;
                    AssertHelper::ctor(
                        t_178.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_178.live(), a_177);
                }
            }
        }
        {
            rt::temp!(t_181, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
            rt::temp!(t_182, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_179, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_179.p(), {
                *t_181.p() = Foreign::copy(host1.get());
                *t_182.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_181.live());
                t_182.live()
            });
            let a_180 = t_179.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_180);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(func_call, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_183, Message);
                    rt::temp!(t_185, AssertHelper);
                    Message::ctor(t_183.p());
                    let a_184 = t_183.live() as *const Message;
                    AssertHelper::ctor(
                        t_185.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_185.live(), a_184);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host1.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_186, Message);
                    rt::temp!(t_189, basic_string<i8>);
                    rt::temp!(t_188, AssertHelper);
                    Message::ctor(t_186.p());
                    let a_187 = t_186.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_188.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_189.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host1.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_189.live()
                        }),
                    );
                    AssertHelper::op_assign(t_188.live(), a_187);
                }
            }
        }
        {
            rt::temp!(t_192, __Cr_unique_ptr_3dab3<Foreign, destroyer>);
            rt::temp!(t_193, __Cr_unique_ptr_3dab3<Ref, destroyer>);
            rt::temp!(t_190, Val);
            Val::ref__unique_ptr_Ref_destroyer_ref(t_190.p(), {
                *t_192.p() = Foreign::copy(host2.get());
                *t_193.p() = __Cr_unique_ptr_3dab3::<Ref, destroyer>::__Cr_new_T_192_d4ff1::<Foreign>(t_192.live());
                t_193.live()
            });
            let a_191 = t_190.live();
            Val::op_assign(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut args, 0), a_191);
        }
        __Cr_unique_ptr_3dab3::<Trap, destroyer>::op_assign_unique_ptr_Trap_destroyer_ref(
            &raw mut trap,
            &mut rt::scoped(Func::call(func_call, &raw const args, &raw mut results)).0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_194, Message);
                    rt::temp!(t_196, AssertHelper);
                    Message::ctor(t_194.p());
                    let a_195 = t_194.live() as *const Message;
                    AssertHelper::ctor(
                        t_196.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_196.live(), a_195);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    rt::scoped(Val::release_ref(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)))
                        .0
                        .op_arrow(),
                    host2.get() as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_197, Message);
                    rt::temp!(t_200, basic_string<i8>);
                    rt::temp!(t_199, AssertHelper);
                    Message::ctor(t_197.p());
                    let a_198 = t_197.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_199.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                            __size_: 36,
                            _of: std::marker::PhantomData,
                        },
                        179,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_200.p(),
                                &raw const gtest_are_.assertion_result,
                                c"results[0].release_ref()->same(host2.get())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_200.live()
                        }),
                    );
                    AssertHelper::op_assign(t_199.live(), a_198);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_HostRef_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_HostRef_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_HostRef_Test_test_info_() {
    *WasmCapiTest_HostRef_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9213_b9213);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HostRef".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/hostref.cc".as_ptr(),
                25,
            ),
            __Cr_unique_ptr_9213_b9213::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_HostRef_Test>>(TestFactoryImpl::<
                    WasmCapiTest_HostRef_Test,
                >::internal_new_738e3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_HostRef_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
