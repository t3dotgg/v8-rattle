// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/callbacks.cc

use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::lib::memory::{
    UniquePtrWasmCapiCallbacksTestGCTest, UniquePtrWasmCapiCallbacksTestTrapTest,
    UniquePtrWasmCapiTestDirectCallCapiFunctionTest, UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest,
    UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest, UniquePtrWasmCapiTestRecursionTest, allocator, make_unique,
    unique_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_constants::{FUNC_REF_CODE, VOID_CODE};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_EQ, EXPR_I32_SUB, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_REF_FUNC, EXPR_REF_NULL, EXPR_RETURN, EXPR_UNREACHABLE,
};
use crate::test_::common::wasm::wasm_macro_gen::to_byte_value_type_code;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_4, cmp_helper_ne_mutrtcvoid_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_callbacks_test,
    get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::wasm_api::wasm::{
    Extern, Foreign, Func, FuncType, Global, GlobalType, Mutability, Ref, Trap, Val, ValKind, ValType, VecValType,
    destroyer, vec,
};

pub unsafe fn stage2(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    rt::printf(c"Stage2...\n".as_ptr(), rt::va!());
    let self_ = env as *mut WasmCapiTest;
    let stage3 = WasmCapiTest::get_exported_function(self_, 1);
    let mut trap = Func::call(stage3, args, results);
    let _trap = rt::guard(&raw mut trap);
    if trap.to_bool() {
        {
            rt::temp!(t, vec<i8>);
            rt::printf(
                c"Stage2: got exception: %s\n".as_ptr(),
                rt::va!(vec::<i8>::get_mut({
                    Trap::message(t.p(), trap.arrow());
                    t.live()
                })),
            );
        }
    } else {
        rt::printf(c"Stage2: call successful\n".as_ptr(), rt::va!());
    }
    core::mem::forget(_trap);
    trap
}

pub unsafe fn stage4_gc(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    rt::printf(c"Stage4...\n".as_ptr(), rt::va!());
    let isolate = env as *mut Isolate;
    Heap::precise_collect_all_garbage(
        Isolate::heap(isolate),
        <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::Forced),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
    );
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), Val::i32(vec::<Val>::index_const(args, 0)).wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest {
    pub base: WasmCapiTest,
    pub stage2: unique_ptr<Func, destroyer>,
}

impl WasmCapiCallbacksTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const WASM_CAPI_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr::<Func, destroyer>::destroy::<(), (), ()>(&raw mut (*this).stage2);
        WasmCapiTest::destroy(this as *mut WasmCapiTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_CALLBACKS_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).stage2 = unique_ptr::<Func, destroyer>::new();
        // Build the following function:
        // int32 stage1(int32 arg0) { return stage2(arg0); }
        let stage2_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stage2".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, stage2_index as u8];
        Self::add_exported_function(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stage1".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 4]>(),
        );
        unique_ptr::<Func, destroyer>::assign_move::<(), ()>(
            &raw mut (*this).stage2,
            &mut rt::scoped(Func::make_with_env(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest),
                Some(stage2),
                this as *mut rt::c_void,
                None,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn stage2(this: *mut Self) -> *mut Func { (*this).stage2.get() }

    #[inline]
    pub unsafe fn add_exported_function(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        code: *mut u8,
        code_size: usize,
    ) {
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            name,
            code,
            code_size,
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiCallbacksTest),
    pub delete: unsafe fn(*mut WasmCapiCallbacksTest),
    pub set_up: unsafe fn(*mut WasmCapiCallbacksTest),
    pub tear_down: unsafe fn(*mut WasmCapiCallbacksTest),
    pub test_body: unsafe fn(*mut WasmCapiCallbacksTest),
    pub setup: unsafe fn(*mut WasmCapiCallbacksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_CALLBACKS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiCallbacksTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiCallbacksTestVtable {
            destroy: WasmCapiCallbacksTest::destroy,
            delete: |p0| unsafe {
                WasmCapiCallbacksTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestTrapTest {
    pub base: WasmCapiCallbacksTest,
}

impl WasmCapiCallbacksTestTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Build the following function:
        // int32 stage3_trap(int32 arg0) { unreachable(); }
        let mut code: [u8; 1] = [EXPR_UNREACHABLE as u8];
        WasmCapiCallbacksTest::add_exported_function(
            this as *mut WasmCapiCallbacksTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stage3_trap".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 1]>(),
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(
            &raw mut imports,
            WasmCapiCallbacksTest::stage2(this as *mut WasmCapiCallbacksTest),
        );
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 42);
            vec::<Val>::make_with_args(&raw mut args, t.live());
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0), &raw const args, &raw mut results));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid_2::<Trap>(
                &raw mut gtest_ar,
                c"trap".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const trap,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, vec<i8>);
            rt::printf(
                c"Stage0: Got trap as expected: %s\n".as_ptr(),
                rt::va!(vec::<i8>::get_mut({
                    Trap::message(t.p(), trap.arrow());
                    t.live()
                })),
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiCallbacksTestTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_callbacks_test(),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                63,
            ),
            UniquePtrWasmCapiCallbacksTestTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiCallbacksTestTrapTest>>(
                    TestFactoryImplVtable::<WasmCapiCallbacksTestTrapTest>::new_wasm_capi_callbacks_test_trap_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiCallbacksTestTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiCallbacksTest::construct(this as *mut WasmCapiCallbacksTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiCallbacksTest::destroy(this as *mut WasmCapiCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestTrapTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiCallbacksTestTrapTest),
    pub delete: unsafe fn(*mut WasmCapiCallbacksTestTrapTest),
    pub set_up: unsafe fn(*mut WasmCapiCallbacksTestTrapTest),
    pub tear_down: unsafe fn(*mut WasmCapiCallbacksTestTrapTest),
    pub test_body: unsafe fn(*mut WasmCapiCallbacksTestTrapTest),
    pub setup: unsafe fn(*mut WasmCapiCallbacksTestTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiCallbacksTestTrapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiCallbacksTestTrapTestVtable {
            destroy: WasmCapiCallbacksTestTrapTest::destroy,
            delete: |p0| unsafe {
                WasmCapiCallbacksTestTrapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiCallbacksTestTrapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestGCTest {
    pub base: WasmCapiCallbacksTest,
}

impl WasmCapiCallbacksTestGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Build the following function:
        // int32 stage3_to4(int32 arg0) { return stage4(arg0); }
        let stage4_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stage4".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, stage4_index as u8];
        WasmCapiCallbacksTest::add_exported_function(
            this as *mut WasmCapiCallbacksTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"stage3_to4".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 4]>(),
        );
        let isolate = StoreImpl::i_isolate(WasmCapiTest::store(this as *mut WasmCapiTest) as *const StoreImpl);
        rt::scoped!(unique_ptr<Func, destroyer>, stage4 = Func::make_with_env(WasmCapiTest::store(this as *mut WasmCapiTest), WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest), Some(stage4_gc), isolate as *mut rt::c_void, None));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"cpp_i_i_sig()->params().size()".as_ptr(),
                c"stage4->type()->params().size()".as_ptr(),
                &VecValType::size(FuncType::params(WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest))),
                &VecValType::size(FuncType::params(rt::scoped(Func::type_(stage4.arrow())).0.arrow())),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        88,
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
                c"cpp_i_i_sig()->results().size()".as_ptr(),
                c"stage4->type()->results().size()".as_ptr(),
                &VecValType::size(FuncType::results(WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest))),
                &VecValType::size(FuncType::results(rt::scoped(Func::type_(stage4.arrow())).0.arrow())),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_func::<Func>(
            &raw mut imports,
            WasmCapiCallbacksTest::stage2(this as *mut WasmCapiCallbacksTest),
            stage4.get(),
        );
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 42);
            vec::<Val>::make_with_args(&raw mut args, t.live());
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0), &raw const args, &raw mut results));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<unique_ptr<Trap, destroyer>, *mut rt::c_void>(
                &raw mut gtest_ar,
                c"trap".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const trap,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        95,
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
                c"43".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &43,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_CAPI_CALLBACKS_TEST_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_callbacks_test_gc_test_test_info() {
    *WASM_CAPI_CALLBACKS_TEST_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiCallbacksTestGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiCallbacksTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_callbacks_test(),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                78,
            ),
            UniquePtrWasmCapiCallbacksTestGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiCallbacksTestGCTest>>(
                    TestFactoryImplVtable::<WasmCapiCallbacksTestGCTest>::new_wasm_capi_callbacks_test_gc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiCallbacksTestGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiCallbacksTest::construct(this as *mut WasmCapiCallbacksTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiCallbacksTest::destroy(this as *mut WasmCapiCallbacksTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestGCTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiCallbacksTestGCTest),
    pub delete: unsafe fn(*mut WasmCapiCallbacksTestGCTest),
    pub set_up: unsafe fn(*mut WasmCapiCallbacksTestGCTest),
    pub tear_down: unsafe fn(*mut WasmCapiCallbacksTestGCTest),
    pub test_body: unsafe fn(*mut WasmCapiCallbacksTestGCTest),
    pub setup: unsafe fn(*mut WasmCapiCallbacksTestGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiCallbacksTestGCTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiCallbacksTestGCTestVtable {
            destroy: WasmCapiCallbacksTestGCTest::destroy,
            delete: |p0| unsafe {
                WasmCapiCallbacksTestGCTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiCallbacksTestGCTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn fibonacci_c(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    let x = Val::i32(vec::<Val>::index_const(args, 0));
    if x == 0 || x == 1 {
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), x);
            let a = t.live();
            Val::assign_move(vec::<Val>::index(results, 0), a);
        }
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    let self_ = env as *mut WasmCapiTest;
    let fibo_wasm = WasmCapiTest::get_exported_function(self_, 0);
    // Aggressively reuse existing arrays. That's maybe not great coding
    // style, but this test intentionally ensures that it works if someone
    // insists on doing it.
    let mut recursive_args = rt::room!(vec<Val>);
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), x.wrapping_sub(1));
        vec::<Val>::make_with_args(&raw mut recursive_args, t.live());
    }
    let _recursive_args = rt::guard(&raw mut recursive_args);
    rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(fibo_wasm, &raw const recursive_args, results));
    let x1 = Val::i32(vec::<Val>::index(results, 0));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), x.wrapping_sub(2));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(&raw mut recursive_args, 0), a);
    }
    unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
        &raw mut trap,
        &mut rt::scoped(Func::call(fibo_wasm, &raw const recursive_args, results)).0,
    );
    let x2 = Val::i32(vec::<Val>::index(results, 0));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), x1.wrapping_add(x2));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestRecursionTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestRecursionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Build the following function:
        // int32 fibonacci_wasm(int32 arg0) {
        //   if (arg0 == 0) return 0;
        //   if (arg0 == 1) return 1;
        //   return fibonacci_c(arg0 - 1) + fibonacci_c(arg0 - 2);
        // }
        let fibo_c_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"fibonacci_c".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        // Muck with the parameter to ensure callers don't depend on its value.
        let mut code_fibo: [u8; 42] = [
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_EQ as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_EQ as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_RETURN as u8,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_SUB as u8,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_CALL_FUNCTION as u8,
            fibo_c_index as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_SUB as u8,
            EXPR_CALL_FUNCTION as u8,
            fibo_c_index as u8,
            EXPR_I32_ADD as u8,
            EXPR_RETURN as u8,
        ];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"fibonacci_wasm".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            &raw mut code_fibo as *mut u8,
            size_of::<[u8; 42]>(),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
        rt::scoped!(unique_ptr<Func, destroyer>, fibonacci = Func::make_with_env(WasmCapiTest::store(this as *mut WasmCapiTest), WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest), Some(fibonacci_c), this as *mut rt::c_void, None));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, fibonacci.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        // Enough iterations to make it interesting, few enough to keep it fast.
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t, Val);
            Val::i32_with_x(t.p(), 15);
            vec::<Val>::make_with_args(&raw mut args, t.live());
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        rt::scoped!(unique_ptr<Trap, destroyer>, result = Func::call(WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0), &raw const args, &raw mut results));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<unique_ptr<Trap, destroyer>, *mut rt::c_void>(
                &raw mut gtest_ar,
                c"result".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const result,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        154,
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
                c"610".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &610,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_CAPI_TEST_RECURSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_recursion_test_test_info() {
    *WASM_CAPI_TEST_RECURSION_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrWasmCapiTestRecursionTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Recursion".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        126,
                    );
                    t_2.live()
                },
                get_type_id_wasm_capi_test(),
                SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                    c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                    126,
                ),
                SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                    c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                    126,
                ),
                UniquePtrWasmCapiTestRecursionTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestRecursionTest>>(
                        TestFactoryImplVtable::<WasmCapiTestRecursionTest>::new_wasm_capi_test_recursion_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmCapiTestRecursionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_RECURSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestRecursionTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestRecursionTest),
    pub delete: unsafe fn(*mut WasmCapiTestRecursionTest),
    pub set_up: unsafe fn(*mut WasmCapiTestRecursionTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestRecursionTest),
    pub test_body: unsafe fn(*mut WasmCapiTestRecursionTest),
    pub setup: unsafe fn(*mut WasmCapiTestRecursionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_RECURSION_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestRecursionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestRecursionTestVtable {
            destroy: WasmCapiTestRecursionTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestRecursionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestRecursionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn plus_one(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    let a0 = Val::i32(vec::<Val>::index_const(args, 0));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), a0.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    let a1 = Val::i64(vec::<Val>::index_const(args, 1));
    {
        rt::temp!(t, Val);
        Val::i64_with_x(t.p(), a1.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 1), a);
    }
    let a2 = Val::f32(vec::<Val>::index_const(args, 2));
    {
        rt::temp!(t, Val);
        Val::f32_with_x(t.p(), a2 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 2), a);
    }
    let a3 = Val::f64(vec::<Val>::index_const(args, 3));
    {
        rt::temp!(t, Val);
        Val::f64_with_x(t.p(), a3 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 3), a);
    }
    {
        rt::temp!(t, unique_ptr<Ref, destroyer>);
        rt::temp!(t_2, Val);
        Val::ref_with_x(t_2.p(), {
            *t.p() = Ref::copy(Val::ref_(vec::<Val>::index_const(args, 4)));
            t.live()
        });
        let a = t_2.live();
        Val::assign_move(vec::<Val>::index(results, 4), a);
    } // No +1 for Refs.
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn plus_one_with_many_args(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    let a0 = Val::i32(vec::<Val>::index_const(args, 0));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), a0.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    let a1 = Val::i64(vec::<Val>::index_const(args, 1));
    {
        rt::temp!(t, Val);
        Val::i64_with_x(t.p(), a1.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 1), a);
    }
    let a2 = Val::f32(vec::<Val>::index_const(args, 2));
    {
        rt::temp!(t, Val);
        Val::f32_with_x(t.p(), a2 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 2), a);
    }
    let a3 = Val::f64(vec::<Val>::index_const(args, 3));
    {
        rt::temp!(t, Val);
        Val::f64_with_x(t.p(), a3 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 3), a);
    }
    {
        rt::temp!(t, unique_ptr<Ref, destroyer>);
        rt::temp!(t_2, Val);
        Val::ref_with_x(t_2.p(), {
            *t.p() = Ref::copy(Val::ref_(vec::<Val>::index_const(args, 4)));
            t.live()
        });
        let a = t_2.live();
        Val::assign_move(vec::<Val>::index(results, 4), a);
    } // No +1 for Refs.
    let a5 = Val::i32(vec::<Val>::index_const(args, 5));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), a5.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 5), a);
    }
    let a6 = Val::i64(vec::<Val>::index_const(args, 6));
    {
        rt::temp!(t, Val);
        Val::i64_with_x(t.p(), a6.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 6), a);
    }
    let a7 = Val::f32(vec::<Val>::index_const(args, 7));
    {
        rt::temp!(t, Val);
        Val::f32_with_x(t.p(), a7 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 7), a);
    }
    let a8 = Val::f64(vec::<Val>::index_const(args, 8));
    {
        rt::temp!(t, Val);
        Val::f64_with_x(t.p(), a8 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 8), a);
    }
    let a9 = Val::i32(vec::<Val>::index_const(args, 9));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), a9.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 9), a);
    }
    let a10 = Val::i64(vec::<Val>::index_const(args, 10));
    {
        rt::temp!(t, Val);
        Val::i64_with_x(t.p(), a10.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 10), a);
    }
    let a11 = Val::f32(vec::<Val>::index_const(args, 11));
    {
        rt::temp!(t, Val);
        Val::f32_with_x(t.p(), a11 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 11), a);
    }
    let a12 = Val::f64(vec::<Val>::index_const(args, 12));
    {
        rt::temp!(t, Val);
        Val::f64_with_x(t.p(), a12 + 1.0);
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 12), a);
    }
    let a13 = Val::i32(vec::<Val>::index_const(args, 13));
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), a13.wrapping_add(1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 13), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestDirectCallCapiFunctionTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestDirectCallCapiFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<FuncType, destroyer>, cpp_sig = {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_3, unique_ptr<ValType, destroyer>);
            rt::temp!(t_4, unique_ptr<ValType, destroyer>);
            rt::temp!(t_5, unique_ptr<ValType, destroyer>);
            rt::temp!(t_6, unique_ptr<ValType, destroyer>);
            rt::temp!(t_7, VecValType);
            rt::temp!(t_8, unique_ptr<ValType, destroyer>);
            rt::temp!(t_9, unique_ptr<ValType, destroyer>);
            rt::temp!(t_10, unique_ptr<ValType, destroyer>);
            rt::temp!(t_11, unique_ptr<ValType, destroyer>);
            rt::temp!(t_12, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, VecValType);
            VecValType::make_with_args_3(t_7.p(), {
                *t.p() = ValType::make(ValKind::I32);
                t.live()
            }, {
                *t_3.p() = ValType::make(ValKind::I64);
                t_3.live()
            }, {
                *t_4.p() = ValType::make(ValKind::F32);
                t_4.live()
            }, {
                *t_5.p() = ValType::make(ValKind::F64);
                t_5.live()
            }, {
                *t_6.p() = ValType::make(ValKind::EXTERNREF);
                t_6.live()
            });
            FuncType::make(t_7.live(), {
                VecValType::make_with_args_3(t_2.p(), {
                    *t_8.p() = ValType::make(ValKind::I32);
                    t_8.live()
                }, {
                    *t_9.p() = ValType::make(ValKind::I64);
                    t_9.live()
                }, {
                    *t_10.p() = ValType::make(ValKind::F32);
                    t_10.live()
                }, {
                    *t_11.p() = ValType::make(ValKind::F64);
                    t_11.live()
                }, {
                    *t_12.p() = ValType::make(ValKind::EXTERNREF);
                    t_12.live()
                });
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, func = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cpp_sig.get(), Some(plus_one)));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, func.get());
        let _imports = rt::guard(&raw mut imports);
        let mut wasm_types: [ValueType; 10] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
        ];
        let wasm_sig = Signature::<ValueType>::new(5, 5, &raw mut wasm_types as *const ValueType);
        let func_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"func".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            &raw const wasm_sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        ) as i32;
        WasmModuleBuilder::export_imported_function(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"func".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            func_index,
        );
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let a0: i32 = 42;
        let a1: isize = 0x1234c0ffee;
        let a2 = 1234.5f64 as f32;
        let a3: f64 = 123.45;
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t, Val);
            rt::temp!(t_2, Val);
            rt::temp!(t_3, Val);
            rt::temp!(t_4, Val);
            rt::temp!(t_5, unique_ptr<Func, destroyer>);
            rt::temp!(t_6, unique_ptr<Ref, destroyer>);
            rt::temp!(t_7, Val);
            Val::i32_with_x(t.p(), a0);
            vec::<Val>::make_with_args_3(
                &raw mut args,
                t.live(),
                {
                    Val::i64_with_x(t_2.p(), a1);
                    t_2.live()
                },
                {
                    Val::f32_with_x(t_3.p(), a2);
                    t_3.live()
                },
                {
                    Val::f64_with_x(t_4.p(), a3);
                    t_4.live()
                },
                {
                    Val::ref_with_x(t_7.p(), {
                        *t_5.p() = Func::copy(func.arrow());
                        *t_6.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Func>(t_5.live());
                        t_6.live()
                    });
                    t_7.live()
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 5);
        let _results = rt::guard(&raw mut results);
        // Test that {func} can be called directly.
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(func.arrow(), &raw const args, &raw mut results));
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        235,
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
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &(a0 + 1),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 1)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 2)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 3)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        239,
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
                        func.arrow() as *const Ref,
                        Val::ref_(vec::<Val>::index(&raw mut results, 4))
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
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
        // Test that {func} can be called after import/export round-tripping.
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(
                WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0),
                &raw const args,
                &raw mut results,
            ))
            .0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        244,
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
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &(a0 + 1),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 1)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 2)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 3)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        248,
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
                        func.arrow() as *const Ref,
                        Val::ref_(vec::<Val>::index(&raw mut results, 4))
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        249,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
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

pub static WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_direct_call_capi_function_test_test_info() {
    *WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestDirectCallCapiFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DirectCallCapiFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                205,
            ),
            UniquePtrWasmCapiTestDirectCallCapiFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionTest>>(TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionTest>::new_wasm_capi_test_direct_call_capi_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestDirectCallCapiFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestDirectCallCapiFunctionTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionTest),
    pub delete: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionTest),
    pub set_up: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionTest),
    pub test_body: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionTest),
    pub setup: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTestDirectCallCapiFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTestDirectCallCapiFunctionTestVtable {
        destroy: WasmCapiTestDirectCallCapiFunctionTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTestDirectCallCapiFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCapiTestDirectCallCapiFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test with many arguments to make sure that CWasmArgumentsPacker won't use
        // its buffer-on-stack optimization.
        rt::scoped!(unique_ptr<FuncType, destroyer>, cpp_sig = {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_3, unique_ptr<ValType, destroyer>);
            rt::temp!(t_4, unique_ptr<ValType, destroyer>);
            rt::temp!(t_5, unique_ptr<ValType, destroyer>);
            rt::temp!(t_6, unique_ptr<ValType, destroyer>);
            rt::temp!(t_7, unique_ptr<ValType, destroyer>);
            rt::temp!(t_8, unique_ptr<ValType, destroyer>);
            rt::temp!(t_9, unique_ptr<ValType, destroyer>);
            rt::temp!(t_10, unique_ptr<ValType, destroyer>);
            rt::temp!(t_11, unique_ptr<ValType, destroyer>);
            rt::temp!(t_12, unique_ptr<ValType, destroyer>);
            rt::temp!(t_13, unique_ptr<ValType, destroyer>);
            rt::temp!(t_14, unique_ptr<ValType, destroyer>);
            rt::temp!(t_15, unique_ptr<ValType, destroyer>);
            rt::temp!(t_16, VecValType);
            rt::temp!(t_17, unique_ptr<ValType, destroyer>);
            rt::temp!(t_18, unique_ptr<ValType, destroyer>);
            rt::temp!(t_19, unique_ptr<ValType, destroyer>);
            rt::temp!(t_20, unique_ptr<ValType, destroyer>);
            rt::temp!(t_21, unique_ptr<ValType, destroyer>);
            rt::temp!(t_22, unique_ptr<ValType, destroyer>);
            rt::temp!(t_23, unique_ptr<ValType, destroyer>);
            rt::temp!(t_24, unique_ptr<ValType, destroyer>);
            rt::temp!(t_25, unique_ptr<ValType, destroyer>);
            rt::temp!(t_26, unique_ptr<ValType, destroyer>);
            rt::temp!(t_27, unique_ptr<ValType, destroyer>);
            rt::temp!(t_28, unique_ptr<ValType, destroyer>);
            rt::temp!(t_29, unique_ptr<ValType, destroyer>);
            rt::temp!(t_30, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, VecValType);
            VecValType::make_with_args_val_type(t_16.p(), {
                *t.p() = ValType::make(ValKind::I32);
                t.live()
            }, {
                *t_3.p() = ValType::make(ValKind::I64);
                t_3.live()
            }, {
                *t_4.p() = ValType::make(ValKind::F32);
                t_4.live()
            }, {
                *t_5.p() = ValType::make(ValKind::F64);
                t_5.live()
            }, {
                *t_6.p() = ValType::make(ValKind::EXTERNREF);
                t_6.live()
            }, {
                *t_7.p() = ValType::make(ValKind::I32);
                t_7.live()
            }, {
                *t_8.p() = ValType::make(ValKind::I64);
                t_8.live()
            }, {
                *t_9.p() = ValType::make(ValKind::F32);
                t_9.live()
            }, {
                *t_10.p() = ValType::make(ValKind::F64);
                t_10.live()
            }, {
                *t_11.p() = ValType::make(ValKind::I32);
                t_11.live()
            }, {
                *t_12.p() = ValType::make(ValKind::I64);
                t_12.live()
            }, {
                *t_13.p() = ValType::make(ValKind::F32);
                t_13.live()
            }, {
                *t_14.p() = ValType::make(ValKind::F64);
                t_14.live()
            }, {
                *t_15.p() = ValType::make(ValKind::I32);
                t_15.live()
            });
            FuncType::make(t_16.live(), {
                VecValType::make_with_args_val_type(t_2.p(), {
                    *t_17.p() = ValType::make(ValKind::I32);
                    t_17.live()
                }, {
                    *t_18.p() = ValType::make(ValKind::I64);
                    t_18.live()
                }, {
                    *t_19.p() = ValType::make(ValKind::F32);
                    t_19.live()
                }, {
                    *t_20.p() = ValType::make(ValKind::F64);
                    t_20.live()
                }, {
                    *t_21.p() = ValType::make(ValKind::EXTERNREF);
                    t_21.live()
                }, {
                    *t_22.p() = ValType::make(ValKind::I32);
                    t_22.live()
                }, {
                    *t_23.p() = ValType::make(ValKind::I64);
                    t_23.live()
                }, {
                    *t_24.p() = ValType::make(ValKind::F32);
                    t_24.live()
                }, {
                    *t_25.p() = ValType::make(ValKind::F64);
                    t_25.live()
                }, {
                    *t_26.p() = ValType::make(ValKind::I32);
                    t_26.live()
                }, {
                    *t_27.p() = ValType::make(ValKind::I64);
                    t_27.live()
                }, {
                    *t_28.p() = ValType::make(ValKind::F32);
                    t_28.live()
                }, {
                    *t_29.p() = ValType::make(ValKind::F64);
                    t_29.live()
                }, {
                    *t_30.p() = ValType::make(ValKind::I32);
                    t_30.live()
                });
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, func = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cpp_sig.get(), Some(plus_one_with_many_args)));
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut imports, func.get());
        let _imports = rt::guard(&raw mut imports);
        let mut wasm_types: [ValueType; 28] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_I32.to_value_type(),
        ];
        let wasm_sig = Signature::<ValueType>::new(14, 14, &raw mut wasm_types as *const ValueType);
        let func_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"func".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            &raw const wasm_sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        ) as i32;
        WasmModuleBuilder::export_imported_function(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"func".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            func_index,
        );
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let a0: i32 = 42;
        let a1: isize = 0x1234c0ffee;
        let a2 = 1234.5f64 as f32;
        let a3: f64 = 123.45;
        let mut args = rt::room!(vec<Val>);
        {
            rt::temp!(t, Val);
            rt::temp!(t_2, Val);
            rt::temp!(t_3, Val);
            rt::temp!(t_4, Val);
            rt::temp!(t_5, unique_ptr<Func, destroyer>);
            rt::temp!(t_6, unique_ptr<Ref, destroyer>);
            rt::temp!(t_7, Val);
            rt::temp!(t_8, Val);
            rt::temp!(t_9, Val);
            rt::temp!(t_10, Val);
            rt::temp!(t_11, Val);
            rt::temp!(t_12, Val);
            rt::temp!(t_13, Val);
            rt::temp!(t_14, Val);
            rt::temp!(t_15, Val);
            rt::temp!(t_16, Val);
            Val::i32_with_x(t.p(), a0);
            vec::<Val>::make_with_args_val(
                &raw mut args,
                t.live(),
                {
                    Val::i64_with_x(t_2.p(), a1);
                    t_2.live()
                },
                {
                    Val::f32_with_x(t_3.p(), a2);
                    t_3.live()
                },
                {
                    Val::f64_with_x(t_4.p(), a3);
                    t_4.live()
                },
                {
                    Val::ref_with_x(t_7.p(), {
                        *t_5.p() = Func::copy(func.arrow());
                        *t_6.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Func>(t_5.live());
                        t_6.live()
                    });
                    t_7.live()
                },
                {
                    Val::i32_with_x(t_8.p(), a0);
                    t_8.live()
                },
                {
                    Val::i64_with_x(t_9.p(), a1);
                    t_9.live()
                },
                {
                    Val::f32_with_x(t_10.p(), a2);
                    t_10.live()
                },
                {
                    Val::f64_with_x(t_11.p(), a3);
                    t_11.live()
                },
                {
                    Val::i32_with_x(t_12.p(), a0);
                    t_12.live()
                },
                {
                    Val::i64_with_x(t_13.p(), a1);
                    t_13.live()
                },
                {
                    Val::f32_with_x(t_14.p(), a2);
                    t_14.live()
                },
                {
                    Val::f64_with_x(t_15.p(), a3);
                    t_15.live()
                },
                {
                    Val::i32_with_x(t_16.p(), a0);
                    t_16.live()
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 14);
        let _results = rt::guard(&raw mut results);
        // Test that {func} can be called directly.
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = Func::call(func.arrow(), &raw const args, &raw mut results));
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        308,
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
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &(a0 + 1),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 1)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 2)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 3)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        312,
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
                        func.arrow() as *const Ref,
                        Val::ref_(vec::<Val>::index(&raw mut results, 4))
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        313,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[5].i32()".as_ptr(),
                &(a0 + 1),
                &Val::i32(vec::<Val>::index(&raw mut results, 5)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        314,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[6].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 6)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[7].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 7)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[8].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 8)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        317,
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
                c"a0 + 1".as_ptr(),
                c"results[9].i32()".as_ptr(),
                &(a0 + 1),
                &Val::i32(vec::<Val>::index(&raw mut results, 9)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[10].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 10)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[11].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 11)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[12].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 12)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        321,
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
                c"a0 + 1".as_ptr(),
                c"results[13].i32()".as_ptr(),
                &(a0 + 1),
                &Val::i32(vec::<Val>::index(&raw mut results, 13)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that {func} can be called after import/export round-tripping.
        unique_ptr::<Trap, destroyer>::assign_move::<(), ()>(
            &raw mut trap,
            &mut rt::scoped(Func::call(
                WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0),
                &raw const args,
                &raw mut results,
            ))
            .0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        326,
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
                c"a0 + 1".as_ptr(),
                c"results[0].i32()".as_ptr(),
                &(a0 + 1),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[1].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 1)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[2].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 2)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[3].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 3)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        330,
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
                        func.arrow() as *const Ref,
                        Val::ref_(vec::<Val>::index(&raw mut results, 4))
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        331,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"func->same(results[4].ref())".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"a0 + 1".as_ptr(),
                c"results[5].i32()".as_ptr(),
                &(a0 + 1),
                &Val::i32(vec::<Val>::index(&raw mut results, 5)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        332,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[6].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 6)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[7].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 7)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[8].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 8)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        335,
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
                c"a0 + 1".as_ptr(),
                c"results[9].i32()".as_ptr(),
                &(a0 + 1),
                &Val::i32(vec::<Val>::index(&raw mut results, 9)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"a1 + 1".as_ptr(),
                c"results[10].i64()".as_ptr(),
                a1 + 1,
                Val::i64(vec::<Val>::index(&raw mut results, 10)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f32, f32>(
                &raw mut gtest_ar,
                c"a2 + 1".as_ptr(),
                c"results[11].f32()".as_ptr(),
                &(a2 + 1.0),
                &Val::f32(vec::<Val>::index(&raw mut results, 11)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"a3 + 1".as_ptr(),
                c"results[12].f64()".as_ptr(),
                &(a3 + 1.0),
                &Val::f64(vec::<Val>::index(&raw mut results, 12)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        339,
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
                c"a0 + 1".as_ptr(),
                c"results[13].i32()".as_ptr(),
                &(a0 + 1),
                &Val::i32(vec::<Val>::index(&raw mut results, 13)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        340,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_direct_call_capi_function_with_many_args_test_test_info() {
    *WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DirectCallCapiFunctionWithManyArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                252,
            ),
            UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>>(TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::new_wasm_capi_test_direct_call_capi_function_with_many_args_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestDirectCallCapiFunctionWithManyArgsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest),
    pub delete: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest),
    pub setup: unsafe fn(*mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTestDirectCallCapiFunctionWithManyArgsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTestDirectCallCapiFunctionWithManyArgsTestVtable {
        destroy: WasmCapiTestDirectCallCapiFunctionWithManyArgsTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTestDirectCallCapiFunctionWithManyArgsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCapiTestDirectCallCapiFunctionWithManyArgsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn echo_and_check_func_ref(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), if Val::ref_(vec::<Val>::index_const(args, 0)).is_null() { 1 } else { 0 });
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 0));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 1), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn echo_two_refs(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_4::<Ref>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"args[0].ref()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &Val::ref_(vec::<Val>::index_const(args, 0)),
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
                    c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                    352,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 0));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    {
        rt::temp!(t, Val);
        Val::copy(t.p(), vec::<Val>::index_const(args, 1));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 1), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestFuncRefCallbackAndReturnTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestFuncRefCallbackAndReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<FuncType, destroyer>, cb_cpp_sig = {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_3, VecValType);
            rt::temp!(t_4, unique_ptr<ValType, destroyer>);
            rt::temp!(t_5, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, VecValType);
            VecValType::make_with_args(t_3.p(), {
                *t.p() = ValType::make(ValKind::FUNCREF);
                t.live()
            });
            FuncType::make(t_3.live(), {
                VecValType::make_with_args_2(t_2.p(), {
                    *t_4.p() = ValType::make(ValKind::I32);
                    t_4.live()
                }, {
                    *t_5.p() = ValType::make(ValKind::FUNCREF);
                    t_5.live()
                });
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, cb = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cb_cpp_sig.get(), Some(echo_and_check_func_ref)));
        rt::scoped!(unique_ptr<FuncType, destroyer>, cb_two_refs_cpp_sig = {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, unique_ptr<ValType, destroyer>);
            rt::temp!(t_3, VecValType);
            rt::temp!(t_4, unique_ptr<ValType, destroyer>);
            rt::temp!(t_5, unique_ptr<ValType, destroyer>);
            rt::temp!(t_6, VecValType);
            VecValType::make_with_args_2(t_3.p(), {
                *t.p() = ValType::make(ValKind::FUNCREF);
                t.live()
            }, {
                *t_2.p() = ValType::make(ValKind::EXTERNREF);
                t_2.live()
            });
            FuncType::make(t_3.live(), {
                VecValType::make_with_args_2(t_6.p(), {
                    *t_4.p() = ValType::make(ValKind::FUNCREF);
                    t_4.live()
                }, {
                    *t_5.p() = ValType::make(ValKind::EXTERNREF);
                    t_5.live()
                });
                t_6.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, cb_two_refs = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), cb_two_refs_cpp_sig.get(), Some(echo_two_refs)));
        let mut cb_wasm_types: [ValueType; 3] =
            [WASM_I32.to_value_type(), WASM_FUNC_REF.base.to_value_type(), WASM_FUNC_REF.base.to_value_type()];
        let mut cb_wasm_sig = Signature::<ValueType>::new(2, 1, &raw mut cb_wasm_types as *const ValueType);
        let cb_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> { __data: c"cb".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            &raw const cb_wasm_sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut cb_two_refs_wasm_types: [ValueType; 4] = [
            WASM_FUNC_REF.base.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
            WASM_FUNC_REF.base.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
        ];
        let mut cb_two_refs_wasm_sig =
            Signature::<ValueType>::new(2, 2, &raw mut cb_two_refs_wasm_types as *const ValueType);
        let cb_two_refs_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"cb_two_refs".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            &raw const cb_two_refs_wasm_sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut roundtrip_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, cb_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"roundtrip".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            &raw mut roundtrip_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut cb_wasm_sig,
        );
        let mut call_cb_null_code: [u8; 5] = [
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(FUNC_REF_CODE),
            EXPR_CALL_FUNCTION as u8,
            cb_index as u8,
            EXPR_DROP as u8,
        ];
        let mut i32_ret: [ValueType; 1] = [WASM_I32.to_value_type()];
        let mut sig_i_v = Signature::<ValueType>::new(1, 0, &raw mut i32_ret as *const ValueType);
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"call_cb_null".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            &raw mut call_cb_null_code as *mut u8,
            size_of::<[u8; 5]>(),
            &raw mut sig_i_v,
        );
        // Declare function 3 (call_cb_null) in a global so WASM_REF_FUNC(3) is valid.
        WasmModuleBuilder::add_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_FUNC_REF.base.to_value_type(),
            false,
            WasmInitExpr::ref_func_const(3),
        );
        let mut call_cb_nonnull_code: [u8; 5] =
            [EXPR_REF_FUNC as u8, 3, EXPR_CALL_FUNCTION as u8, cb_index as u8, EXPR_DROP as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"call_cb_nonnull".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            &raw mut call_cb_nonnull_code as *mut u8,
            size_of::<[u8; 5]>(),
            &raw mut sig_i_v,
        );
        let mut funcref_ret: [ValueType; 1] = [WASM_FUNC_REF.base.to_value_type()];
        let mut sig_r_v = Signature::<ValueType>::new(1, 0, &raw mut funcref_ret as *const ValueType);
        let mut ret_null_code: [u8; 2] = [EXPR_REF_NULL as u8, to_byte_value_type_code(FUNC_REF_CODE)];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ret_null".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw mut ret_null_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_r_v,
        );
        let mut ret_nonnull_code: [u8; 2] = [EXPR_REF_FUNC as u8, 3];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ret_nonnull".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            &raw mut ret_nonnull_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_r_v,
        );
        // Unexported functions (indices 7 and 8) have no cached external JSFunction
        // until v8_ref_value_to_wasm calls WasmInternalFunction::get_or_create_external.
        let mut unexported_1_code: [u8; 2] = [EXPR_I32_CONST as u8, 11 & (1u8 << 7).wrapping_sub(1)];
        WasmCapiTest::add_function(
            this as *mut WasmCapiTest,
            &raw mut unexported_1_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_i_v,
        );
        WasmModuleBuilder::add_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_FUNC_REF.base.to_value_type(),
            false,
            WasmInitExpr::ref_func_const(7),
        );
        let mut unexported_2_code: [u8; 2] = [EXPR_I32_CONST as u8, 22 & (1u8 << 7).wrapping_sub(1)];
        WasmCapiTest::add_function(
            this as *mut WasmCapiTest,
            &raw mut unexported_2_code as *mut u8,
            size_of::<[u8; 2]>(),
            &raw mut sig_i_v,
        );
        WasmModuleBuilder::add_global(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            WASM_FUNC_REF.base.to_value_type(),
            false,
            WasmInitExpr::ref_func_const(8),
        );
        let mut ret_two_refs_code: [u8; 4] = [EXPR_REF_FUNC as u8, 7, EXPR_LOCAL_GET as u8, 1];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ret_two_refs".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
            &raw mut ret_two_refs_code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut cb_two_refs_wasm_sig,
        );
        let mut two_refs_ret_one_param_types: [ValueType; 3] = [
            WASM_FUNC_REF.base.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
            WASM_EXTERN_REF.base.to_value_type(),
        ];
        let mut sig_rr_r = Signature::<ValueType>::new(2, 1, &raw mut two_refs_ret_one_param_types as *const ValueType);
        let mut call_cb_two_refs_code: [u8; 6] =
            [EXPR_REF_FUNC as u8, 8, EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, cb_two_refs_index as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"call_cb_two_refs".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            &raw mut call_cb_two_refs_code as *mut u8,
            size_of::<[u8; 6]>(),
            &raw mut sig_rr_r,
        );
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_func::<Func>(&raw mut imports, cb.get(), cb_two_refs.get());
        let _imports = rt::guard(&raw mut imports);
        WasmCapiTest::instantiate(this as *mut WasmCapiTest, &raw mut imports);
        let roundtrip = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 0);
        let call_cb_null = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 1);
        let call_cb_nonnull = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 2);
        let ret_null = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 3);
        let ret_nonnull = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 4);
        let ret_two_refs = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 5);
        let call_cb_two_refs = WasmCapiTest::get_exported_function(this as *mut WasmCapiTest, 6);
        // Test push_args + v8_callback params/results + pop_args with null and non-null
        // funcref.
        let mut rt_null_args = rt::room!(vec<Val>);
        {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            rt::temp!(t_2, Val);
            Val::ref_with_x(t_2.p(), {
                *t.p() = unique_ptr::<Ref, destroyer>::new();
                t.live()
            });
            vec::<Val>::make_with_args(&raw mut rt_null_args, t_2.live());
        }
        let _rt_null_args = rt::guard(&raw mut rt_null_args);
        let mut rt_results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut rt_results, 2);
        let _rt_results = rt::guard(&raw mut rt_results);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"roundtrip->call(rt_null_args, rt_results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(roundtrip, &raw const rt_null_args, &raw mut rt_results)).0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        451,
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
                c"rt_results[0].i32()".as_ptr(),
                &1,
                &Val::i32(vec::<Val>::index(&raw mut rt_results, 0)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"rt_results[1].ref()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Val::ref_(vec::<Val>::index(&raw mut rt_results, 1)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut rt_func_args = rt::room!(vec<Val>);
        {
            rt::temp!(t, unique_ptr<Func, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Val::ref_with_x(t_3.p(), {
                *t.p() = Func::copy(call_cb_null);
                *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Func>(t.live());
                t_2.live()
            });
            vec::<Val>::make_with_args(&raw mut rt_func_args, t_3.live());
        }
        let _rt_func_args = rt::guard(&raw mut rt_func_args);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"roundtrip->call(rt_func_args, rt_results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(roundtrip, &raw const rt_func_args, &raw mut rt_results)).0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        456,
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
                c"rt_results[0].i32()".as_ptr(),
                &0,
                &Val::i32(vec::<Val>::index(&raw mut rt_results, 0)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        457,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"rt_results[1].ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Val::ref_(vec::<Val>::index(&raw mut rt_results, 1)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        call_cb_null as *const Ref,
                        Val::ref_(vec::<Val>::index(&raw mut rt_results, 1))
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        459,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_cb_null->same(rt_results[1].ref())".as_ptr(),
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
        let mut empty_args = rt::room!(vec<Val>);
        vec::<Val>::make(&raw mut empty_args);
        let _empty_args = rt::guard(&raw mut empty_args);
        let mut results = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut results, 1);
        let _results = rt::guard(&raw mut results);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"call_cb_null->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(call_cb_null, &raw const empty_args, &raw mut results)).0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        464,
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
                c"results[0].i32()".as_ptr(),
                &1,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        465,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"call_cb_nonnull->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(call_cb_nonnull, &raw const empty_args, &raw mut results)).0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        467,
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
                c"results[0].i32()".as_ptr(),
                &0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret_null->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(ret_null, &raw const empty_args, &raw mut results)).0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].ref()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Val::ref_(vec::<Val>::index(&raw mut results, 0)),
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        471,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"ret_nonnull->call(empty_args, results)".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Func::call(ret_nonnull, &raw const empty_args, &raw mut results)).0,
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_4::<Ref>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"results[0].ref()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Val::ref_(vec::<Val>::index(&raw mut results, 0)),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Ref::same(
                        call_cb_null as *const Ref,
                        Val::ref_(vec::<Val>::index(&raw mut results, 0))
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_cb_null->same(results[0].ref())".as_ptr(),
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
        // Verify GC safety when get_or_create_external allocates for an unexported
        // funcref while a second reference slot is also being unpacked in pop_args /
        // FuncData::v8_callback.
        {
            let isolate = StoreImpl::i_isolate(WasmCapiTest::store(this as *mut WasmCapiTest) as *const StoreImpl);
            rt::scoped!(unique_ptr<Foreign, destroyer>, foreign1 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest)));
            let mut args1 = rt::room!(vec<Val>);
            {
                rt::temp!(t, unique_ptr<Func, destroyer>);
                rt::temp!(t_2, unique_ptr<Ref, destroyer>);
                rt::temp!(t_3, Val);
                rt::temp!(t_4, unique_ptr<Foreign, destroyer>);
                rt::temp!(t_5, unique_ptr<Ref, destroyer>);
                rt::temp!(t_6, Val);
                Val::ref_with_x(t_3.p(), {
                    *t.p() = Func::copy(call_cb_null);
                    *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Func>(t.live());
                    t_2.live()
                });
                vec::<Val>::make_with_args_2(&raw mut args1, t_3.live(), {
                    Val::ref_with_x(t_6.p(), {
                        *t_4.p() = Foreign::copy(foreign1.arrow());
                        *t_5.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t_4.live());
                        t_5.live()
                    });
                    t_6.live()
                });
            }
            let _args1 = rt::guard(&raw mut args1);
            let mut two_results = rt::room!(vec<Val>);
            vec::<Val>::make_uninitialized(&raw mut two_results, 2);
            let _two_results = rt::guard(&raw mut two_results);
            HeapAllocator::set_allocation_gc_interval(1);
            Heap::set_allocation_timeout(Isolate::heap(isolate), 1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"ret_two_refs->call(args1, two_results)".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &rt::scoped(Func::call(ret_two_refs, &raw const args1, &raw mut two_results)).0,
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
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            493,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_4::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[0].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::index(&raw mut two_results, 0)),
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
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            494,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_4::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[1].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::index(&raw mut two_results, 1)),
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
                            TestPartResultType::FatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            495,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Ref::same(
                            foreign1.arrow() as *const Ref,
                            Val::ref_(vec::<Val>::index(&raw mut two_results, 1))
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
                                __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                                __size: 38,
                                _of: std::marker::PhantomData,
                            },
                            496,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"foreign1->same(two_results[1].ref())".as_ptr(),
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
            rt::scoped!(unique_ptr<Foreign, destroyer>, foreign2 = Foreign::make(WasmCapiTest::store(this as *mut WasmCapiTest)));
            let mut args2 = rt::room!(vec<Val>);
            {
                rt::temp!(t, unique_ptr<Foreign, destroyer>);
                rt::temp!(t_2, unique_ptr<Ref, destroyer>);
                rt::temp!(t_3, Val);
                Val::ref_with_x(t_3.p(), {
                    *t.p() = Foreign::copy(foreign2.arrow());
                    *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Foreign>(t.live());
                    t_2.live()
                });
                vec::<Val>::make_with_args(&raw mut args2, t_3.live());
            }
            let _args2 = rt::guard(&raw mut args2);
            Heap::set_allocation_timeout(Isolate::heap(isolate), 1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut rt::c_void, unique_ptr<Trap, destroyer>>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"call_cb_two_refs->call(args2, two_results)".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &rt::scoped(Func::call(call_cb_two_refs, &raw const args2, &raw mut two_results)).0,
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
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            503,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            HeapAllocator::set_allocation_gc_interval(-1);
            Heap::set_allocation_timeout(Isolate::heap(isolate), 0);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_4::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[0].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::index(&raw mut two_results, 0)),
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
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            508,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_4::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"two_results[1].ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_(vec::<Val>::index(&raw mut two_results, 1)),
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
                            TestPartResultType::FatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            509,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Ref::same(
                            foreign2.arrow() as *const Ref,
                            Val::ref_(vec::<Val>::index(&raw mut two_results, 1))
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
                                __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                                __size: 38,
                                _of: std::marker::PhantomData,
                            },
                            510,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"foreign2->same(two_results[1].ref())".as_ptr(),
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
        // Also test standalone mutable FUNCREF Global::make / get / set.
        rt::scoped!(unique_ptr<GlobalType, destroyer>, global_type = GlobalType::make(&mut rt::scoped(ValType::make(ValKind::FUNCREF)).0, Mutability::VAR));
        rt::scoped!(unique_ptr<Global, destroyer>, global = {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            rt::temp!(t_2, Val);
            Global::make(WasmCapiTest::store(this as *mut WasmCapiTest), global_type.get(), {
                Val::ref_with_x(t_2.p(), {
                    *t.p() = unique_ptr::<Ref, destroyer>::new();
                    t.live()
                });
                t_2.live()
            })
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare_mutrtcvoid::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().ref()".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    Val::ref_({
                        Global::get(t.p(), global.arrow());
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, unique_ptr<Func, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            Global::set(global.arrow(), {
                Val::ref_with_x(t_3.p(), {
                    *t.p() = Func::copy(call_cb_null);
                    *t_2.p() = unique_ptr::<Ref, destroyer>::from_unique_ptr_destroyer::<Func>(t.live());
                    t_2.live()
                });
                t_3.live()
            });
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                cmp_helper_ne_4::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().ref()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &Val::ref_({
                        Global::get(t.p(), global.arrow());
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
                        TestPartResultType::FatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        520,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, Val);
                    Global::get(t.p(), global.arrow());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Ref::same(
                            call_cb_null as *const Ref,
                            Val::ref_(t.live()),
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
                            __data: c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            __size: 38,
                            _of: std::marker::PhantomData,
                        },
                        521,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call_cb_null->same(global->get().ref())".as_ptr(),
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
            Global::set(global.arrow(), {
                Val::ref_with_x(t_2.p(), {
                    *t.p() = unique_ptr::<Ref, destroyer>::new();
                    t.live()
                });
                t_2.live()
            });
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                EqHelper::compare_mutrtcvoid::<Ref>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"global->get().ref()".as_ptr(),
                    std::ptr::null_mut::<rt::c_void>(),
                    Val::ref_({
                        Global::get(t.p(), global.arrow());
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
                        c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_func_ref_callback_and_return_test_test_info() {
    *WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuncRefCallbackAndReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    360,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".as_ptr(),
                360,
            ),
            UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestFuncRefCallbackAndReturnTest>>(TestFactoryImplVtable::<WasmCapiTestFuncRefCallbackAndReturnTest>::new_wasm_capi_test_func_ref_callback_and_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestFuncRefCallbackAndReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestFuncRefCallbackAndReturnTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestFuncRefCallbackAndReturnTest),
    pub delete: unsafe fn(*mut WasmCapiTestFuncRefCallbackAndReturnTest),
    pub set_up: unsafe fn(*mut WasmCapiTestFuncRefCallbackAndReturnTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestFuncRefCallbackAndReturnTest),
    pub test_body: unsafe fn(*mut WasmCapiTestFuncRefCallbackAndReturnTest),
    pub setup: unsafe fn(*mut WasmCapiTestFuncRefCallbackAndReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTestFuncRefCallbackAndReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTestFuncRefCallbackAndReturnTestVtable {
        destroy: WasmCapiTestFuncRefCallbackAndReturnTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTestFuncRefCallbackAndReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCapiTestFuncRefCallbackAndReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
