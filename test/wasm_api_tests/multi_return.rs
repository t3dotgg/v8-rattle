// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/multi-return.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::{ValueType, kWasmI32, kWasmI64};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{kExprCallFunction, kExprLocalGet};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    make_unique_5d7e, unique_ptr_8dd1, unique_ptr_FuncType_destroyer, unique_ptr_Trap_destroyer,
};
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, GetTypeId_WasmCapiTest, SuiteApiResolver_WasmCapiTest, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::wasm_api::wasm::{
    Func, FuncType, Val, ValType, val_kind, vec_Extern_ptr, vec_Val, vec_unique_ptr_ValType_destroyer,
};

pub unsafe fn Callback(args: *const vec_Val, results: *mut vec_Val) -> unique_ptr_Trap_destroyer {
    {
        rt::temp!(t_1, Val);
        Val::copy(t_1.p(), vec_Val::op_index_const(args, 3));
        let a_2 = t_1.live();
        Val::op_assign(vec_Val::op_index(results, 0), a_2);
    }
    {
        rt::temp!(t_3, Val);
        Val::copy(t_3.p(), vec_Val::op_index_const(args, 1));
        let a_4 = t_3.live();
        Val::op_assign(vec_Val::op_index(results, 1), a_4);
    }
    {
        rt::temp!(t_5, Val);
        Val::copy(t_5.p(), vec_Val::op_index_const(args, 2));
        let a_6 = t_5.live();
        Val::op_assign(vec_Val::op_index(results, 2), a_6);
    }
    {
        rt::temp!(t_7, Val);
        Val::copy(t_7.p(), vec_Val::op_index_const(args, 0));
        let a_8 = t_7.live();
        Val::op_assign(vec_Val::op_index(results, 3), a_8);
    }
    unique_ptr_Trap_destroyer::new_destroyer_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_MultiReturn_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_MultiReturn_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_MultiReturn_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_MultiReturn_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_MultiReturn_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_MultiReturn_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_MultiReturn_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_MultiReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_MultiReturn_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_MultiReturn_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_MultiReturn_Test_vtable {
            destroy: WasmCapiTest_MultiReturn_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_MultiReturn_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_MultiReturn_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_MultiReturn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut reps: [ValueType; 8] = [
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI32.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmI64.to_ValueType(),
            kWasmI32.to_ValueType(),
        ];
        let mut sig = FunctionSig::new(4, 4, &raw mut reps as *const ValueType);
        let func_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            string_view { __data_: c"f".as_ptr(), __size_: 1 },
            &raw const sig,
            string_view::__Cr_new_41bb1(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut code: [u8; 10] = [
            kExprLocalGet as u8,
            0,
            kExprLocalGet as u8,
            2,
            kExprLocalGet as u8,
            1,
            kExprLocalGet as u8,
            3,
            kExprCallFunction as u8,
            func_index as u8,
        ];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            string_view { __data_: c"g".as_ptr(), __size_: 1 },
            &raw mut code as *mut u8,
            size_of::<[u8; 10]>(),
            &raw mut sig,
        );
        let mut types = rt::room!(vec_unique_ptr_ValType_destroyer);
        vec_unique_ptr_ValType_destroyer::make_7649(
            &raw mut types,
            &mut rt::scoped(ValType::make(val_kind::I32)).0,
            &mut rt::scoped(ValType::make(val_kind::I64)).0,
            &mut rt::scoped(ValType::make(val_kind::I64)).0,
            &mut rt::scoped(ValType::make(val_kind::I32)).0,
        );
        let _types = rt::guard(&raw mut types);
        let mut func_type: unique_ptr_FuncType_destroyer = {
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::deep_copy(t_1.p(), &raw const types);
            FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::deep_copy(t_2.p(), &raw const types);
                t_2.live()
            })
        };
        let _func_type = rt::guard(&raw mut func_type);
        let mut callback = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), func_type.get(), Some(Callback));
        let _callback = rt::guard(&raw mut callback);
        let mut imports = rt::room!(vec_Extern_ptr);
        vec_Extern_ptr::make_Func_ptr(&raw mut imports, callback.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let run_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0);
        let mut args = rt::room!(vec_Val);
        {
            rt::temp!(t_3, Val);
            rt::temp!(t_4, Val);
            rt::temp!(t_5, Val);
            rt::temp!(t_6, Val);
            Val::i32_(t_3.p(), 1);
            vec_Val::make_Val_Val_Val_Val(
                &raw mut args,
                t_3.live(),
                {
                    Val::i64__isize(t_4.p(), 2);
                    t_4.live()
                },
                {
                    Val::i64__isize(t_5.p(), 3);
                    t_5.live()
                },
                {
                    Val::i32_(t_6.p(), 4);
                    t_6.live()
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec_Val);
        vec_Val::make_uninitialized(&raw mut results, 4);
        let _results = rt::guard(&raw mut results);
        let mut trap = Func::call(run_func, &raw const args, &raw mut results);
        let _trap = rt::guard(&raw mut trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_mutrtcvoid_354b(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &4,
                &Val::i32__const(vec_Val::op_index(&raw mut results, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"results[1].i64()".as_ptr(),
                &3,
                &Val::i64_(vec_Val::op_index(&raw mut results, 1)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"results[2].i64()".as_ptr(),
                &2,
                &Val::i64_(vec_Val::op_index(&raw mut results, 2)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"results[3].i32()".as_ptr(),
                &1,
                &Val::i32__const(vec_Val::op_index(&raw mut results, 3)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_MultiReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_MultiReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_MultiReturn_Test_test_info_() {
    *WasmCapiTest_MultiReturn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8dd1);
        string::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultiReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver_WasmCapiTest::GetSetUpCaseOrSuite(
                c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver_WasmCapiTest::GetTearDownCaseOrSuite(
                c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                26,
            ),
            unique_ptr_8dd1::release({
                *t_4.p() = make_unique_5d7e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_MultiReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
