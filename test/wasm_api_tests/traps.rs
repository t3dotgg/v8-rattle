// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/traps.cc

use crate::imports::strncmp;
use crate::lib::memory::{UniquePtrWasmCapiTestTrapsTest, allocator, make_unique, shared_ptr, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorWasmFunction;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::value_type::{ValueType, ValueTypeBase, WASM_I32, WASM_I32_STATIC};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CATCH_ALL, EXPR_END, EXPR_I32_CONST, EXPR_TRY, EXPR_UNREACHABLE,
};
use crate::src::wasm::wasm_result::Result;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_4,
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
    Extern, Frame, Func, FuncType, Ref, Store, Trap, Val, ValKind, ValType, VecFrame, VecValType, destroyer, vec,
};

pub unsafe fn fail_callback(
    env: *mut rt::c_void,
    arg: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    let store = env as *mut Store;
    let mut message = rt::room!(vec<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"callback abort".as_ptr(), rt::zeroed!(allocator<i8>));
        vec::<i8>::make_with_s(&raw mut message, t.live());
    }
    let _message = rt::guard(&raw mut message);
    Trap::make(store, &raw const message)
}

pub unsafe fn expect_message(expected: *const i8, message: *const vec<i8>) {
    let len: usize = rt::strlen(expected);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"len".as_ptr(),
            c"message.size()".as_ptr(),
            &raw const len,
            &vec::<i8>::size(message),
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
                    c"../../test/wasm-api-tests/traps.cc".as_ptr(),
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
            c"strncmp(expected, message.get(), len)".as_ptr(),
            &0,
            &strncmp(expected, vec::<i8>::get(message), len),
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
                    c"../../test/wasm-api-tests/traps.cc".as_ptr(),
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
pub struct WasmCapiTestTrapsTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestTrapsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i32_type: [ValueType; 1] = [WASM_I32.to_value_type()];
        let mut sig = Signature::<ValueType>::new(1, 0, &raw mut i32_type as *const ValueType);
        let callback_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"callback".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw const sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 2] = [EXPR_CALL_FUNCTION as u8, callback_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"callback".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig,
        );
        let mut code2: [u8; 2] = [EXPR_CALL_FUNCTION as u8, 3];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"unreachable".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut code2 as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig,
        );
        // The first constant is a 4-byte dummy so that the {unreachable} trap
        // has a more interesting offset. This is called by code2.
        let mut code3: [u8; 7] = [
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 14) & ((1 << 7) - 1)) as u8,
            EXPR_UNREACHABLE as u8,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
        ];
        WasmCapiTest::add_function(
            this as *mut WasmCapiTest,
            &raw mut code3 as *mut u8,
            size_of::<[u8; 7]>(),
            &raw mut sig,
        );
        // Check that traps returned from a C callback are uncatchable in Wasm.
        let mut code4: [u8; 12] = [
            EXPR_TRY as u8,
            ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
            EXPR_CALL_FUNCTION as u8,
            callback_index as u8,
            EXPR_CATCH_ALL as u8,
            EXPR_I32_CONST as u8,
            (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_END as u8,
        ];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"uncatchable".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut code4 as *mut u8,
            size_of::<[u8; 12]>(),
            &raw mut sig,
        );
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::temp!(t, VecValType);
            rt::temp!(t_3, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, VecValType);
            VecValType::make(t.p());
            FuncType::make(t.live(), {
                VecValType::make_with_args(t_2.p(), {
                    *t_3.p() = ValType::make(ValKind::I32);
                    t_3.live()
                });
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, cpp_callback = Func::make_with_env(WasmCapiTest::store(this as *mut WasmCapiTest), func_type.get(), Some(fail_callback), WasmCapiTest::store(this as *mut WasmCapiTest) as *mut rt::c_void, None));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, cpp_callback.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        // Use internal machinery to parse the module to find the function offsets.
        // This makes the test more robust than hardcoding them.
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::all(),
                WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
                false,
                &raw mut unused_detected_features
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(result)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size: 34,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let func1 = VectorWasmFunction::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(result)).arrow()).functions,
            1,
        ) as *const WasmFunction;
        let func2 = VectorWasmFunction::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(result)).arrow()).functions,
            2,
        ) as *const WasmFunction;
        let func3 = VectorWasmFunction::index(
            &raw mut (*(*Result::<shared_ptr<WasmModule>>::value(result)).arrow()).functions,
            3,
        ) as *const WasmFunction;
        let func1_offset = (*func1).code.offset();
        let func2_offset = (*func2).code.offset();
        let func3_offset = (*func3).code.offset();
        let cpp_trapping_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0);
        let mut empty_rets = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut empty_rets, 0);
        let _empty_rets = rt::guard(&raw mut empty_rets);
        rt::scoped!(unique_ptr<Trap, destroyer>, cpp_trap = {
            rt::temp!(t, vec<Val>);
            vec::<Val>::make_uninitialized(t.p(), 0);
            Func::call(cpp_trapping_func, t.live(), &raw mut empty_rets)
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"cpp_trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &cpp_trap.get(),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, vec<i8>);
            expect_message(c"Uncaught Error: callback abort".as_ptr(), {
                Trap::message(t.p(), cpp_trap.arrow());
                t.live()
            });
        }
        rt::scoped!(unique_ptr<Frame, destroyer>, frame = Trap::origin(cpp_trap.arrow()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        Frame::instance(frame.arrow()) as *const Ref,
                        WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref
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
                            __data: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size: 34,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &1,
                &Frame::func_index(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        86,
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
                c"1u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &1,
                &Frame::func_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"func1_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func1_offset as usize).wrapping_add(Frame::func_offset(frame.arrow())),
                &Frame::module_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(VecFrame, trace = Trap::trace(cpp_trap.arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"trace.size()".as_ptr(),
                &1,
                &VecFrame::size(trace),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Frame, destroyer>::reset_ptr_7(
            &raw mut frame,
            unique_ptr::<Frame, destroyer>::release(VecFrame::index(trace, 0)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        Frame::instance(frame.arrow()) as *const Ref,
                        WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref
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
                            __data: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size: 34,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &1,
                &Frame::func_index(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        93,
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
                c"1u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &1,
                &Frame::func_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"func1_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func1_offset as usize).wrapping_add(Frame::func_offset(frame.arrow())),
                &Frame::module_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let wasm_trapping_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 1);
        rt::scoped!(unique_ptr<Trap, destroyer>, wasm_trap = {
            rt::temp!(t, vec<Val>);
            vec::<Val>::make_uninitialized(t.p(), 0);
            Func::call(wasm_trapping_func, t.live(), &raw mut empty_rets)
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"wasm_trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &wasm_trap.get(),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, vec<i8>);
            expect_message(c"Uncaught RuntimeError: unreachable".as_ptr(), {
                Trap::message(t.p(), wasm_trap.arrow());
                t.live()
            });
        }
        unique_ptr::<Frame, destroyer>::assign_move::<(), ()>(
            &raw mut frame,
            &mut rt::scoped(Trap::origin(wasm_trap.arrow())).0,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        Frame::instance(frame.arrow()) as *const Ref,
                        WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref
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
                            __data: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size: 34,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &3,
                &Frame::func_index(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        104,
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
                c"5u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &5,
                &Frame::func_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"func3_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func3_offset as usize).wrapping_add(Frame::func_offset(frame.arrow())),
                &Frame::module_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, VecFrame);
            Trap::trace(t.p(), wasm_trap.arrow());
            VecFrame::assign_move(trace, t.live());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"trace.size()".as_ptr(),
                &2,
                &VecFrame::size(trace),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Frame, destroyer>::reset_ptr_7(
            &raw mut frame,
            unique_ptr::<Frame, destroyer>::release(VecFrame::index(trace, 0)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        Frame::instance(frame.arrow()) as *const Ref,
                        WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref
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
                            __data: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size: 34,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &3,
                &Frame::func_index(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        112,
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
                c"5u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &5,
                &Frame::func_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"func3_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func3_offset as usize).wrapping_add(Frame::func_offset(frame.arrow())),
                &Frame::module_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        unique_ptr::<Frame, destroyer>::reset_ptr_7(
            &raw mut frame,
            unique_ptr::<Frame, destroyer>::release(VecFrame::index(trace, 1)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        Frame::instance(frame.arrow()) as *const Ref,
                        WasmCapiTest::instance(this as *mut WasmCapiTest) as *const Ref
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
                            __data: c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                            __size: 34,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"frame->instance()->same(instance())".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"frame->func_index()".as_ptr(),
                &2,
                &Frame::func_index(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        118,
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
                c"1u".as_ptr(),
                c"frame->func_offset()".as_ptr(),
                &1,
                &Frame::func_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"func2_offset + frame->func_offset()".as_ptr(),
                c"frame->module_offset()".as_ptr(),
                &(func2_offset as usize).wrapping_add(Frame::func_offset(frame.arrow())),
                &Frame::module_offset(frame.arrow()),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let wasm_uncatchable_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 2);
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut args, 0);
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>); // Sentinel value.
        vec::<Val>::make_with_args(&raw mut results, &mut rt::scoped(Val::with_z_f64(3.14)).0);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(unique_ptr<Trap, destroyer>, uncatchable_trap = Func::call(wasm_uncatchable_func, &raw const args, &raw mut results));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"uncatchable_trap.get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &uncatchable_trap.get(),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        126,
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
                c"results[0].kind()".as_ptr(),
                &ValKind::F64,
                &Val::kind(vec::<Val>::index(&raw mut results, 0)),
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
                        c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                        127,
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
        rt::temp!(t_4, UniquePtrWasmCapiTestTrapsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Traps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                36,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/traps.cc".as_ptr(),
                36,
            ),
            UniquePtrWasmCapiTestTrapsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestTrapsTest>>(TestFactoryImplVtable::<
                    WasmCapiTestTrapsTest,
                >::new_wasm_capi_test_traps_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestTrapsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_TRAPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestTrapsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub delete: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestTrapsTest),
    pub setup: unsafe fn(*mut WasmCapiTestTrapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_TRAPS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestTrapsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestTrapsTestVtable {
            destroy: WasmCapiTestTrapsTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestTrapsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestTrapsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
