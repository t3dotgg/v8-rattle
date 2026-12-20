// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/traps.cc

use crate::imports::strncmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_c525};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::value_type::{ValueType, ValueTypeBase, kWasmI32, kWasmI32_};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{
    kExprCallFunction, kExprCatchAll, kExprEnd, kExprI32Const, kExprTry, kExprUnreachable,
};
use crate::src::wasm::wasm_result::Result_;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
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
use crate::third_party::wasm_api::wasm::{
    Extern, Frame, Func, FuncType, Ref, Store, Trap, Val, ValType, destroyer, val_kind, vec,
    vec_unique_ptr_Frame_destroyer, vec_unique_ptr_ValType_destroyer,
};

pub unsafe fn FailCallback(
    env: *mut rt::c_void,
    arg: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    let store = env as *mut Store;
    let mut message = rt::room!(vec<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"callback abort".as_ptr(), rt::zeroed!(allocator<i8>));
        vec::<i8>::make_string(&raw mut message, t_1.live());
    }
    let _message = rt::guard(&raw mut message);
    Trap::make(store, &raw const message)
}

pub unsafe fn ExpectMessage(expected: *const i8, message: *const vec<i8>) {
    let len: usize = rt::strlen(expected);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"len".as_ptr(),
            c"message.size()".as_ptr(),
            &raw const len,
            &vec::<i8>::size(message),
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
                    c"../../test/wasm-api-tests/traps.cc".as_ptr(),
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
            c"strncmp(expected, message.get(), len)".as_ptr(),
            &0,
            &strncmp(expected, vec::<i8>::get_const(message), len),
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
                    c"../../test/wasm-api-tests/traps.cc".as_ptr(),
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
pub struct WasmCapiTest_Traps_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Traps_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Traps_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Traps_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Traps_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Traps_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Traps_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Traps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Traps_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Traps_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Traps_Test_vtable {
            destroy: WasmCapiTest_Traps_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Traps_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Traps_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Traps_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut i32_type: [ValueType; 1] = [kWasmI32.to_ValueType()];
        let mut sig = Signature::<ValueType>::new(1, 0, &raw mut i32_type as *const ValueType);
        let callback_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"callback".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw const sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut code: [u8; 2] = [kExprCallFunction as u8, callback_index as u8];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"callback".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig,
        );
        let mut code2: [u8; 2] = [kExprCallFunction as u8, 3];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"unreachable".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut code2 as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig,
        );
        // The first constant is a 4-byte dummy so that the {unreachable} trap
        // has a more interesting offset. This is called by code2.
        let mut code3: [u8; 7] = [
            kExprI32Const as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 14) & ((1 << 7) - 1)) as u8,
            kExprUnreachable as u8,
            kExprI32Const as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ];
        WasmCapiTest::AddFunction(
            this as *mut WasmCapiTest,
            &raw mut code3 as *mut u8,
            size_of::<[u8; 7]>(),
            &raw mut sig,
        );
        // Check that traps returned from a C callback are uncatchable in Wasm.
        let mut code4: [u8; 12] = [
            kExprTry as u8,
            ValueTypeBase::value_type_code(kWasmI32_.p() as *const ValueTypeBase),
            kExprCallFunction as u8,
            callback_index as u8,
            kExprCatchAll as u8,
            kExprI32Const as u8,
            (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprEnd as u8,
        ];
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"uncatchable".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut code4 as *mut u8,
            size_of::<[u8; 12]>(),
            &raw mut sig,
        );
        let mut func_type: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_1, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_3, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_2, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::wasm_make_096d5(t_1.p());
            FuncType::make(t_1.live(), {
                vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_2.p(), {
                    *t_3.p() = ValType::make(val_kind::I32);
                    t_3.live()
                });
                t_2.live()
            })
        };
        let _func_type = rt::guard(&raw mut func_type);
        let mut cpp_callback = Func::make_void_ptr(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            func_type.get(),
            Some(FailCallback),
            WasmCapiTest::store(this as *mut WasmCapiTest) as *mut rt::c_void,
            None,
        );
        let _cpp_callback = rt::guard(&raw mut cpp_callback);
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut imports, cpp_callback.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::Instantiate(this as *mut WasmCapiTest, &raw mut imports);
        // Use internal machinery to parse the module to find the function offsets.
        // This makes the test more robust than hardcoding them.
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::local!(result, Result_<shared_ptr<WasmModule>>);
        DecodeWasmModule(
            result,
            WasmEnabledFeatures::All(),
            WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
            false,
            &raw mut unused_detected_features,
        );
        let _result = rt::guard(result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(result)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        let func1 = vector_WasmFunction::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(result)).op_arrow()).functions,
            1,
        ) as *const WasmFunction;
        let func2 = vector_WasmFunction::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(result)).op_arrow()).functions,
            2,
        ) as *const WasmFunction;
        let func3 = vector_WasmFunction::op_index(
            &raw mut (*(*Result_::<shared_ptr<WasmModule>>::value_const(result)).op_arrow()).functions,
            3,
        ) as *const WasmFunction;
        let func1_offset = (*func1).code.offset();
        let func2_offset = (*func2).code.offset();
        let func3_offset = (*func3).code.offset();
        let cpp_trapping_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 0);
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        let mut cpp_trap: __Cr_unique_ptr_3dab3<Trap, destroyer> = {
            rt::temp!(t_8, vec<Val>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(t_8.p(), 0);
            Func::call(cpp_trapping_func, t_8.live(), &raw mut empty_rets)
        };
        let _cpp_trap = rt::guard(&raw mut cpp_trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"cpp_trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &cpp_trap.get(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            rt::temp!(t_12, vec<i8>);
            ExpectMessage(c"Uncaught Error: callback abort".as_ptr(), {
                Trap::message(t_12.p(), cpp_trap.op_arrow());
                t_12.live()
            });
        }
        let mut frame = Trap::origin(cpp_trap.op_arrow());
        let _frame = rt::guard(&raw mut frame);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    Frame::instance(frame.op_arrow()) as *const Ref,
                    WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &1,
                &Frame::func_index(frame.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &1,
                &Frame::func_offset(frame.op_arrow()),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"func1_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func1_offset as usize).wrapping_add(Frame::func_offset(frame.op_arrow())),
                &Frame::module_offset(frame.op_arrow()),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        rt::local!(trace, vec_unique_ptr_Frame_destroyer);
        Trap::trace(trace, cpp_trap.op_arrow());
        let _trace = rt::guard(trace);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"trace.size()".as_ptr(),
                &1,
                &vec_unique_ptr_Frame_destroyer::size(trace),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Frame, destroyer>::reset_Frame_ptr(
            &raw mut frame,
            __Cr_unique_ptr_3dab3::<Frame, destroyer>::release(
                vec_unique_ptr_Frame_destroyer::wasm_op_index_usize_9cb95(trace, 0),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    Frame::instance(frame.op_arrow()) as *const Ref,
                    WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &1,
                &Frame::func_index(frame.op_arrow()),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &1,
                &Frame::func_offset(frame.op_arrow()),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"func1_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func1_offset as usize).wrapping_add(Frame::func_offset(frame.op_arrow())),
                &Frame::module_offset(frame.op_arrow()),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        let wasm_trapping_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 1);
        let mut wasm_trap: __Cr_unique_ptr_3dab3<Trap, destroyer> = {
            rt::temp!(t_42, vec<Val>);
            vec::<Val>::wasm_make_uninitialized_usize_b94ff(t_42.p(), 0);
            Func::call(wasm_trapping_func, t_42.live(), &raw mut empty_rets)
        };
        let _wasm_trap = rt::guard(&raw mut wasm_trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wasm_trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &wasm_trap.get(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            rt::temp!(t_46, vec<i8>);
            ExpectMessage(c"Uncaught RuntimeError: unreachable".as_ptr(), {
                Trap::message(t_46.p(), wasm_trap.op_arrow());
                t_46.live()
            });
        }
        __Cr_unique_ptr_3dab3::<Frame, destroyer>::op_assign_unique_ptr_Frame_destroyer_ref(
            &raw mut frame,
            &mut rt::scoped(Trap::origin(wasm_trap.op_arrow())).0,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    Frame::instance(frame.op_arrow()) as *const Ref,
                    WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &3,
                &Frame::func_index(frame.op_arrow()),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &5,
                &Frame::func_offset(frame.op_arrow()),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"func3_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func3_offset as usize).wrapping_add(Frame::func_offset(frame.op_arrow())),
                &Frame::module_offset(frame.op_arrow()),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            rt::temp!(t_60, vec_unique_ptr_Frame_destroyer);
            Trap::trace(t_60.p(), wasm_trap.op_arrow());
            vec_unique_ptr_Frame_destroyer::op_assign(trace, t_60.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"trace.size()".as_ptr(),
                &2,
                &vec_unique_ptr_Frame_destroyer::size(trace),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Frame, destroyer>::reset_Frame_ptr(
            &raw mut frame,
            __Cr_unique_ptr_3dab3::<Frame, destroyer>::release(
                vec_unique_ptr_Frame_destroyer::wasm_op_index_usize_9cb95(trace, 0),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    Frame::instance(frame.op_arrow()) as *const Ref,
                    WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_67.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_67.live()
                        }),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &3,
                &Frame::func_index(frame.op_arrow()),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &5,
                &Frame::func_offset(frame.op_arrow()),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"func3_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func3_offset as usize).wrapping_add(Frame::func_offset(frame.op_arrow())),
                &Frame::module_offset(frame.op_arrow()),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        __Cr_unique_ptr_3dab3::<Frame, destroyer>::reset_Frame_ptr(
            &raw mut frame,
            __Cr_unique_ptr_3dab3::<Frame, destroyer>::release(
                vec_unique_ptr_Frame_destroyer::wasm_op_index_usize_9cb95(trace, 1),
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Ref::same(
                    Frame::instance(frame.op_arrow()) as *const Ref,
                    WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size_: 34,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &2,
                &Frame::func_index(frame.op_arrow()),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &1,
                &Frame::func_offset(frame.op_arrow()),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_84, Message);
                    rt::temp!(t_86, AssertHelper);
                    Message::ctor(t_84.p());
                    let a_85 = t_84.live() as *const Message;
                    AssertHelper::ctor(
                        t_86.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_86.live(), a_85);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"func2_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func2_offset as usize).wrapping_add(Frame::func_offset(frame.op_arrow())),
                &Frame::module_offset(frame.op_arrow()),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        let wasm_uncatchable_func = WasmCapiTest::GetExportedFunction(this as *mut WasmCapiTest, 2);
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut args, 0);
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>); // Sentinel value.
        vec::<Val>::make_Val(&raw mut results, &mut rt::scoped(Val::new_f64(3.14)).0);
        let _results = rt::guard(&raw mut results);
        let mut uncatchable_trap = Func::call(wasm_uncatchable_func, &raw const args, &raw mut results);
        let _uncatchable_trap = rt::guard(&raw mut uncatchable_trap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"uncatchable_trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &uncatchable_trap.get(),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"::wasm::ValKind::F64".as_ptr(),
                c"results[0].kind()".as_ptr(),
                &val_kind::F64,
                &Val::kind(vec::<Val>::wasm_op_index_usize_9cb95(&raw mut results, 0)),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Traps_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Traps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Traps_Test_test_info_() {
    *WasmCapiTest_Traps_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c525);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Traps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/traps.cc".as_ptr(),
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
                c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                36,
            ),
            unique_ptr_c525::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Traps_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Traps_Test,
                >::internal_new_59035(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Traps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
