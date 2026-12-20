// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/multi-return.cc

use crate::lib::memory::{UniquePtrWasmCapiTestMultiReturnTest, allocator, make_unique, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{ValueType, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_FUNCTION, EXPR_LOCAL_GET};
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{Extern, Func, FuncType, Trap, Val, ValKind, ValType, VecValType, destroyer, vec};

pub unsafe fn callback(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 3));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 1), a);
    }
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 2));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 2), a);
    }
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 0));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 3), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMultiReturnTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestMultiReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut reps: [ValueType; 8] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_I32.to_value_type(),
        ];
        let mut sig = Signature::<ValueType>::new(4, 4, &raw mut reps as *const ValueType);
        let func_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            &raw const sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 10] = [
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            3,
            EXPR_CALL_FUNCTION as u8,
            func_index as u8,
        ];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            &raw mut code as *mut u8,
            size_of::<[u8; 10]>(),
            &raw mut sig,
        );
        let mut types = rt::room!(VecValType);
        VecValType::make_with_args_move(
            &raw mut types,
            &mut rt::scoped(ValType::make(ValKind::I32)).0,
            &mut rt::scoped(ValType::make(ValKind::I64)).0,
            &mut rt::scoped(ValType::make(ValKind::I64)).0,
            &mut rt::scoped(ValType::make(ValKind::I32)).0,
        );
        let _types = rt::guard(&raw mut types);
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::temp!(t, VecValType);
            rt::temp!(t_2, VecValType);
            VecValType::deep_copy(t.p(), &raw const types);
            FuncType::make(t.live(), {
                VecValType::deep_copy(t_2.p(), &raw const types);
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, callback = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), func_type.get(), Some(self::callback)));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, callback.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let run_func = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0);
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t, Val);
            rt::temp!(t_2, Val);
            rt::temp!(t_3, Val);
            rt::temp!(t_4, Val);
            Val::i32_with_x(t.p(), 1);
            vec::<Val>::make_with_args_move(
                &raw mut args,
                t.live(),
                {
                    Val::i64_with_x(t_2.p(), 2);
                    t_2.live()
                },
                {
                    Val::i64_with_x(t_3.p(), 3);
                    t_3.live()
                },
                {
                    Val::i32_with_x(t_4.p(), 4);
                    t_4.live()
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 4);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(run_func, &raw const args, &raw mut results));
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
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        50,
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
                c"4".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &4,
                &Val::i32(vec::<Val>::index(&raw mut results, 0)),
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
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"results[1].i64()".as_ptr(),
                &3,
                &Val::i64(vec::<Val>::index(&raw mut results, 1)),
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
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"results[2].i64()".as_ptr(),
                &2,
                &Val::i64(vec::<Val>::index(&raw mut results, 2)),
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
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        53,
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
                c"1".as_ptr(),
                c"results[3].i32()".as_ptr(),
                &1,
                &Val::i32(vec::<Val>::index(&raw mut results, 3)),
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
                        c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                        54,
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
        rt::temp!(t_4, UniquePtrWasmCapiTestMultiReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultiReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/multi-return.cc".as_ptr(),
                26,
            ),
            UniquePtrWasmCapiTestMultiReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestMultiReturnTest>>(
                    TestFactoryImplVtable::<WasmCapiTestMultiReturnTest>::new_wasm_capi_test_multi_return_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestMultiReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMultiReturnTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub delete: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub set_up: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub test_body: unsafe fn(*mut WasmCapiTestMultiReturnTest),
    pub setup: unsafe fn(*mut WasmCapiTestMultiReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestMultiReturnTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestMultiReturnTestVtable {
            destroy: WasmCapiTestMultiReturnTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestMultiReturnTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestMultiReturnTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
