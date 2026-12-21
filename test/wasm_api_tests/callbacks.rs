// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/callbacks.cc

use std::ptr;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::lib::memory::{
    UniquePtrWasmCapiCallbacksTestGCTest, UniquePtrWasmCapiCallbacksTestTrapTest,
    UniquePtrWasmCapiTestDirectCallCapiFunctionTest, UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest,
    UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest, UniquePtrWasmCapiTestRecursionTest, allocator, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::flags::GCFlags;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::GarbageCollectionReason;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_constants::{FUNC_REF_CODE, VOID_CODE};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_EQ, EXPR_I32_SUB, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_REF_FUNC, EXPR_REF_NULL, EXPR_RETURN, EXPR_UNREACHABLE,
};
use crate::test_::common::wasm::wasm_macro_gen::to_byte_value_type_code;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{get_type_id_wasm_capi_callbacks_test,
get_type_id_wasm_capi_test};
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne_5, cmp_helper_ne_4,
    cmp_helper_ne_unique_ptr, expect_eq, expect_eq_2, expect_eq_6, expect_ne, expect_true, expect_true_2,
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
    Extern, Foreign, Func, FuncType, Global, GlobalType, Mutability, Name, Ref, Trap, Val, ValKind, ValType, destroyer,
    vec,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn stage2(env: Ptr<rt::c_void>, args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    rt::printf(c"Stage2...\n".p(), rt::va!());
    let self_ = env.cast::<WasmCapiTest>();
    let stage3 = self_.get_exported_function(1);
    let mut trap = stage3.call(args, results);
    let _trap = rt::guard(trap.p());
    if trap.to_bool() {
        rt::object!(Name, t = trap.message());
        rt::printf(c"Stage2: got exception: %s\n".p(), rt::va!(t.get_mut()));
    } else {
        rt::printf(c"Stage2: call successful\n".p(), rt::va!());
    }
    core::mem::forget(_trap);
    trap
}

pub unsafe fn stage2_plain(p0: *mut rt::c_void, p1: *const vec<Val>, p2: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    stage2(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn stage4_gc(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    rt::printf(c"Stage4...\n".p(), rt::va!());
    let isolate = env.cast::<Isolate>();
    isolate.heap_mut().precise_collect_all_garbage(
        GCFlags::from_flag_gc_flag(GCFlag::Forced),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
    );
    {
        rt::object!(t = Val::i32_with_i32(args.index(0).i32().wrapping_add(1)));
        results.index_mut(0).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn stage4_gc_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    stage4_gc(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTest {
    pub base: WasmCapiTest,
    pub stage2: unique_ptr<Func, destroyer>,
}

rt::derives!(WasmCapiCallbacksTest, base: WasmCapiTest);

impl WasmCapiCallbacksTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_CALLBACKS_TEST_VTABLE));
        self.stage2.destroy::<(), (), (), ()>();
        WasmCapiTest::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_CALLBACKS_TEST_VTABLE));
        self.m().stage2 = unique_ptr::<Func, destroyer>::new();
        // Build the following function:
        // int32 stage1(int32 arg0) { return stage2(arg0); }
        let stage2_index = self.builder().add_import_function_sig(
            string_view::of(c"stage2"),
            self.wasm_i_i_sig(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, stage2_index as u8];
        self.add_exported_function(string_view::of(c"stage1"), code.p().cast(), rt::len(code.p()));
        self.stage2.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Func::make_with_env(
                self.store(),
                self.cpp_i_i_sig(),
                Some(stage2_plain),
                self.p().cast(),
                None,
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn stage2(&self) -> Ptr<Func> { self.stage2.get() }

    #[inline]
    pub unsafe fn add_exported_function(&self, name: string_view, code: Ptr<u8>, code_size: usize) {
        WasmCapiTest::add_exported_function(self, name, code, code_size, self.wasm_i_i_sig());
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
        type_info: ptr::null(),
        slots: WasmCapiCallbacksTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestTrapTest {
    pub base: WasmCapiCallbacksTest,
}

rt::derives!(WasmCapiCallbacksTestTrapTest, base: WasmCapiCallbacksTest);

impl WasmCapiCallbacksTestTrapTest {
    pub unsafe fn test_body(&self) {
        // Build the following function:
        // int32 stage3_trap(int32 arg0) { unreachable(); }
        let mut code: [u8; 1] = [EXPR_UNREACHABLE as u8];
        self.add_exported_function(string_view::of(c"stage3_trap"), code.p().cast(), rt::len(code.p()));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(self.stage2()));
        self.instantiate(imports.p());
        let mut args = rt::room!(vec<Val>);
        {
            rt::object!(t = Val::i32_with_i32(42));
            vec::make_with_arg(args.p(), t);
        }
        let _args = rt::guard(args.p());
        rt::object!(mut results = vec::<Val>::make_uninitialized(1));
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = self.get_exported_function(0).call(args.p(), results.p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_unique_ptr::<Trap>(c"trap".p(), c"nullptr".p(), trap.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        74,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(Name, t = trap.message());
        rt::printf(c"Stage0: Got trap as expected: %s\n".p(), rt::va!(t.get_mut()));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiCallbacksTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Trap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/callbacks.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    63,
                ))
                .0,
            ),
            get_type_id_wasm_capi_callbacks_test(),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".p(),
                63,
            ),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".p(),
                63,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiCallbacksTestTrapTest>(
                    TestFactoryImpl::<WasmCapiCallbacksTestTrapTest>::new_wasm_capi_callbacks_test_trap_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiCallbacksTestTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiCallbacksTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiCallbacksTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiCallbacksTestTrapTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiCallbacksTestGCTest {
    pub base: WasmCapiCallbacksTest,
}

rt::derives!(WasmCapiCallbacksTestGCTest, base: WasmCapiCallbacksTest);

impl WasmCapiCallbacksTestGCTest {
    pub unsafe fn test_body(&self) {
        // Build the following function:
        // int32 stage3_to4(int32 arg0) { return stage4(arg0); }
        let stage4_index = self.builder().add_import_function_sig(
            string_view::of(c"stage4"),
            self.wasm_i_i_sig(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, stage4_index as u8];
        self.add_exported_function(string_view::of(c"stage3_to4"), code.p().cast(), rt::len(code.p()));
        let isolate = self.store().cast::<StoreImpl>().i_isolate();
        rt::scoped!(unique_ptr<Func, destroyer>, stage4 = Func::make_with_env(self.store(), self.cpp_i_i_sig(), Some(stage4_gc_plain), isolate.cast(), None));
        expect_eq!(
            Ptr::to(&mut self.cpp_i_i_sig().params().size()),
            Ptr::to(&mut rt::scoped(stage4.type_()).0.params().size()),
            usize,
            usize,
            c"cpp_i_i_sig()->params().size()",
            c"stage4->type()->params().size()",
            c"../../test/wasm-api-tests/callbacks.cc",
            88
        );
        expect_eq!(
            Ptr::to(&mut self.cpp_i_i_sig().results().size()),
            Ptr::to(&mut rt::scoped(stage4.type_()).0.results().size()),
            usize,
            usize,
            c"cpp_i_i_sig()->results().size()",
            c"stage4->type()->results().size()",
            c"../../test/wasm-api-tests/callbacks.cc",
            89
        );
        rt::object!(vec<Ptr<Extern>>, mut imports = vec::<Ptr<Extern>>::make_with_args::<Func>(self.stage2(), stage4.get()));
        self.instantiate(imports.p());
        let mut args = rt::room!(vec<Val>);
        {
            rt::object!(t = Val::i32_with_i32(42));
            vec::make_with_arg(args.p(), t);
        }
        let _args = rt::guard(args.p());
        rt::object!(mut results = vec::<Val>::make_uninitialized(1));
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = self.get_exported_function(0).call(args.p(), results.p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<unique_ptr<Trap, destroyer>, Ptr<rt::c_void>, ()>(c"trap".p(), c"nullptr".p(), trap.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        95,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 43),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"43",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            96
        );
    }
}

pub static WASM_CAPI_CALLBACKS_TEST_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_callbacks_test_gc_test_test_info() {
    *WASM_CAPI_CALLBACKS_TEST_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiCallbacksTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GC".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/callbacks.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    78,
                ))
                .0,
            ),
            get_type_id_wasm_capi_callbacks_test(),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".p(),
                78,
            ),
            SuiteApiResolver::<WasmCapiCallbacksTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".p(),
                78,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiCallbacksTestGCTest>(
                    TestFactoryImpl::<WasmCapiCallbacksTestGCTest>::new_wasm_capi_callbacks_test_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiCallbacksTestGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiCallbacksTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiCallbacksTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiCallbacksTestGCTestVtable {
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

pub unsafe fn fibonacci_c(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    let x = args.index(0).i32();
    if x == 0 || x == 1 {
        {
            rt::object!(t = Val::i32_with_i32(x));
            results.index_mut(0).assign_move(t);
        }
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    let self_ = env.cast::<WasmCapiTest>();
    let fibo_wasm = self_.get_exported_function(0);
    // Aggressively reuse existing arrays. That's maybe not great coding
    // style, but this test intentionally ensures that it works if someone
    // insists on doing it.
    let mut recursive_args = rt::room!(vec<Val>);
    {
        rt::object!(t = Val::i32_with_i32(x.wrapping_sub(1)));
        vec::make_with_arg(recursive_args.p(), t);
    }
    let _recursive_args = rt::guard(recursive_args.p());
    rt::scoped!(unique_ptr<Trap, destroyer>, trap = fibo_wasm.call(recursive_args.p(), results));
    // DCHECK_NULL(trap);
    let x1 = results.index_mut(0).i32();
    {
        rt::object!(t = Val::i32_with_i32(x.wrapping_sub(2)));
        recursive_args.index_mut(0).assign_move(t);
    }
    trap.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(fibo_wasm.call(recursive_args.p(), results)).0));
    // DCHECK_NULL(trap);
    let x2 = results.index_mut(0).i32();
    {
        rt::object!(t = Val::i32_with_i32(x1.wrapping_add(x2)));
        results.index_mut(0).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn fibonacci_c_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    fibonacci_c(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestRecursionTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestRecursionTest, base: WasmCapiTest);

impl WasmCapiTestRecursionTest {
    pub unsafe fn test_body(&self) {
        // Build the following function:
        // int32 fibonacci_wasm(int32 arg0) {
        //   if (arg0 == 0) return 0;
        //   if (arg0 == 1) return 1;
        //   return fibonacci_c(arg0 - 1) + fibonacci_c(arg0 - 2);
        // }
        let fibo_c_index = self.builder().add_import_function_sig(
            string_view::of(c"fibonacci_c"),
            self.wasm_i_i_sig(),
            string_view::new(),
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
        self.add_exported_function(
            string_view::of(c"fibonacci_wasm"),
            code_fibo.p().cast(),
            rt::len(code_fibo.p()),
            self.wasm_i_i_sig(),
        );
        rt::scoped!(unique_ptr<Func, destroyer>, fibonacci = Func::make_with_env(self.store(), self.cpp_i_i_sig(), Some(fibonacci_c_plain), self.p().cast(), None));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(fibonacci.get()));
        self.instantiate(imports.p());
        // Enough iterations to make it interesting, few enough to keep it fast.
        let mut args = rt::room!(vec<Val>);
        {
            rt::object!(t = Val::i32_with_i32(15));
            vec::make_with_arg(args.p(), t);
        }
        let _args = rt::guard(args.p());
        rt::object!(mut results = vec::<Val>::make_uninitialized(1));
        rt::scoped!(unique_ptr<Trap, destroyer>, result = self.get_exported_function(0).call(args.p(), results.p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<unique_ptr<Trap, destroyer>, Ptr<rt::c_void>, ()>(c"result".p(), c"nullptr".p(), result.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        154,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 610),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"610",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            155
        );
    }
}

pub static WASM_CAPI_TEST_RECURSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_recursion_test_test_info() {
    *WASM_CAPI_TEST_RECURSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Recursion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/callbacks.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    126,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".p(),
                126,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/callbacks.cc".p(),
                126,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestRecursionTest>(
                    TestFactoryImpl::<WasmCapiTestRecursionTest>::new_wasm_capi_test_recursion_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestRecursionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_RECURSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiTestRecursionTestVtable {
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

pub unsafe fn plus_one(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    let a0 = args.index(0).i32();
    {
        rt::object!(t = Val::i32_with_i32(a0.wrapping_add(1)));
        results.index_mut(0).assign_move(t);
    }
    let a1 = args.index(1).i64();
    {
        rt::object!(t = Val::i64_with_isize(a1.wrapping_add(1)));
        results.index_mut(1).assign_move(t);
    }
    let a2 = args.index(2).f32();
    {
        rt::object!(t = Val::f32_with_f32(a2 + 1.0));
        results.index_mut(2).assign_move(t);
    }
    let a3 = args.index(3).f64();
    {
        rt::object!(t = Val::f64_with_f64(a3 + 1.0));
        results.index_mut(3).assign_move(t);
    }
    {
        rt::scoped!(unique_ptr<Ref, destroyer>, t = args.index(4).ref_().copy());
        rt::object!(t_2 = Val::ref_with_ref(t.p()));
        results.index_mut(4).assign_move(t_2);
    } // No +1 for Refs.
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn plus_one_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    plus_one(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn plus_one_with_many_args(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    let a0 = args.index(0).i32();
    {
        rt::object!(t = Val::i32_with_i32(a0.wrapping_add(1)));
        results.index_mut(0).assign_move(t);
    }
    let a1 = args.index(1).i64();
    {
        rt::object!(t = Val::i64_with_isize(a1.wrapping_add(1)));
        results.index_mut(1).assign_move(t);
    }
    let a2 = args.index(2).f32();
    {
        rt::object!(t = Val::f32_with_f32(a2 + 1.0));
        results.index_mut(2).assign_move(t);
    }
    let a3 = args.index(3).f64();
    {
        rt::object!(t = Val::f64_with_f64(a3 + 1.0));
        results.index_mut(3).assign_move(t);
    }
    {
        rt::scoped!(unique_ptr<Ref, destroyer>, t = args.index(4).ref_().copy());
        rt::object!(t_2 = Val::ref_with_ref(t.p()));
        results.index_mut(4).assign_move(t_2);
    } // No +1 for Refs.
    let a5 = args.index(5).i32();
    {
        rt::object!(t = Val::i32_with_i32(a5.wrapping_add(1)));
        results.index_mut(5).assign_move(t);
    }
    let a6 = args.index(6).i64();
    {
        rt::object!(t = Val::i64_with_isize(a6.wrapping_add(1)));
        results.index_mut(6).assign_move(t);
    }
    let a7 = args.index(7).f32();
    {
        rt::object!(t = Val::f32_with_f32(a7 + 1.0));
        results.index_mut(7).assign_move(t);
    }
    let a8 = args.index(8).f64();
    {
        rt::object!(t = Val::f64_with_f64(a8 + 1.0));
        results.index_mut(8).assign_move(t);
    }
    let a9 = args.index(9).i32();
    {
        rt::object!(t = Val::i32_with_i32(a9.wrapping_add(1)));
        results.index_mut(9).assign_move(t);
    }
    let a10 = args.index(10).i64();
    {
        rt::object!(t = Val::i64_with_isize(a10.wrapping_add(1)));
        results.index_mut(10).assign_move(t);
    }
    let a11 = args.index(11).f32();
    {
        rt::object!(t = Val::f32_with_f32(a11 + 1.0));
        results.index_mut(11).assign_move(t);
    }
    let a12 = args.index(12).f64();
    {
        rt::object!(t = Val::f64_with_f64(a12 + 1.0));
        results.index_mut(12).assign_move(t);
    }
    let a13 = args.index(13).i32();
    {
        rt::object!(t = Val::i32_with_i32(a13.wrapping_add(1)));
        results.index_mut(13).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn plus_one_with_many_args_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    plus_one_with_many_args(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestDirectCallCapiFunctionTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestDirectCallCapiFunctionTest, base: WasmCapiTest);

impl WasmCapiTestDirectCallCapiFunctionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<FuncType, destroyer>, cpp_sig = {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_3 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_5 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_6 = ValType::make(ValKind::EXTERNREF));
            rt::object!(t_7 = vec::<unique_ptr<ValType, destroyer>>::make_with_5_args(t.p(), t_3.p(), t_4.p(), t_5.p(), t_6.p()));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_8 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_9 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_10 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_11 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_12 = ValType::make(ValKind::EXTERNREF));
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_5_args(t_8.p(), t_9.p(), t_10.p(), t_11.p(), t_12.p()));
            FuncType::make(t_7, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, func = Func::make(self.store(), cpp_sig.get(), Some(plus_one_plain)));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(func.get()));
        let mut wasm_types: [ValueType; 10] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
        ];
        let mut wasm_sig = FunctionSig::new(5, 5, wasm_types.p().cast());
        let func_index = self.builder().add_import_function_sig(
            string_view::of(c"func"),
            wasm_sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        ) as i32;
        self.builder().export_imported_function(string_view::of(c"func"), func_index);
        self.instantiate(imports.p());
        let a0: i32 = 42;
        let a1: isize = 0x1234c0ffee;
        let a2 = 1234.5f64 as f32;
        let a3: f64 = 123.45;
        let mut args = rt::room!(vec<Val>);
        {
            rt::object!(t = Val::i32_with_i32(a0));
            rt::object!(t_2 = Val::i64_with_isize(a1));
            rt::object!(t_3 = Val::f32_with_f32(a2));
            rt::object!(t_4 = Val::f64_with_f64(a3));
            rt::scoped!(unique_ptr<Func, destroyer>, t_5 = func.copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_6 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t_5.p()));
            rt::object!(t_7 = Val::ref_with_ref(t_6.p()));
            vec::make_with_5_args(args.p(), t, t_2, t_3, t_4, t_7);
        }
        let _args = rt::guard(args.p());
        rt::object!(mut results = vec::<Val>::make_uninitialized(5));
        // Test that {func} can be called directly.
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = func.call(args.p(), results.p()));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/callbacks.cc", 235);
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            236
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[1].i64()".p(), a1 + 1, results.index_mut(1).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        237,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(2).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[2].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            238
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(3).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[3].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            239
        );
        expect_true!(
            func.same(results.index_mut(4).ref_()),
            c"../../test/wasm-api-tests/callbacks.cc",
            c"func->same(results[4].ref())",
            240
        );
        // Test that {func} can be called after import/export round-tripping.
        trap.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(self.get_exported_function(0).call(args.p(), results.p())).0,
        ));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/callbacks.cc", 244);
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            245
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[1].i64()".p(), a1 + 1, results.index_mut(1).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        246,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(2).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[2].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            247
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(3).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[3].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            248
        );
        expect_true_2!(
            func.same(results.index_mut(4).ref_()),
            c"../../test/wasm-api-tests/callbacks.cc",
            c"func->same(results[4].ref())",
            249
        );
    }
}

pub static WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_direct_call_capi_function_test_test_info() {
    *WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0), c"DirectCallCapiFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/wasm-api-tests/callbacks.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_wasm_capi_test(), SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/callbacks.cc".p(), 205), SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(c"../../test/wasm-api-tests/callbacks.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestDirectCallCapiFunctionTest>(TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionTest>::new_wasm_capi_test_direct_call_capi_function_test())).0).release().cast())
    };
}

impl WasmCapiTestDirectCallCapiFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmCapiTestDirectCallCapiFunctionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestDirectCallCapiFunctionWithManyArgsTest, base: WasmCapiTest);

impl WasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    pub unsafe fn test_body(&self) {
        // Test with many arguments to make sure that CWasmArgumentsPacker won't use
        // its buffer-on-stack optimization.
        rt::scoped!(unique_ptr<FuncType, destroyer>, cpp_sig = {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_3 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_5 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_6 = ValType::make(ValKind::EXTERNREF));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_7 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_8 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_9 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_10 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_11 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_12 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_13 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_14 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_15 = ValType::make(ValKind::I32));
            rt::object!(t_16 = vec::<unique_ptr<ValType, destroyer>>::make_with_args(t.p(), t_3.p(), t_4.p(), t_5.p(), t_6.p(), t_7.p(), t_8.p(), t_9.p(), t_10.p(), t_11.p(), t_12.p(), t_13.p(), t_14.p(), t_15.p()));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_17 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_18 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_19 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_20 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_21 = ValType::make(ValKind::EXTERNREF));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_22 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_23 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_24 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_25 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_26 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_27 = ValType::make(ValKind::I64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_28 = ValType::make(ValKind::F32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_29 = ValType::make(ValKind::F64));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_30 = ValType::make(ValKind::I32));
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_args(t_17.p(), t_18.p(), t_19.p(), t_20.p(), t_21.p(), t_22.p(), t_23.p(), t_24.p(), t_25.p(), t_26.p(), t_27.p(), t_28.p(), t_29.p(), t_30.p()));
            FuncType::make(t_16, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, func = Func::make(self.store(), cpp_sig.get(), Some(plus_one_with_many_args_plain)));
        rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(func.get()));
        let mut wasm_types: [ValueType; 28] = [
            WASM_I32.to_value_type(),
            WASM_I64.to_value_type(),
            WASM_F32.to_value_type(),
            WASM_F64.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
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
            WASM_EXTERN_REF.to_value_type(),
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
        let mut wasm_sig = FunctionSig::new(14, 14, wasm_types.p().cast());
        let func_index = self.builder().add_import_function_sig(
            string_view::of(c"func"),
            wasm_sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        ) as i32;
        self.builder().export_imported_function(string_view::of(c"func"), func_index);
        self.instantiate(imports.p());
        let a0: i32 = 42;
        let a1: isize = 0x1234c0ffee;
        let a2 = 1234.5f64 as f32;
        let a3: f64 = 123.45;
        let mut args = rt::room!(vec<Val>);
        {
            rt::object!(t = Val::i32_with_i32(a0));
            rt::object!(t_2 = Val::i64_with_isize(a1));
            rt::object!(t_3 = Val::f32_with_f32(a2));
            rt::object!(t_4 = Val::f64_with_f64(a3));
            rt::scoped!(unique_ptr<Func, destroyer>, t_5 = func.copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_6 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t_5.p()));
            rt::object!(t_7 = Val::ref_with_ref(t_6.p()));
            rt::object!(t_8 = Val::i32_with_i32(a0));
            rt::object!(t_9 = Val::i64_with_isize(a1));
            rt::object!(t_10 = Val::f32_with_f32(a2));
            rt::object!(t_11 = Val::f64_with_f64(a3));
            rt::object!(t_12 = Val::i32_with_i32(a0));
            rt::object!(t_13 = Val::i64_with_isize(a1));
            rt::object!(t_14 = Val::f32_with_f32(a2));
            rt::object!(t_15 = Val::f64_with_f64(a3));
            rt::object!(t_16 = Val::i32_with_i32(a0));
            vec::<Val>::make_with_args(
                args.p(),
                t,
                t_2,
                t_3,
                t_4,
                t_7,
                t_8,
                t_9,
                t_10,
                t_11,
                t_12,
                t_13,
                t_14,
                t_15,
                t_16,
            );
        }
        let _args = rt::guard(args.p());
        rt::object!(mut results = vec::<Val>::make_uninitialized(14));
        // Test that {func} can be called directly.
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = func.call(args.p(), results.p()));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/callbacks.cc", 308);
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            309
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[1].i64()".p(), a1 + 1, results.index_mut(1).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        310,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(2).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[2].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            311
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(3).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[3].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            312
        );
        expect_true!(
            func.same(results.index_mut(4).ref_()),
            c"../../test/wasm-api-tests/callbacks.cc",
            c"func->same(results[4].ref())",
            313
        );
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(5).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[5].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            314
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[6].i64()".p(), a1 + 1, results.index_mut(6).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        315,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(7).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[7].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            316
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(8).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[8].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            317
        );
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(9).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[9].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            318
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[10].i64()".p(), a1 + 1, results.index_mut(10).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        319,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(11).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[11].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            320
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(12).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[12].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            321
        );
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(13).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[13].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            322
        );
        // Test that {func} can be called after import/export round-tripping.
        trap.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(self.get_exported_function(0).call(args.p(), results.p())).0,
        ));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), trap.p(), unique_ptr<Trap, destroyer>, c"nullptr", c"trap", c"../../test/wasm-api-tests/callbacks.cc", 326);
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            327
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[1].i64()".p(), a1 + 1, results.index_mut(1).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        328,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(2).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[2].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            329
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(3).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[3].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            330
        );
        expect_true!(
            func.same(results.index_mut(4).ref_()),
            c"../../test/wasm-api-tests/callbacks.cc",
            c"func->same(results[4].ref())",
            331
        );
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(5).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[5].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            332
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[6].i64()".p(), a1 + 1, results.index_mut(6).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        333,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(7).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[7].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            334
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(8).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[8].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            335
        );
        expect_eq!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(9).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[9].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            336
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"a1 + 1".p(), c"results[10].i64()".p(), a1 + 1, results.index_mut(10).i64()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        337,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (a2 + 1.0)),
            Ptr::to(&mut results.index_mut(11).f32()),
            f32,
            f32,
            c"a2 + 1",
            c"results[11].f32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            338
        );
        expect_eq!(
            Ptr::to(&mut (a3 + 1.0)),
            Ptr::to(&mut results.index_mut(12).f64()),
            f64,
            f64,
            c"a3 + 1",
            c"results[12].f64()",
            c"../../test/wasm-api-tests/callbacks.cc",
            339
        );
        expect_eq_2!(
            Ptr::to(&mut (a0 + 1)),
            Ptr::to(&mut results.index_mut(13).i32()),
            i32,
            i32,
            c"a0 + 1",
            c"results[13].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            340
        );
    }
}

pub static WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_direct_call_capi_function_with_many_args_test_test_info() {
    *WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0), c"DirectCallCapiFunctionWithManyArgs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/wasm-api-tests/callbacks.cc".p(), rt::zeroed!(allocator<i8>))).0), 252)).0), get_type_id_wasm_capi_test(), SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/callbacks.cc".p(), 252), SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(c"../../test/wasm-api-tests/callbacks.cc".p(), 252), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest>(TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::new_wasm_capi_test_direct_call_capi_function_with_many_args_test())).0).release().cast())
    };
}

impl WasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmCapiTestDirectCallCapiFunctionWithManyArgsTestVtable {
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

pub unsafe fn echo_and_check_func_ref(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    {
        rt::object!(t = Val::i32_with_i32(if args.index(0).ref_().is_null() { 1 } else { 0 }));
        results.index_mut(0).assign_move(t);
    }
    {
        rt::object!(Val, t = args.index(0).copy());
        results.index_mut(1).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn echo_and_check_func_ref_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    echo_and_check_func_ref(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn echo_two_refs(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut args.index(0).ref_()),
        Ref,
        c"args[0].ref()",
        c"../../test/wasm-api-tests/callbacks.cc",
        352
    );
    {
        rt::object!(Val, t = args.index(0).copy());
        results.index_mut(0).assign_move(t);
    }
    {
        rt::object!(Val, t = args.index(1).copy());
        results.index_mut(1).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn echo_two_refs_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    echo_two_refs(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestFuncRefCallbackAndReturnTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestFuncRefCallbackAndReturnTest, base: WasmCapiTest);

impl WasmCapiTestFuncRefCallbackAndReturnTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<FuncType, destroyer>, cb_cpp_sig = {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::FUNCREF));
            rt::object!(t_3 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t.p()));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::I32));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_5 = ValType::make(ValKind::FUNCREF));
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_2_args(t_4.p(), t_5.p()));
            FuncType::make(t_3, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, cb = Func::make(self.store(), cb_cpp_sig.get(), Some(echo_and_check_func_ref_plain)));
        rt::scoped!(unique_ptr<FuncType, destroyer>, cb_two_refs_cpp_sig = {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::FUNCREF));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_2 = ValType::make(ValKind::EXTERNREF));
            rt::object!(t_3 = vec::<unique_ptr<ValType, destroyer>>::make_with_2_args(t.p(), t_2.p()));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::FUNCREF));
            rt::scoped!(unique_ptr<ValType, destroyer>, t_5 = ValType::make(ValKind::EXTERNREF));
            rt::object!(t_6 = vec::<unique_ptr<ValType, destroyer>>::make_with_2_args(t_4.p(), t_5.p()));
            FuncType::make(t_3, t_6)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, cb_two_refs = Func::make(self.store(), cb_two_refs_cpp_sig.get(), Some(echo_two_refs_plain)));
        let mut cb_wasm_types: [ValueType; 3] =
            [WASM_I32.to_value_type(), WASM_FUNC_REF.to_value_type(), WASM_FUNC_REF.to_value_type()];
        let mut cb_wasm_sig = FunctionSig::new(2, 1, cb_wasm_types.p().cast());
        let cb_index = self.builder().add_import_function_sig(
            string_view::of(c"cb"),
            cb_wasm_sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut cb_two_refs_wasm_types: [ValueType; 4] = [
            WASM_FUNC_REF.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
            WASM_FUNC_REF.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
        ];
        let mut cb_two_refs_wasm_sig = FunctionSig::new(2, 2, cb_two_refs_wasm_types.p().cast());
        let cb_two_refs_index = self.builder().add_import_function_sig(
            string_view::of(c"cb_two_refs"),
            cb_two_refs_wasm_sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let mut roundtrip_code: [u8; 4] = [EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, cb_index as u8];
        self.add_exported_function(
            string_view::of(c"roundtrip"),
            roundtrip_code.p().cast(),
            rt::len(roundtrip_code.p()),
            cb_wasm_sig.p(),
        );
        let mut call_cb_null_code: [u8; 5] = [
            EXPR_REF_NULL as u8,
            to_byte_value_type_code(FUNC_REF_CODE),
            EXPR_CALL_FUNCTION as u8,
            cb_index as u8,
            EXPR_DROP as u8,
        ];
        let mut i32_ret: [ValueType; 1] = [WASM_I32.to_value_type()];
        let mut sig_i_v = FunctionSig::new(1, 0, i32_ret.p().cast());
        self.add_exported_function(
            string_view::of(c"call_cb_null"),
            call_cb_null_code.p().cast(),
            rt::len(call_cb_null_code.p()),
            sig_i_v.p(),
        );
        // Declare function 3 (call_cb_null) in a global so WASM_REF_FUNC(3) is valid.
        self.builder().add_global(WASM_FUNC_REF.to_value_type(), false, WasmInitExpr::ref_func_const(3));
        let mut call_cb_nonnull_code: [u8; 5] =
            [EXPR_REF_FUNC as u8, 3, EXPR_CALL_FUNCTION as u8, cb_index as u8, EXPR_DROP as u8];
        self.add_exported_function(
            string_view::of(c"call_cb_nonnull"),
            call_cb_nonnull_code.p().cast(),
            rt::len(call_cb_nonnull_code.p()),
            sig_i_v.p(),
        );
        let mut funcref_ret: [ValueType; 1] = [WASM_FUNC_REF.to_value_type()];
        let mut sig_r_v = FunctionSig::new(1, 0, funcref_ret.p().cast());
        let mut ret_null_code: [u8; 2] = [EXPR_REF_NULL as u8, to_byte_value_type_code(FUNC_REF_CODE)];
        self.add_exported_function(
            string_view::of(c"ret_null"),
            ret_null_code.p().cast(),
            rt::len(ret_null_code.p()),
            sig_r_v.p(),
        );
        let mut ret_nonnull_code: [u8; 2] = [EXPR_REF_FUNC as u8, 3];
        self.add_exported_function(
            string_view::of(c"ret_nonnull"),
            ret_nonnull_code.p().cast(),
            rt::len(ret_nonnull_code.p()),
            sig_r_v.p(),
        );
        // Unexported functions (indices 7 and 8) have no cached external JSFunction
        // until v8_ref_value_to_wasm calls WasmInternalFunction::get_or_create_external.
        let mut unexported_1_code: [u8; 2] = [EXPR_I32_CONST as u8, 11 & (1u8 << 7).wrapping_sub(1)];
        self.add_function(unexported_1_code.p().cast(), rt::len(unexported_1_code.p()), sig_i_v.p());
        self.builder().add_global(WASM_FUNC_REF.to_value_type(), false, WasmInitExpr::ref_func_const(7));
        let mut unexported_2_code: [u8; 2] = [EXPR_I32_CONST as u8, 22 & (1u8 << 7).wrapping_sub(1)];
        self.add_function(unexported_2_code.p().cast(), rt::len(unexported_2_code.p()), sig_i_v.p());
        self.builder().add_global(WASM_FUNC_REF.to_value_type(), false, WasmInitExpr::ref_func_const(8));
        let mut ret_two_refs_code: [u8; 4] = [EXPR_REF_FUNC as u8, 7, EXPR_LOCAL_GET as u8, 1];
        self.add_exported_function(
            string_view::of(c"ret_two_refs"),
            ret_two_refs_code.p().cast(),
            rt::len(ret_two_refs_code.p()),
            cb_two_refs_wasm_sig.p(),
        );
        let mut two_refs_ret_one_param_types: [ValueType; 3] =
            [WASM_FUNC_REF.to_value_type(), WASM_EXTERN_REF.to_value_type(), WASM_EXTERN_REF.to_value_type()];
        let mut sig_rr_r = FunctionSig::new(2, 1, two_refs_ret_one_param_types.p().cast());
        let mut call_cb_two_refs_code: [u8; 6] =
            [EXPR_REF_FUNC as u8, 8, EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, cb_two_refs_index as u8];
        self.add_exported_function(
            string_view::of(c"call_cb_two_refs"),
            call_cb_two_refs_code.p().cast(),
            rt::len(call_cb_two_refs_code.p()),
            sig_rr_r.p(),
        );
        rt::object!(vec<Ptr<Extern>>, mut imports = vec::<Ptr<Extern>>::make_with_args::<Func>(cb.get(), cb_two_refs.get()));
        self.instantiate(imports.p());
        let roundtrip = self.get_exported_function(0);
        let call_cb_null = self.get_exported_function(1);
        let call_cb_nonnull = self.get_exported_function(2);
        let ret_null = self.get_exported_function(3);
        let ret_nonnull = self.get_exported_function(4);
        let ret_two_refs = self.get_exported_function(5);
        let call_cb_two_refs = self.get_exported_function(6);
        // Test push_args + v8_callback params/results + pop_args with null and non-null
        // funcref.
        let mut rt_null_args = rt::room!(vec<Val>);
        {
            rt::scoped!(unique_ptr<Ref, destroyer>, t = unique_ptr::<Ref, destroyer>::new());
            rt::object!(t_2 = Val::ref_with_ref(t.p()));
            vec::make_with_arg(rt_null_args.p(), t_2);
        }
        let _rt_null_args = rt::guard(rt_null_args.p());
        rt::object!(mut rt_results = vec::<Val>::make_uninitialized(2));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(roundtrip.call(rt_null_args.p(), rt_results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"roundtrip->call(rt_null_args, rt_results)", c"../../test/wasm-api-tests/callbacks.cc", 451);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut rt_results.index_mut(0).i32()),
            i32,
            i32,
            c"1",
            c"rt_results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            452
        );
        expect_eq_6!(
            Ptr::null(),
            rt_results.index_mut(1).ref_(),
            Ref,
            c"rt_results[1].ref()",
            c"../../test/wasm-api-tests/callbacks.cc",
            453
        );
        let mut rt_func_args = rt::room!(vec<Val>);
        {
            rt::scoped!(unique_ptr<Func, destroyer>, t = call_cb_null.copy());
            rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
            rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
            vec::make_with_arg(rt_func_args.p(), t_3);
        }
        let _rt_func_args = rt::guard(rt_func_args.p());
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(roundtrip.call(rt_func_args.p(), rt_results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"roundtrip->call(rt_func_args, rt_results)", c"../../test/wasm-api-tests/callbacks.cc", 456);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt_results.index_mut(0).i32()),
            i32,
            i32,
            c"0",
            c"rt_results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            457
        );
        assert_ne_5!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt_results.index_mut(1).ref_()),
            c"rt_results[1].ref()",
            458
        );
        expect_true!(
            call_cb_null.same(rt_results.index_mut(1).ref_()),
            c"../../test/wasm-api-tests/callbacks.cc",
            c"call_cb_null->same(rt_results[1].ref())",
            459
        );
        rt::object!(mut empty_args = vec::<Val>::make());
        rt::object!(mut results = vec::<Val>::make_uninitialized(1));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(call_cb_null.call(empty_args.p(), results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"call_cb_null->call(empty_args, results)", c"../../test/wasm-api-tests/callbacks.cc", 464);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"1",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            465
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(call_cb_nonnull.call(empty_args.p(), results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"call_cb_nonnull->call(empty_args, results)", c"../../test/wasm-api-tests/callbacks.cc", 467);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut results.index_mut(0).i32()),
            i32,
            i32,
            c"0",
            c"results[0].i32()",
            c"../../test/wasm-api-tests/callbacks.cc",
            468
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(ret_null.call(empty_args.p(), results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"ret_null->call(empty_args, results)", c"../../test/wasm-api-tests/callbacks.cc", 470);
        expect_eq_6!(
            Ptr::null(),
            results.index_mut(0).ref_(),
            Ref,
            c"results[0].ref()",
            c"../../test/wasm-api-tests/callbacks.cc",
            471
        );
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(ret_nonnull.call(empty_args.p(), results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"ret_nonnull->call(empty_args, results)", c"../../test/wasm-api-tests/callbacks.cc", 473);
        assert_ne_5!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut results.index_mut(0).ref_()), c"results[0].ref()", 474);
        expect_true!(
            call_cb_null.same(results.index_mut(0).ref_()),
            c"../../test/wasm-api-tests/callbacks.cc",
            c"call_cb_null->same(results[0].ref())",
            475
        );
        // Verify GC safety when get_or_create_external allocates for an unexported
        // funcref while a second reference slot is also being unpacked in pop_args /
        // FuncData::v8_callback.
        {
            let isolate = self.store().cast::<StoreImpl>().i_isolate();
            rt::scoped!(unique_ptr<Foreign, destroyer>, foreign1 = Foreign::make(self.store()));
            let mut args1 = rt::room!(vec<Val>);
            {
                rt::scoped!(unique_ptr<Func, destroyer>, t = call_cb_null.copy());
                rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
                rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
                rt::scoped!(unique_ptr<Foreign, destroyer>, t_4 = foreign1.copy());
                rt::scoped!(unique_ptr<Ref, destroyer>, t_5 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t_4.p()));
                rt::object!(t_6 = Val::ref_with_ref(t_5.p()));
                vec::make_with_2_args(args1.p(), t_3, t_6);
            }
            let _args1 = rt::guard(args1.p());
            rt::object!(mut two_results = vec::<Val>::make_uninitialized(2));
            HeapAllocator::set_allocation_gc_interval(1);
            isolate.heap_mut().set_allocation_timeout(1);
            expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(ret_two_refs.call(args1.p(), two_results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"ret_two_refs->call(args1, two_results)", c"../../test/wasm-api-tests/callbacks.cc", 493);
            expect_ne!(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut two_results.index_mut(0).ref_()),
                Ref,
                c"two_results[0].ref()",
                c"../../test/wasm-api-tests/callbacks.cc",
                494
            );
            assert_ne_5!(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut two_results.index_mut(1).ref_()),
                c"two_results[1].ref()",
                495
            );
            expect_true!(
                foreign1.same(two_results.index_mut(1).ref_()),
                c"../../test/wasm-api-tests/callbacks.cc",
                c"foreign1->same(two_results[1].ref())",
                496
            );
            rt::scoped!(unique_ptr<Foreign, destroyer>, foreign2 = Foreign::make(self.store()));
            let mut args2 = rt::room!(vec<Val>);
            {
                rt::scoped!(unique_ptr<Foreign, destroyer>, t = foreign2.copy());
                rt::scoped!(unique_ptr<Ref, destroyer>, t_2 = unique_ptr::<Ref, destroyer>::from_unique_ptr(t.p()));
                rt::object!(t_3 = Val::ref_with_ref(t_2.p()));
                vec::make_with_arg(args2.p(), t_3);
            }
            let _args2 = rt::guard(args2.p());
            isolate.heap_mut().set_allocation_timeout(1);
            expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(call_cb_two_refs.call(args2.p(), two_results.p())).0), unique_ptr<Trap, destroyer>, c"nullptr", c"call_cb_two_refs->call(args2, two_results)", c"../../test/wasm-api-tests/callbacks.cc", 503);
            HeapAllocator::set_allocation_gc_interval(-1);
            isolate.heap_mut().set_allocation_timeout(0);
            expect_ne!(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut two_results.index_mut(0).ref_()),
                Ref,
                c"two_results[0].ref()",
                c"../../test/wasm-api-tests/callbacks.cc",
                508
            );
            assert_ne_5!(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut two_results.index_mut(1).ref_()),
                c"two_results[1].ref()",
                509
            );
            expect_true_2!(
                foreign2.same(two_results.index_mut(1).ref_()),
                c"../../test/wasm-api-tests/callbacks.cc",
                c"foreign2->same(two_results[1].ref())",
                510
            );
        }
        // Also test standalone mutable FUNCREF Global::make / get / set.
        rt::scoped!(unique_ptr<GlobalType, destroyer>, global_type = GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::FUNCREF)).0), Mutability::VAR));
        rt::scoped!(unique_ptr<Global, destroyer>, global = {
            let a = self.store();
            let a_2 = global_type.get();
            rt::scoped!(unique_ptr<Ref, destroyer>, t = unique_ptr::<Ref, destroyer>::new());
            rt::object!(t_2 = Val::ref_with_ref(t.p()));
            Global::make(a, a_2, t_2)
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                global.arrow().get(t.p());
                EqHelper::compare_ptrrtcvoid(
                    gtest_ar.p(),
                    c"nullptr".p(),
                    c"global->get().ref()".p(),
                    Ptr::null(),
                    t.live().ref_(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/callbacks.cc".p(),
                        518,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::temp!(t, unique_ptr<Func, destroyer>);
            rt::temp!(t_2, unique_ptr<Ref, destroyer>);
            rt::temp!(t_3, Val);
            global.set({
                *t.p().m() = call_cb_null.copy();
                *t_2.p().m() = unique_ptr::<Ref, destroyer>::from_unique_ptr::<Func>(t.live());
                Val::ref_with_ref(t_3.p(), t_2.live());
                t_3.live()
            });
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Val);
                cmp_helper_ne_4(
                    gtest_ar.p(),
                    c"nullptr".p(),
                    c"global->get().ref()".p(),
                    Ptr::to(&mut Ptr::null()),
                    Ptr::to(
                        &mut ({
                            global.arrow().get(t.p());
                            t.live()
                        })
                        .ref_(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/wasm-api-tests/callbacks.cc".p(),
                            520,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    rt::temp!(t, Val);
                    global.arrow().get(t.p());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(call_cb_null.same(t.live().ref_())),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/wasm-api-tests/callbacks.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"call_cb_null->same(global->get().ref())".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        521,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::temp!(t, unique_ptr<Ref, destroyer>);
            rt::temp!(t_2, Val);
            global.set({
                *t.p().m() = unique_ptr::new();
                Val::ref_with_ref(t_2.p(), t.live());
                t_2.live()
            });
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, Val);
            global.arrow().get(t.p());
            EqHelper::compare_ptrrtcvoid(
                gtest_ar.p(),
                c"nullptr".p(),
                c"global->get().ref()".p(),
                Ptr::null(),
                t.live().ref_(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/wasm-api-tests/callbacks.cc".p(),
                    523,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_func_ref_callback_and_return_test_test_info() {
    *WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuncRefCallbackAndReturn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/wasm-api-tests/callbacks.cc".p(), rt::zeroed!(allocator<i8>))).0), 360)).0), get_type_id_wasm_capi_test(), SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/callbacks.cc".p(), 360), SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(c"../../test/wasm-api-tests/callbacks.cc".p(), 360), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest>(TestFactoryImpl::<WasmCapiTestFuncRefCallbackAndReturnTest>::new_wasm_capi_test_func_ref_callback_and_return_test())).0).release().cast())
    };
}

impl WasmCapiTestFuncRefCallbackAndReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmCapiTestFuncRefCallbackAndReturnTestVtable {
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
