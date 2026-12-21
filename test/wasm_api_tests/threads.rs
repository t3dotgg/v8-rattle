// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/threads.cc

use std::ptr;
use crate::imports::join;
use crate::include::cppgc::common::StackStartScope;
use crate::include::v8_internal::KB;
use crate::lib::chrono::microseconds;
use crate::lib::memory::{
    UniquePtrWasmCapiTestMultiStoresOneThreadTest, UniquePtrWasmCapiTestThreadsTest, allocator, make_unique, unique_ptr,
};
use crate::lib::mutex::mutex;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::{sleep_for, thread};
use crate::src::base::platform::platform::Stack;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::{ValueType, WASM_I32};
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_FUNCTION, EXPR_GLOBAL_GET};
use crate::test_::common::copies::lib::mutex::lock_guard;
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_ne,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    Engine, Extern, Func, FuncType, Global, GlobalType, Instance, Module, Mutability, Shared, Store, Trap, Val,
    ValKind, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub const NUM_THREADS: i32 = 10;

pub const ITERATIONS_PER_THREAD: i32 = 3;

pub static G_TRACES: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn callback(
    env: Ptr<rt::c_void>,
    args: Ptr<vec<Val>>,
    results: Ptr<vec<Val>>,
) -> unique_ptr<Trap, destroyer> {
    rt::object!(lock = lock_guard::construct(env.cast()));
    let v = args.index(0).i32();
    *G_TRACES.p().m() = (*G_TRACES.p()).wrapping_add(v);
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn callback_plain(
    p0: *mut rt::c_void,
    p1: *const vec<Val>,
    p2: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    callback(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn main_(engine: Ptr<Engine>, shared: Ptr<Shared>, mutex: Ptr<mutex>, id: i32) {
    rt::object!(stack_start_scope = StackStartScope::construct(Ptr::new(rt::frame_address())));
    rt::scoped!(unique_ptr<Store, destroyer>, store = Store::make(engine));
    // The physical stack size for std::thread on macOS is 512KB.
    // We set V8's stack limit to the maximum possible size that fits:
    // 512KB minus the safety margin.
    let isolate = store.get().cast::<StoreImpl>().isolate();
    let stack_start = Stack::get_stack_start().to_usize();
    let limit = stack_start.wrapping_sub((512 * KB) as usize).wrapping_add((40 * KB) as usize);
    isolate.set_stack_limit(limit);
    rt::scoped!(unique_ptr<Module, destroyer>, module = Module::obtain(store.get(), shared));
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut module.get()),
        Module,
        c"module.get()",
        c"../../test/wasm-api-tests/threads.cc",
        44
    );
    for _ in 0..ITERATIONS_PER_THREAD {
        sleep_for::<_, 1000000, 1000, 1000>(microseconds::from_i32(100));
        // Create imports.
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::scoped!(unique_ptr<ValType, destroyer>, t = ValType::make(ValKind::I32));
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make_with_arg(t.p()));
            rt::object!(t_3 = vec::<unique_ptr<ValType, destroyer>>::make());
            FuncType::make(t_2, t_3)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, func = Func::make_with_env(store.get(), func_type.get(), Some(callback_plain), mutex.cast(), None));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, global_type = GlobalType::make(Ptr::to(&mut rt::scoped(ValType::make(ValKind::I32)).0), Mutability::CONST));
        rt::scoped!(unique_ptr<Global, destroyer>, global = {
            let a = store.get();
            let a_2 = global_type.get();
            rt::object!(t = Val::i32_with_i32(id));
            Global::make(a, a_2, t)
        });
        // Instantiate and run.
        // With the current implementation of the WasmModuleBuilder, global
        // imports always come before function imports, regardless of the
        // order of builder()->Add*import() calls below.
        rt::object!(vec<Ptr<Extern>>, mut imports = vec::<Ptr<Extern>>::make_with_args::<Global>(global.get(), func.get()));
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(store.get(), module.get(), imports.p(), Ptr::null()));
        rt::object!(vec<unique_ptr<Extern, destroyer>>, exports = instance.exports());
        let run_func = exports.index_mut(0).func_mut();
        rt::object!(mut rets = vec::<Val>::make_uninitialized(0));
        rt::object!(mut args = vec::<Val>::make_uninitialized(0));
        Ptr::to(&mut rt::scoped(run_func.call(args.p(), rets.p())).0);
    }
}

pub unsafe fn main_plain(p0: *mut Engine, p1: *mut Shared, p2: *mut mutex, p3: i32) {
    main_(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestThreadsTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestThreadsTest, base: WasmCapiTest);

impl WasmCapiTestThreadsTest {
    pub unsafe fn test_body(&self) {
        // Create module.
        let mut i32_type: [ValueType; 1] = [WASM_I32.to_value_type()];
        let mut param_i32 = FunctionSig::new(0, 1, i32_type.p().cast());
        let callback_index = self.builder().add_import_function_sig(
            string_view::of(c"callback"),
            param_i32.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        let global_index = self.builder().add_global_import(
            string_view::of(c"id"),
            WASM_I32.to_value_type(),
            false,
            string_view::new(),
            ImportEncoding::Regular,
        );
        let mut code: [u8; 4] =
            [EXPR_GLOBAL_GET as u8, global_index as u8, EXPR_CALL_FUNCTION as u8, callback_index as u8];
        let mut empty_sig = FunctionSig::new(0, 0, Ptr::null());
        self.add_exported_function(string_view::of(c"run"), code.p().cast(), rt::len(code.p()), empty_sig.p());
        self.compile();
        rt::scoped!(unique_ptr<Shared, destroyer>, shared = self.module().share());
        // Spawn threads.
        *G_TRACES.p().m() = 0;
        let mut mutex = mutex::new();
        rt::local!(threads, [thread; NUM_THREADS as usize]);
        rt::construct_array(threads.cast::<thread>(), rt::len(threads), |e_1| *e_1.m() = thread::new());
        let _threads = rt::guard(threads);
        let mut i: i32 = 0;
        while i < NUM_THREADS {
            {
                let mut t = rt::room!(Ptr<Engine>);
                let mut t_3 = rt::room!(Ptr<Shared>);
                let mut t_4 = rt::room!(Ptr<mutex>);
                rt::object!(
                    t_2 = thread::construct_fn(
                        Some(main_plain),
                        {
                            t = self.engine();
                            t.p()
                        },
                        {
                            t_3 = shared.get();
                            t_3.p()
                        },
                        {
                            t_4 = mutex.p();
                            t_4.p()
                        },
                        i.p()
                    )
                );
                threads.cast::<thread>().offset(i as isize).assign_move(t_2);
            }
            i = i.wrapping_add(1);
        }
        for i in 0..NUM_THREADS {
            join(threads.cast::<thread>().offset(i as isize).raw());
        }
        // Each thread in each iteration adds its ID to {traces}, so in the end
        // we expect ITERATIONS_PER_THREAD * sum([0, ..., NUM_THREADS-1]).
        // Per Gauss:
        let expected = ITERATIONS_PER_THREAD * (NUM_THREADS - 1) * NUM_THREADS / 2;
        expect_eq_2!(
            expected.p(),
            G_TRACES.p(),
            i32,
            i32,
            c"kExpected",
            c"g_traces",
            c"../../test/wasm-api-tests/threads.cc",
            103
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Threads".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/threads.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    74,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/threads.cc".p(), 74),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/threads.cc".p(),
                74,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestThreadsTest>(TestFactoryImpl::<
                    WasmCapiTestThreadsTest,
                >::new_wasm_capi_test_threads_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestThreadsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_THREADS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestThreadsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestThreadsTest),
    pub delete: unsafe fn(*mut WasmCapiTestThreadsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestThreadsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestThreadsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestThreadsTest),
    pub setup: unsafe fn(*mut WasmCapiTestThreadsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_THREADS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestThreadsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCapiTestThreadsTestVtable {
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
pub struct WasmCapiTestMultiStoresOneThreadTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestMultiStoresOneThreadTest, base: WasmCapiTest);

impl WasmCapiTestMultiStoresOneThreadTest {
    pub unsafe fn test_body(&self) {
        // These Stores intentionally have overlapping, but non-nested lifetimes.
        rt::scoped!(unique_ptr<Store, destroyer>, store1 = Store::make(self.engine()));
        rt::scoped!(unique_ptr<Store, destroyer>, store2 = Store::make(self.engine()));
        rt::scoped!(unique_ptr<Store, destroyer>, store3 = Store::make(self.engine()));
        store1.reset(Ptr::null());
        store2.reset(Ptr::null());
        store3.reset(Ptr::null());
    }
}

pub static WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_multi_stores_one_thread_test_test_info() {
    *WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultiStoresOneThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/wasm-api-tests/threads.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_wasm_capi_test(), SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(c"../../test/wasm-api-tests/threads.cc".p(), 106), SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(c"../../test/wasm-api-tests/threads.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestMultiStoresOneThreadTest>(TestFactoryImpl::<WasmCapiTestMultiStoresOneThreadTest>::new_wasm_capi_test_multi_stores_one_thread_test())).0).release().cast())
    };
}

impl WasmCapiTestMultiStoresOneThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMultiStoresOneThreadTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestMultiStoresOneThreadTest),
    pub delete: unsafe fn(*mut WasmCapiTestMultiStoresOneThreadTest),
    pub set_up: unsafe fn(*mut WasmCapiTestMultiStoresOneThreadTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestMultiStoresOneThreadTest),
    pub test_body: unsafe fn(*mut WasmCapiTestMultiStoresOneThreadTest),
    pub setup: unsafe fn(*mut WasmCapiTestMultiStoresOneThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTestMultiStoresOneThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCapiTestMultiStoresOneThreadTestVtable {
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
