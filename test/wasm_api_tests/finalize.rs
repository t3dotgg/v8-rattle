// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/finalize.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWasmCapiTestCapiFunctionLifetimesTest, UniquePtrWasmCapiTestInstanceFinalizationTest, allocator,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::vector::Vector;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{EXPR_LOCAL_GET, EXPR_RETURN};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_unique_ptr, expect_eq,
    expect_eq_2, expect_ne,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    Extern, Foreign, Func, FuncType, Instance, Module, Name, Store, Trap, Val, ValKind, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub static G_INSTANCES_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_FUNCTIONS_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_FOREIGNS_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_MODULES_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub const MODULE_MAGIC: i32 = 42;

pub unsafe fn finalize_instance(data: Ptr<rt::c_void>) {
    let iteration = data.raw() as usize as i32;
    *G_INSTANCES_FINALIZED.p().m() = (*G_INSTANCES_FINALIZED.p()).wrapping_add(iteration);
}

pub unsafe fn finalize_instance_plain(p0: *mut rt::c_void) { finalize_instance(Ptr::new(p0)) }

pub unsafe fn finalize_function(data: Ptr<rt::c_void>) {
    let iteration = data.raw() as usize as i32;
    *G_FUNCTIONS_FINALIZED.p().m() = (*G_FUNCTIONS_FINALIZED.p()).wrapping_add(iteration);
}

pub unsafe fn finalize_function_plain(p0: *mut rt::c_void) { finalize_function(Ptr::new(p0)) }

pub unsafe fn finalize_foreign(data: Ptr<rt::c_void>) {
    let iteration = data.raw() as usize as i32;
    *G_FOREIGNS_FINALIZED.p().m() = (*G_FOREIGNS_FINALIZED.p()).wrapping_add(iteration);
}

pub unsafe fn finalize_foreign_plain(p0: *mut rt::c_void) { finalize_foreign(Ptr::new(p0)) }

pub unsafe fn finalize_module(data: Ptr<rt::c_void>) {
    *G_MODULES_FINALIZED.p().m() = (*G_MODULES_FINALIZED.p()).wrapping_add(data.raw() as usize as i32);
}

pub unsafe fn finalize_module_plain(p0: *mut rt::c_void) { finalize_module(Ptr::new(p0)) }

pub unsafe fn run_in_store(store: Ptr<Store>, wire_bytes: Vector<u8>, iterations: i32) {
    rt::object!(mut binary = Name::make_with_size(wire_bytes.size(), wire_bytes.begin().cast()));
    rt::scoped!(unique_ptr<Module, destroyer>, module = Module::make(store, binary.p()));
    module.set_host_info(Ptr::new(MODULE_MAGIC as usize as *mut rt::c_void), Some(finalize_module_plain));
    let mut iteration: i32 = 0;
    while iteration < iterations {
        {
            let finalizer_data = Ptr::new(iteration as usize as *mut rt::c_void);
            rt::object!(mut imports = vec::<Ptr<Extern>>::make_uninitialized(0));
            rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(store, module.get(), imports.p(), Ptr::null()));
            expect_ne!(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut instance.get()),
                Instance,
                c"instance.get()",
                c"../../test/wasm-api-tests/finalize.cc",
                51
            );
            instance.set_host_info(finalizer_data, Some(finalize_instance_plain));
            rt::scoped!(unique_ptr<Func, destroyer>, func = {
                rt::object!(vec<unique_ptr<Extern, destroyer>>, t = instance.exports());
                t.index_mut(0).func_mut().copy()
            });
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_unique_ptr::<Func>(c"func".p(), c"nullptr".p(), func.p(), Ptr::to(&mut Ptr::null())));
                if !gtest_ar.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/wasm-api-tests/finalize.cc".p(),
                                55,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                    return;
                }
            }
            func.set_host_info(finalizer_data, Some(finalize_function_plain));
            let mut args = rt::room!(vec<Val>);
            {
                rt::object!(t = Val::i32_with_i32(iteration));
                vec::make_with_arg(args.p(), t);
            }
            let _args = rt::guard(args.p());
            rt::object!(mut results = vec::<Val>::make_uninitialized(1));
            Ptr::to(&mut rt::scoped(func.call(args.p(), results.p())).0);
            expect_eq!(
                iteration.p(),
                Ptr::to(&mut results.index_mut(0).i32()),
                i32,
                i32,
                c"iteration",
                c"results[0].i32()",
                c"../../test/wasm-api-tests/finalize.cc",
                60
            );
            rt::scoped!(unique_ptr<Foreign, destroyer>, foreign = Foreign::make(store));
            foreign.set_host_info(finalizer_data, Some(finalize_foreign_plain));
        }
        iteration = iteration.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestInstanceFinalizationTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestInstanceFinalizationTest, base: WasmCapiTest);

impl WasmCapiTestInstanceFinalizationTest {
    pub unsafe fn test_body(&self) {
        // Add a dummy function: f(x) { return x; }
        let mut code: [u8; 3] = [EXPR_LOCAL_GET as u8, 0, EXPR_RETURN as u8];
        self.add_exported_function(string_view::of(c"f"), code.p().cast(), rt::len(code.p()), self.wasm_i_i_sig());
        self.compile();
        *G_INSTANCES_FINALIZED.p().m() = 0;
        *G_FUNCTIONS_FINALIZED.p().m() = 0;
        *G_FOREIGNS_FINALIZED.p().m() = 0;
        *G_MODULES_FINALIZED.p().m() = 0;
        self.module().set_host_info(Ptr::new(MODULE_MAGIC as usize as *mut rt::c_void), Some(finalize_module_plain));
        run_in_store(self.store(), self.wire_bytes(), TEST_BODY_ITERATIONS);
        {
            rt::scoped!(unique_ptr<Store, destroyer>, store2 = Store::make(self.engine()));
            run_in_store(store2.get(), self.wire_bytes(), TEST_BODY_ITERATIONS);
        }
        run_in_store(self.store(), self.wire_bytes(), TEST_BODY_ITERATIONS);
        self.shutdown();
        // Verify that (1) all finalizers were called, and (2) they passed the
        // correct host data: the loop above sets {i} as data, and the finalizer
        // callbacks add them all up, so the expected value after three rounds is
        // 3 * sum([0, 1, ..., kIterations - 1]), which per Gauss's formula is:
        expect_eq!(
            G_INSTANCES_FINALIZED.p(),
            TEST_BODY_EXPECTED_STATIC.p(),
            i32,
            i32,
            c"g_instances_finalized",
            c"kExpected",
            c"../../test/wasm-api-tests/finalize.cc",
            93
        );
        // There are two functions per iteration.
        expect_eq!(
            G_FUNCTIONS_FINALIZED.p(),
            TEST_BODY_EXPECTED_STATIC.p(),
            i32,
            i32,
            c"g_functions_finalized",
            c"kExpected",
            c"../../test/wasm-api-tests/finalize.cc",
            95
        );
        expect_eq!(
            G_FOREIGNS_FINALIZED.p(),
            TEST_BODY_EXPECTED_STATIC.p(),
            i32,
            i32,
            c"g_foreigns_finalized",
            c"kExpected",
            c"../../test/wasm-api-tests/finalize.cc",
            96
        );
        expect_eq_2!(
            G_MODULES_FINALIZED.p(),
            Ptr::to(&mut (4 * MODULE_MAGIC)),
            i32,
            i32,
            c"g_modules_finalized",
            c"4 * kModuleMagic",
            c"../../test/wasm-api-tests/finalize.cc",
            97
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstanceFinalization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/wasm-api-tests/finalize.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_type_id_wasm_capi_test(), SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/finalize.cc".p(), 69), SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(c"../../test/wasm-api-tests/finalize.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestInstanceFinalizationTest>(TestFactoryImpl::<WasmCapiTestInstanceFinalizationTest>::new_wasm_capi_test_instance_finalization_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmCapiTestInstanceFinalizationTestVtable {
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

pub unsafe fn capi_function(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    let offset = env.raw() as usize as i32;
    {
        rt::object!(t = Val::i32_with_i32(offset.wrapping_add(args.index(0).i32())));
        results.index_mut(0).assign_move(t);
    }
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn capi_function_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    capi_function(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static G_HOST_DATA_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub static G_CAPI_FUNCTION_FINALIZED: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn finalize_capi_function(data: Ptr<rt::c_void>) {
    let value = data.raw() as usize as i32;
    *G_CAPI_FUNCTION_FINALIZED.p().m() = (*G_CAPI_FUNCTION_FINALIZED.p()).wrapping_add(value);
}

pub unsafe fn finalize_capi_function_plain(p0: *mut rt::c_void) { finalize_capi_function(Ptr::new(p0)) }

pub unsafe fn finalize_host_data(data: Ptr<rt::c_void>) {
    *G_HOST_DATA_FINALIZED.p().m() = (*G_HOST_DATA_FINALIZED.p()).wrapping_add(data.raw() as usize as i32);
}

pub unsafe fn finalize_host_data_plain(p0: *mut rt::c_void) { finalize_host_data(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestCapiFunctionLifetimesTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestCapiFunctionLifetimesTest, base: WasmCapiTest);

impl WasmCapiTestCapiFunctionLifetimesTest {
    pub unsafe fn test_body(&self) {
        let func_index = self.builder().add_import_function_sig(
            string_view::of(c"f"),
            self.wasm_i_i_sig(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        self.builder().export_imported_function(string_view::of(c"f"), func_index as i32);
        self.compile();
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = unique_ptr::<Instance, destroyer>::new());
        let host_data = Ptr::new(1234usize as *mut rt::c_void);
        let mut base_summand: i32 = 1000;
        {
            // Test that the own<> pointers for Func and FuncType can go out of scope
            // without affecting the ability of the Func to be called later.
            rt::scoped!(unique_ptr<FuncType, destroyer>, capi_func_type = {
                rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::I32));
                rt::object!(t_3 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t.p()));
                rt::scoped!(unique_ptr<ValType, destroyer>, t_4 = ValType::make(ValKind::I32));
                rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t_4.p()));
                FuncType::make(t_3, t_2)
            });
            rt::scoped!(unique_ptr<Func, destroyer>, capi_func = Func::make_with_env(self.store(), capi_func_type.get(), Some(capi_function_plain), Ptr::new(base_summand as usize as *mut rt::c_void), None));
            rt::object!(mut imports = vec::<Ptr<Extern>>::make_with_args_func(capi_func.get()));
            instance.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(Instance::make(self.store(), self.module(), imports.p(), Ptr::null())).0,
            ));
            // TODO(jkummerow): It may or may not be desirable to be able to set
            // host data even here and have it survive the import/export dance.
            // We are awaiting resolution of the discussion at:
            // https://github.com/WebAssembly/wasm-c-api/issues/100
        }
        {
            rt::object!(vec<unique_ptr<Extern, destroyer>>, exports = instance.exports());
            let exported_func = exports.index_mut(0).func_mut();
            let arg: i32 = 123;
            let mut args = rt::room!(vec<Val>);
            {
                rt::object!(t = Val::i32_with_i32(arg));
                vec::make_with_arg(args.p(), t);
            }
            let _args = rt::guard(args.p());
            rt::object!(mut results = vec::<Val>::make_uninitialized(1));
            Ptr::to(&mut rt::scoped(exported_func.call(args.p(), results.p())).0);
            expect_eq!(
                Ptr::to(&mut base_summand.wrapping_add(arg)),
                Ptr::to(&mut results.index_mut(0).i32()),
                i32,
                i32,
                c"base_summand + kArg",
                c"results[0].i32()",
                c"../../test/wasm-api-tests/finalize.cc",
                152
            );
            // Host data should survive destruction of the own<> pointer.
            exported_func.set_host_info(host_data, None);
        }
        {
            rt::object!(vec<unique_ptr<Extern, destroyer>>, exports = instance.exports());
            let exported_func = exports.index_mut(0).func_mut();
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"kHostData".p(), c"exported_func->get_host_info()".p(), host_data.p(), Ptr::to(&mut exported_func.get_host_info())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/finalize.cc".p(),
                        159,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Test that a Func can have its own internal metadata, an {env}, and
        // separate {host info}, without any of that interfering with each other.
        *G_HOST_DATA_FINALIZED.p().m() = 0;
        *G_CAPI_FUNCTION_FINALIZED.p().m() = 0;
        base_summand = 23;
        let finalizer_data: i32 = 345;
        {
            rt::scoped!(unique_ptr<FuncType, destroyer>, capi_func_type = {
                rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::I32));
                rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t.p()));
                rt::scoped!(unique_ptr<ValType, destroyer>, t_3 = ValType::make(ValKind::I32));
                rt::object!(t_4 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t_3.p()));
                FuncType::make(t_2, t_4)
            });
            rt::scoped!(unique_ptr<Func, destroyer>, capi_func = Func::make_with_env(self.store(), capi_func_type.get(), Some(capi_function_plain), Ptr::new(base_summand as usize as *mut rt::c_void), Some(finalize_capi_function_plain)));
            capi_func
                .set_host_info(Ptr::new(finalizer_data as usize as *mut rt::c_void), Some(finalize_host_data_plain));
            let arg: i32 = 19;
            let mut args = rt::room!(vec<Val>);
            {
                rt::object!(t = Val::i32_with_i32(arg));
                vec::make_with_arg(args.p(), t);
            }
            let _args = rt::guard(args.p());
            rt::object!(mut results = vec::<Val>::make_uninitialized(1));
            Ptr::to(&mut rt::scoped(capi_func.call(args.p(), results.p())).0);
            expect_eq_2!(
                Ptr::to(&mut base_summand.wrapping_add(arg)),
                Ptr::to(&mut results.index_mut(0).i32()),
                i32,
                i32,
                c"base_summand + kArg",
                c"results[0].i32()",
                c"../../test/wasm-api-tests/finalize.cc",
                181
            );
        }
        instance.reset(Ptr::null());
        self.shutdown();
        expect_eq!(
            base_summand.p(),
            G_CAPI_FUNCTION_FINALIZED.p(),
            i32,
            i32,
            c"base_summand",
            c"g_capi_function_finalized",
            c"../../test/wasm-api-tests/finalize.cc",
            185
        );
        expect_eq_2!(
            finalizer_data.p(),
            G_HOST_DATA_FINALIZED.p(),
            i32,
            i32,
            c"kFinalizerData",
            c"g_host_data_finalized",
            c"../../test/wasm-api-tests/finalize.cc",
            186
        );
    }
}

pub static WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_capi_function_lifetimes_test_test_info() {
    *WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0), c"CapiFunctionLifetimes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/wasm-api-tests/finalize.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_type_id_wasm_capi_test(), SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/finalize.cc".p(), 122), SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(c"../../test/wasm-api-tests/finalize.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestCapiFunctionLifetimesTest>(TestFactoryImpl::<WasmCapiTestCapiFunctionLifetimesTest>::new_wasm_capi_test_capi_function_lifetimes_test())).0).release().cast())
    };
}

impl WasmCapiTestCapiFunctionLifetimesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmCapiTestCapiFunctionLifetimesTestVtable {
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
