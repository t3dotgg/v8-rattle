// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/finalize.cc

use crate::lib::memory::{
    UniquePtrWasmCapiTestCapiFunctionLifetimesTest, UniquePtrWasmCapiTestInstanceFinalizationTest, allocator,
    make_unique, unique_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::vector::ConstVector;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{EXPR_LOCAL_GET, EXPR_RETURN};
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_4, cmp_helper_ne_mutrtcvoid_2,
    expect_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    Extern, Foreign, Func, FuncType, Instance, Module, Ref, Store, Trap, Val, ValKind, ValType, VecExtern, VecValType,
    destroyer, vec,
};

pub static G_INSTANCES_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_FUNCTIONS_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_FOREIGNS_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_MODULES_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub const MODULE_MAGIC: i32 = 42;

pub unsafe fn finalize_instance(data: *mut rt::c_void) {
    let iteration = data as usize as i32;
    *G_INSTANCES_FINALIZED.p() = (*G_INSTANCES_FINALIZED.p()).wrapping_add(iteration);
}

pub unsafe fn finalize_function(data: *mut rt::c_void) {
    let iteration = data as usize as i32;
    *G_FUNCTIONS_FINALIZED.p() = (*G_FUNCTIONS_FINALIZED.p()).wrapping_add(iteration);
}

pub unsafe fn finalize_foreign(data: *mut rt::c_void) {
    let iteration = data as usize as i32;
    *G_FOREIGNS_FINALIZED.p() = (*G_FOREIGNS_FINALIZED.p()).wrapping_add(iteration);
}

pub unsafe fn finalize_module(data: *mut rt::c_void) {
    *G_MODULES_FINALIZED.p() = (*G_MODULES_FINALIZED.p()).wrapping_add(data as usize as i32);
}

pub unsafe fn run_in_store(store: *mut Store, wire_bytes: ConstVector<u8>, iterations: i32) {
    let mut binary = rt::room!(vec<i8>);
    vec::<i8>::make_with_size(&raw mut binary, wire_bytes.size(), wire_bytes.begin() as *mut i8);
    let _binary = rt::guard(&raw mut binary);
    rt::scoped!(unique_ptr<Module, destroyer>, module = Module::make(store, &raw const binary));
    Ref::set_host_info(module.arrow() as *mut Ref, MODULE_MAGIC as usize as *mut rt::c_void, Some(finalize_module));
    let mut iteration: i32 = 0;
    while iteration < iterations {
        {
            let finalizer_data = iteration as usize as *mut rt::c_void;
            let mut imports = rt::room!(vec<*mut Extern>);
            vec::<*mut Extern>::make_uninitialized(&raw mut imports, 0);
            let _imports = rt::guard(&raw mut imports);
            rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(store, module.get(), &raw const imports, std::ptr::null_mut::<unique_ptr<Trap, destroyer>>()));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_4::<Instance>(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"instance.get()".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &instance.get(),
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
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            Ref::set_host_info(instance.arrow() as *mut Ref, finalizer_data, Some(finalize_instance));
            rt::scoped!(unique_ptr<Func, destroyer>, func = {
                rt::temp!(t, VecExtern);
                Instance::exports(t.p(), instance.arrow());
                Func::copy(Extern::func((*VecExtern::index(t.live(), 0)).arrow()))
            });
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_mutrtcvoid_2::<Func>(
                    &raw mut gtest_ar,
                    c"func".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const func,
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
                            TestPartResultType::FatalFailure,
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            Ref::set_host_info(func.arrow() as *mut Ref, finalizer_data, Some(finalize_function));
            let mut args = rt::room!(vec<Val>);
            {
                rt::temp!(t, Val);
                Val::i32_with_x(t.p(), iteration);
                vec::<Val>::make_with_args(&raw mut args, t.live());
            }
            let _args = rt::guard(&raw mut args);
            let mut results = rt::room!(vec<Val>);
            vec::<Val>::make_uninitialized(&raw mut results, 1);
            let _results = rt::guard(&raw mut results);
            &mut rt::scoped(Func::call(func.arrow(), &raw const args, &raw mut results)).0
                as *mut unique_ptr<Trap, destroyer>;
            expect_eq!(
                t,
                &raw const iteration,
                &Val::i32(vec::<Val>::index(&raw mut results, 0)),
                c"iteration",
                c"results[0].i32()",
                c"../../test/wasm-api-tests/finalize.cc"
            );
            rt::scoped!(unique_ptr<Foreign, destroyer>, foreign = Foreign::make(store));
            Ref::set_host_info(foreign.arrow() as *mut Ref, finalizer_data, Some(finalize_foreign));
        }
        iteration = iteration.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestInstanceFinalizationTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestInstanceFinalizationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Add a dummy function: f(x) { return x; }
        let mut code: [u8; 3] = [EXPR_LOCAL_GET as u8, 0, EXPR_RETURN as u8];
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            &raw mut code as *mut u8,
            size_of::<[u8; 3]>(),
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
        );
        WasmCapiTest::compile(this as *mut WasmCapiTest);
        *G_INSTANCES_FINALIZED.p() = 0;
        *G_FUNCTIONS_FINALIZED.p() = 0;
        *G_FOREIGNS_FINALIZED.p() = 0;
        *G_MODULES_FINALIZED.p() = 0;
        Ref::set_host_info(
            WasmCapiTest::module(this as *mut WasmCapiTest) as *mut Ref,
            MODULE_MAGIC as usize as *mut rt::c_void,
            Some(finalize_module),
        );
        run_in_store(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
            TEST_BODY_ITERATIONS,
        );
        {
            rt::scoped!(unique_ptr<Store, destroyer>, store2 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest)));
            run_in_store(store2.get(), WasmCapiTest::wire_bytes(this as *mut WasmCapiTest), TEST_BODY_ITERATIONS);
        }
        run_in_store(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::wire_bytes(this as *mut WasmCapiTest),
            TEST_BODY_ITERATIONS,
        );
        WasmCapiTest::shutdown(this as *mut WasmCapiTest);
        // Verify that (1) all finalizers were called, and (2) they passed the
        // correct host data: the loop above sets {i} as data, and the finalizer
        // callbacks add them all up, so the expected value after three rounds is
        // 3 * sum([0, 1, ..., kIterations - 1]), which per Gauss's formula is:
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"g_instances_finalized".as_ptr(),
                c"kExpected".as_ptr(),
                G_INSTANCES_FINALIZED.p(),
                TEST_BODY_EXPECTED_STATIC.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // There are two functions per iteration.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"g_functions_finalized".as_ptr(),
                c"kExpected".as_ptr(),
                G_FUNCTIONS_FINALIZED.p(),
                TEST_BODY_EXPECTED_STATIC.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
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
                c"g_foreigns_finalized".as_ptr(),
                c"kExpected".as_ptr(),
                G_FOREIGNS_FINALIZED.p(),
                TEST_BODY_EXPECTED_STATIC.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        96,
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
                c"g_modules_finalized".as_ptr(),
                c"4 * kModuleMagic".as_ptr(),
                G_MODULES_FINALIZED.p(),
                &(4 * MODULE_MAGIC),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        97,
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
        rt::temp!(t_4, UniquePtrWasmCapiTestInstanceFinalizationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstanceFinalization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                69,
            ),
            UniquePtrWasmCapiTestInstanceFinalizationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestInstanceFinalizationTest>>(TestFactoryImplVtable::<WasmCapiTestInstanceFinalizationTest>::new_wasm_capi_test_instance_finalization_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_ITERATIONS: i32 = 10;

/// Verify that (1) all finalizers were called, and (2) they passed the
/// correct host data: the loop above sets {i} as data, and the finalizer
/// callbacks add them all up, so the expected value after three rounds is
/// 3 * sum([0, 1, ..., kIterations - 1]), which per Gauss's formula is:
pub const TEST_BODY_EXPECTED: i32 = 3 * (TEST_BODY_ITERATIONS * (TEST_BODY_ITERATIONS - 1) / 2);

pub static TEST_BODY_EXPECTED_STATIC: rt::Const<i32> = rt::Const::new(TEST_BODY_EXPECTED);

impl WasmCapiTestInstanceFinalizationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestInstanceFinalizationTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestInstanceFinalizationTest),
    pub delete: unsafe fn(*mut WasmCapiTestInstanceFinalizationTest),
    pub set_up: unsafe fn(*mut WasmCapiTestInstanceFinalizationTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestInstanceFinalizationTest),
    pub test_body: unsafe fn(*mut WasmCapiTestInstanceFinalizationTest),
    pub setup: unsafe fn(*mut WasmCapiTestInstanceFinalizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTestInstanceFinalizationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTestInstanceFinalizationTestVtable {
        destroy: WasmCapiTestInstanceFinalizationTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTestInstanceFinalizationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCapiTestInstanceFinalizationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn capi_function(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    let offset = env as usize as i32;
    {
        rt::temp!(t, Val);
        Val::i32_with_x(t.p(), offset.wrapping_add(Val::i32(vec::<Val>::index_const(args, 0))));
        let a = t.live();
        Val::assign_move(vec::<Val>::index(results, 0), a);
    }
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub static G_HOST_DATA_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_CAPI_FUNCTION_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn finalize_capi_function(data: *mut rt::c_void) {
    let value = data as usize as i32;
    *G_CAPI_FUNCTION_FINALIZED.p() = (*G_CAPI_FUNCTION_FINALIZED.p()).wrapping_add(value);
}

pub unsafe fn finalize_host_data(data: *mut rt::c_void) {
    *G_HOST_DATA_FINALIZED.p() = (*G_HOST_DATA_FINALIZED.p()).wrapping_add(data as usize as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestCapiFunctionLifetimesTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestCapiFunctionLifetimesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let func_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            WasmCapiTest::wasm_i_i_sig(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        WasmModuleBuilder::export_imported_function(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            func_index as i32,
        );
        WasmCapiTest::compile(this as *mut WasmCapiTest);
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = unique_ptr::<Instance, destroyer>::new());
        let host_data = 1234usize as *mut rt::c_void;
        let mut base_summand: i32 = 1000;
        {
            // Test that the own<> pointers for Func and FuncType can go out of scope
            // without affecting the ability of the Func to be called later.
            rt::scoped!(unique_ptr<FuncType, destroyer>, capi_func_type = {
                rt::temp!(t, unique_ptr<ValType, destroyer>);
                rt::temp!(t_3, VecValType);
                rt::temp!(t_4, unique_ptr<ValType, destroyer>);
                rt::temp!(t_2, VecValType);
                VecValType::make_with_args(t_3.p(), {
                    *t.p() = ValType::make(ValKind::I32);
                    t.live()
                });
                FuncType::make(t_3.live(), {
                    VecValType::make_with_args(t_2.p(), {
                        *t_4.p() = ValType::make(ValKind::I32);
                        t_4.live()
                    });
                    t_2.live()
                })
            });
            rt::scoped!(unique_ptr<Func, destroyer>, capi_func = Func::make_with_env(WasmCapiTest::store(this as *mut WasmCapiTest), capi_func_type.get(), Some(capi_function), base_summand as usize as *mut rt::c_void, None));
            let mut imports = rt::room!(vec<*mut Extern>);
            vec::<*mut Extern>::make_with_args_extern(&raw mut imports, capi_func.get());
            let _imports = rt::guard(&raw mut imports);
            unique_ptr::<Instance, destroyer>::assign_move::<(), ()>(
                &raw mut instance,
                &mut rt::scoped(Instance::make(
                    WasmCapiTest::store(this as *mut WasmCapiTest),
                    WasmCapiTest::module(this as *mut WasmCapiTest),
                    &raw const imports,
                    std::ptr::null_mut::<unique_ptr<Trap, destroyer>>(),
                ))
                .0,
            );
            // TODO(jkummerow): It may or may not be desirable to be able to set
            // host data even here and have it survive the import/export dance.
            // We are awaiting resolution of the discussion at:
            // https://github.com/WebAssembly/wasm-c-api/issues/100
        }
        {
            rt::object!(VecExtern, exports = Instance::exports(instance.arrow()));
            let exported_func = Extern::func((*VecExtern::index(exports, 0)).arrow());
            let arg: i32 = 123;
            let mut args = rt::room!(vec<Val>);
            {
                rt::temp!(t, Val);
                Val::i32_with_x(t.p(), arg);
                vec::<Val>::make_with_args(&raw mut args, t.live());
            }
            let _args = rt::guard(&raw mut args);
            let mut results = rt::room!(vec<Val>);
            vec::<Val>::make_uninitialized(&raw mut results, 1);
            let _results = rt::guard(&raw mut results);
            &mut rt::scoped(Func::call(exported_func, &raw const args, &raw mut results)).0
                as *mut unique_ptr<Trap, destroyer>;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"base_summand + kArg".as_ptr(),
                    c"results[0].i32()".as_ptr(),
                    &base_summand.wrapping_add(arg),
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
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Host data should survive destruction of the own<> pointer.
            Ref::set_host_info(exported_func as *mut Ref, host_data, None);
        }
        {
            rt::object!(VecExtern, exports = Instance::exports(instance.arrow()));
            let exported_func = Extern::func((*VecExtern::index(exports, 0)).arrow());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_void_void_3(
                    &raw mut gtest_ar,
                    c"kHostData".as_ptr(),
                    c"exported_func->get_host_info()".as_ptr(),
                    &raw const host_data,
                    &Ref::get_host_info(exported_func as *const Ref),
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
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Test that a Func can have its own internal metadata, an {env}, and
        // separate {host info}, without any of that interfering with each other.
        *G_HOST_DATA_FINALIZED.p() = 0;
        *G_CAPI_FUNCTION_FINALIZED.p() = 0;
        base_summand = 23;
        let finalizer_data: i32 = 345;
        {
            rt::scoped!(unique_ptr<FuncType, destroyer>, capi_func_type = {
                rt::temp!(t, unique_ptr<ValType, destroyer>);
                rt::temp!(t_2, VecValType);
                rt::temp!(t_3, unique_ptr<ValType, destroyer>);
                rt::temp!(t_4, VecValType);
                VecValType::make_with_args(t_2.p(), {
                    *t.p() = ValType::make(ValKind::I32);
                    t.live()
                });
                FuncType::make(t_2.live(), {
                    VecValType::make_with_args(t_4.p(), {
                        *t_3.p() = ValType::make(ValKind::I32);
                        t_3.live()
                    });
                    t_4.live()
                })
            });
            rt::scoped!(unique_ptr<Func, destroyer>, capi_func = Func::make_with_env(WasmCapiTest::store(this as *mut WasmCapiTest), capi_func_type.get(), Some(capi_function), base_summand as usize as *mut rt::c_void, Some(finalize_capi_function)));
            Ref::set_host_info(
                capi_func.arrow() as *mut Ref,
                finalizer_data as usize as *mut rt::c_void,
                Some(finalize_host_data),
            );
            let arg: i32 = 19;
            let mut args = rt::room!(vec<Val>);
            {
                rt::temp!(t, Val);
                Val::i32_with_x(t.p(), arg);
                vec::<Val>::make_with_args(&raw mut args, t.live());
            }
            let _args = rt::guard(&raw mut args);
            let mut results = rt::room!(vec<Val>);
            vec::<Val>::make_uninitialized(&raw mut results, 1);
            let _results = rt::guard(&raw mut results);
            &mut rt::scoped(Func::call(capi_func.arrow(), &raw const args, &raw mut results)).0
                as *mut unique_ptr<Trap, destroyer>;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"base_summand + kArg".as_ptr(),
                    c"results[0].i32()".as_ptr(),
                    &base_summand.wrapping_add(arg),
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
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            181,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        unique_ptr::<Instance, destroyer>::reset_ptr_7(&raw mut instance, std::ptr::null_mut::<Instance>());
        WasmCapiTest::shutdown(this as *mut WasmCapiTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"base_summand".as_ptr(),
                c"g_capi_function_finalized".as_ptr(),
                &raw const base_summand,
                G_CAPI_FUNCTION_FINALIZED.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        185,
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
                c"kFinalizerData".as_ptr(),
                c"g_host_data_finalized".as_ptr(),
                &raw const finalizer_data,
                G_HOST_DATA_FINALIZED.p(),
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
                        c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_capi_function_lifetimes_test_test_info() {
    *WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestCapiFunctionLifetimesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CapiFunctionLifetimes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/finalize.cc".as_ptr(),
                122,
            ),
            UniquePtrWasmCapiTestCapiFunctionLifetimesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestCapiFunctionLifetimesTest>>(TestFactoryImplVtable::<WasmCapiTestCapiFunctionLifetimesTest>::new_wasm_capi_test_capi_function_lifetimes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestCapiFunctionLifetimesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestCapiFunctionLifetimesTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestCapiFunctionLifetimesTest),
    pub delete: unsafe fn(*mut WasmCapiTestCapiFunctionLifetimesTest),
    pub set_up: unsafe fn(*mut WasmCapiTestCapiFunctionLifetimesTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestCapiFunctionLifetimesTest),
    pub test_body: unsafe fn(*mut WasmCapiTestCapiFunctionLifetimesTest),
    pub setup: unsafe fn(*mut WasmCapiTestCapiFunctionLifetimesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTestCapiFunctionLifetimesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTestCapiFunctionLifetimesTestVtable {
        destroy: WasmCapiTestCapiFunctionLifetimesTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTestCapiFunctionLifetimesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCapiTestCapiFunctionLifetimesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
