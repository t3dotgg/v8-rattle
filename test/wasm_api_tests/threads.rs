// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/threads.cc

use crate::imports::join;
use crate::include::cppgc::common::StackStartScope;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::lib::chrono::DurationI64Micro;
use crate::lib::memory::{
    UniquePtrWasmCapiTestMultiStoresOneThreadTest, UniquePtrWasmCapiTestThreadsTest, allocator, make_unique, unique_ptr,
};
use crate::lib::mutex::mutex;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::thread::{sleep_for, thread};
use crate::src::base::platform::platform::Stack;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::{ValueType, WASM_I32};
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_FUNCTION, EXPR_GLOBAL_GET};
use crate::test_::common::copies::lib::mutex::lock_guard;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::wasm_api::wasm::{
    Engine, Extern, Func, FuncType, Global, GlobalType, Instance, Module, Mutability, Shared, Store, Trap, Val,
    ValKind, ValType, VecExtern, VecValType, destroyer, vec,
};

pub const NUM_THREADS: i32 = 10;

pub const ITERATIONS_PER_THREAD: i32 = 3;

pub static G_TRACES: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn callback(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> unique_ptr<Trap, destroyer> {
    rt::object!(lock = lock_guard::construct(env as *mut mutex));
    let v = Val::i32(vec::<Val>::index_const(args, 0));
    *G_TRACES.p() = (*G_TRACES.p()).wrapping_add(v);
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn main_(engine: *mut Engine, shared: *mut Shared, mutex: *mut mutex, id: i32) {
    rt::object!(stack_start_scope = StackStartScope::construct(rt::frame_address()));
    rt::scoped!(unique_ptr<Store, destroyer>, store = Store::make(engine));
    // The physical stack size for std::thread on macOS is 512KB.
    // We set V8's stack limit to the maximum possible size that fits:
    // 512KB minus the safety margin.
    let isolate = StoreImpl::isolate(store.get() as *const StoreImpl);
    let stack_start = Stack::get_stack_start().to_usize();
    let limit = stack_start.wrapping_sub((512 * KB) as usize).wrapping_add((40 * KB) as usize);
    Isolate::set_stack_limit(isolate, limit);
    rt::scoped!(unique_ptr<Module, destroyer>, module = Module::obtain(store.get(), shared));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_4::<Module>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"module.get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &module.get(),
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
                    c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                    44,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for _ in 0..ITERATIONS_PER_THREAD {
        sleep_for::<1000000, 1000000, 1000, 1000>(DurationI64Micro::from_i32(100));
        // Create imports.
        rt::scoped!(unique_ptr<FuncType, destroyer>, func_type = {
            rt::temp!(t, unique_ptr<ValType, destroyer>);
            rt::temp!(t_2, VecValType);
            rt::temp!(t_3, VecValType);
            VecValType::make_with_args(t_2.p(), {
                *t.p() = ValType::make(ValKind::I32);
                t.live()
            });
            FuncType::make(t_2.live(), {
                VecValType::make(t_3.p());
                t_3.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, func = Func::make_with_env(store.get(), func_type.get(), Some(callback), mutex as *mut rt::c_void, None));
        rt::scoped!(unique_ptr<GlobalType, destroyer>, global_type = GlobalType::make(&mut rt::scoped(ValType::make(ValKind::I32)).0, Mutability::CONST));
        rt::scoped!(unique_ptr<Global, destroyer>, global = {
            rt::temp!(t, Val);
            Global::make(store.get(), global_type.get(), {
                Val::i32_with_x(t.p(), id);
                t.live()
            })
        });
        // Instantiate and run.
        // With the current implementation of the WasmModuleBuilder, global
        // imports always come before function imports, regardless of the
        // order of builder()->Add*import() calls below.
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_func::<Global>(&raw mut imports, global.get(), func.get());
        let _imports = rt::guard(&raw mut imports);
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(store.get(), module.get(), &raw const imports, std::ptr::null_mut::<unique_ptr<Trap, destroyer>>()));
        rt::object!(VecExtern, exports = Instance::exports(instance.arrow()));
        let run_func = Extern::func((*VecExtern::index(exports, 0)).arrow());
        let mut rets = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut rets, 0);
        let _rets = rt::guard(&raw mut rets);
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::make_uninitialized(&raw mut args, 0);
        let _args = rt::guard(&raw mut args);
        &mut rt::scoped(Func::call(run_func, &raw const args, &raw mut rets)).0 as *mut unique_ptr<Trap, destroyer>;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestThreadsTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestThreadsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Create module.
        let mut i32_type: [ValueType; 1] = [WASM_I32.to_value_type()];
        let param_i32 = Signature::<ValueType>::new(0, 1, &raw mut i32_type as *const ValueType);
        let callback_index = WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"callback".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            &raw const param_i32,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        let global_index = WasmModuleBuilder::add_global_import(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            WASM_I32.to_value_type(),
            false,
            basic_string_view::<i8, CharTraitsI8>::new(),
            ImportEncoding::Regular,
        );
        let mut code: [u8; 4] =
            [EXPR_GLOBAL_GET as u8, global_index as u8, EXPR_CALL_FUNCTION as u8, callback_index as u8];
        let mut empty_sig = Signature::<ValueType>::new(0, 0, std::ptr::null::<ValueType>());
        WasmCapiTest::add_exported_function(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, CharTraitsI8> { __data: c"run".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            &raw mut code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut empty_sig,
        );
        WasmCapiTest::compile(this as *mut WasmCapiTest);
        rt::scoped!(unique_ptr<Shared, destroyer>, shared = Module::share(WasmCapiTest::module(this as *mut WasmCapiTest)));
        // Spawn threads.
        *G_TRACES.p() = 0;
        let mut mutex = mutex::new();
        rt::local!(threads, [thread; NUM_THREADS as usize]);
        rt::construct_array(threads as *mut thread, rt::len(threads), |e_1| *e_1 = thread::new());
        let _threads = rt::guard(threads);
        let mut i: i32 = 0;
        while i < NUM_THREADS {
            {
                let mut t = rt::room!(*mut Engine);
                let mut t_3 = rt::room!(*mut Shared);
                let mut t_4 = rt::room!(*mut mutex);
                rt::temp!(t_2, thread);
                thread::construct_fn(
                    t_2.p(),
                    Some(main_),
                    {
                        t = WasmCapiTest::engine(this as *mut WasmCapiTest);
                        &raw mut t
                    },
                    {
                        t_3 = shared.get();
                        &raw mut t_3
                    },
                    {
                        t_4 = &raw mut mutex;
                        &raw mut t_4
                    },
                    &raw mut i,
                );
                let a = t_2.live();
                thread::assign_move((threads as *mut thread).offset(i as isize), a);
            }
            i = i.wrapping_add(1);
        }
        for i in 0..NUM_THREADS {
            join((threads as *mut thread).offset(i as isize));
        }
        // Each thread in each iteration adds its ID to {traces}, so in the end
        // we expect ITERATIONS_PER_THREAD * sum([0, ..., NUM_THREADS-1]).
        // Per Gauss:
        let expected = ITERATIONS_PER_THREAD * (NUM_THREADS - 1) * NUM_THREADS / 2;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kExpected".as_ptr(),
                c"g_traces".as_ptr(),
                &raw const expected,
                G_TRACES.p(),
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
                        c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                        103,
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
        rt::temp!(t_4, UniquePtrWasmCapiTestThreadsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Threads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                74,
            ),
            UniquePtrWasmCapiTestThreadsTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<WasmCapiTestThreadsTest>>(TestFactoryImplVtable::<
                        WasmCapiTestThreadsTest,
                    >::new_wasm_capi_test_threads_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestThreadsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_THREADS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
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
        type_info: std::ptr::null(),
        slots: WasmCapiTestThreadsTestVtable {
            destroy: WasmCapiTestThreadsTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestThreadsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestThreadsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestMultiStoresOneThreadTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestMultiStoresOneThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        // These Stores intentionally have overlapping, but non-nested lifetimes.
        rt::scoped!(unique_ptr<Store, destroyer>, store1 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest)));
        rt::scoped!(unique_ptr<Store, destroyer>, store2 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest)));
        rt::scoped!(unique_ptr<Store, destroyer>, store3 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest)));
        unique_ptr::<Store, destroyer>::reset_ptr_7(&raw mut store1, std::ptr::null_mut::<Store>());
        unique_ptr::<Store, destroyer>::reset_ptr_7(&raw mut store2, std::ptr::null_mut::<Store>());
        unique_ptr::<Store, destroyer>::reset_ptr_7(&raw mut store3, std::ptr::null_mut::<Store>());
    }
}

pub static WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_capi_test_multi_stores_one_thread_test_test_info() {
    *WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestMultiStoresOneThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultiStoresOneThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                106,
            ),
            UniquePtrWasmCapiTestMultiStoresOneThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestMultiStoresOneThreadTest>>(TestFactoryImplVtable::<WasmCapiTestMultiStoresOneThreadTest>::new_wasm_capi_test_multi_stores_one_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestMultiStoresOneThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr =
            &raw const WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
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
    type_info: std::ptr::null(),
    slots: WasmCapiTestMultiStoresOneThreadTestVtable {
        destroy: WasmCapiTestMultiStoresOneThreadTest::destroy,
        delete: |p0| unsafe {
            WasmCapiTestMultiStoresOneThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmCapiTestMultiStoresOneThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
