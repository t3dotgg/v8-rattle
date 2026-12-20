// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/threads.cc

use crate::imports::join;
use crate::include::cppgc::common::StackStartScope;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::lib::__chrono::duration::microseconds;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_65be, unique_ptr_6e88};
use crate::lib::__mutex::lock_guard::lock_guard_mutex;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::this_thread::sleep_for;
use crate::lib::__thread::thread::thread;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform::Stack;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::c_api::StoreImpl;
use crate::src::wasm::value_type::{ValueType, kWasmI32};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{kExprCallFunction, kExprGlobalGet};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::wasm_api::wasm::{
    Engine, Extern, Func, FuncType, Global, GlobalType, Instance, Module, Shared_Module, Store, Trap, Val, ValType,
    destroyer, mutability, val_kind, vec, vec_unique_ptr_Extern_destroyer, vec_unique_ptr_ValType_destroyer,
};

pub const kNumThreads: i32 = 10;

pub const kIterationsPerThread: i32 = 3;

pub static g_traces: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn Callback(
    env: *mut rt::c_void,
    args: *const vec<Val>,
    results: *mut vec<Val>,
) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    rt::local!(lock, lock_guard_mutex);
    lock_guard_mutex::ctor(lock, env as *mut mutex);
    let _lock = rt::guard(lock);
    let v_1 = Val::i32__const(vec::<Val>::wasm_op_index_usize_const_964e9(args, 0));
    *g_traces.p() = (*g_traces.p()).wrapping_add(v_1);
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

pub unsafe fn Main(engine: *mut Engine, shared: *mut Shared_Module, mutex: *mut mutex, id: i32) {
    rt::local!(stack_start_scope, StackStartScope);
    StackStartScope::ctor(stack_start_scope, rt::frame_address());
    let _stack_start_scope = rt::guard(stack_start_scope);
    let mut store = Store::make(engine);
    let _store = rt::guard(&raw mut store);
    // The physical stack size for std::thread on macOS is 512KB.
    // We set V8's stack limit to the maximum possible size that fits:
    // 512KB minus the safety margin.
    let isolate = StoreImpl::isolate(store.get() as *const StoreImpl);
    let stack_start = Stack::GetStackStart().to_usize();
    let limit = stack_start.wrapping_sub((512 * KB) as usize).wrapping_add((40 * KB) as usize);
    Isolate::SetStackLimit(isolate, limit);
    let mut module = Module::obtain(store.get(), shared);
    let _module = rt::guard(&raw mut module);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5::<Module>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"module.get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &module.get(),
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
                    c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                    44,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    for _ in 0..kIterationsPerThread {
        sleep_for::<1000000, 1000000, 1000, 1000>(microseconds::new_i32_ref(100));
        // Create imports.
        let mut func_type: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_6, __Cr_unique_ptr_3dab3<ValType, destroyer>);
            rt::temp!(t_4, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_5, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::make_unique_ptr_ValType_destroyer(t_4.p(), {
                *t_6.p() = ValType::make(val_kind::I32);
                t_6.live()
            });
            FuncType::make(t_4.live(), {
                vec_unique_ptr_ValType_destroyer::wasm_make_096d5(t_5.p());
                t_5.live()
            })
        };
        let _func_type = rt::guard(&raw mut func_type);
        let mut func =
            Func::make_void_ptr(store.get(), func_type.get(), Some(Callback), mutex as *mut rt::c_void, None);
        let _func = rt::guard(&raw mut func);
        let mut global_type = GlobalType::make(&mut rt::scoped(ValType::make(val_kind::I32)).0, mutability::CONST);
        let _global_type = rt::guard(&raw mut global_type);
        let mut global: __Cr_unique_ptr_3dab3<Global, destroyer> = {
            rt::temp!(t_7, Val);
            Global::make(store.get(), global_type.get(), {
                Val::i32_(t_7.p(), id);
                t_7.live()
            })
        };
        let _global = rt::guard(&raw mut global);
        // Instantiate and run.
        // With the current implementation of the WasmModuleBuilder, global
        // imports always come before function imports, regardless of the
        // order of builder()->Add*Import() calls below.
        let mut imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_T::<Global>(&raw mut imports, global.get(), func.get());
        let _imports = rt::guard(&raw mut imports);
        let mut instance = Instance::make(
            store.get(),
            module.get(),
            &raw const imports,
            std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
        );
        let _instance = rt::guard(&raw mut instance);
        rt::local!(exports, vec_unique_ptr_Extern_destroyer);
        Instance::exports(exports, instance.op_arrow());
        let _exports = rt::guard(exports);
        let run_func =
            Extern::func((*vec_unique_ptr_Extern_destroyer::wasm_op_index_usize_9cb95(exports, 0)).op_arrow());
        let mut rets = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut rets, 0);
        let _rets = rt::guard(&raw mut rets);
        let mut args = rt::room!(vec<Val>);
        vec::<Val>::wasm_make_uninitialized_usize_b94ff(&raw mut args, 0);
        let _args = rt::guard(&raw mut args);
        &mut rt::scoped(Func::call(run_func, &raw const args, &raw mut rets)).0
            as *mut __Cr_unique_ptr_3dab3<Trap, destroyer>;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Threads_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Threads_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Threads_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Threads_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Threads_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Threads_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Threads_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Threads_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Threads_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Threads_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Threads_Test_vtable {
            destroy: WasmCapiTest_Threads_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Threads_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Threads_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Threads_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Create module.
        let mut i32_type: [ValueType; 1] = [kWasmI32.to_ValueType()];
        let param_i32 = Signature::<ValueType>::new(0, 1, &raw mut i32_type as *const ValueType);
        let callback_index = WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"callback".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            &raw const param_i32,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        let global_index = WasmModuleBuilder::AddGlobalImport(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"id".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            kWasmI32.to_ValueType(),
            false,
            basic_string_view::<i8, char_traits_i8>::new(),
            wasm_module_builder_import_encoding::kRegular,
        );
        let mut code: [u8; 4] =
            [kExprGlobalGet as u8, global_index as u8, kExprCallFunction as u8, callback_index as u8];
        let mut empty_sig = Signature::<ValueType>::new(0, 0, std::ptr::null::<ValueType>());
        WasmCapiTest::AddExportedFunction(
            this as *mut WasmCapiTest,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"run".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            &raw mut code as *mut u8,
            size_of::<[u8; 4]>(),
            &raw mut empty_sig,
        );
        WasmCapiTest::Compile(this as *mut WasmCapiTest);
        let mut shared = Module::share(WasmCapiTest::module(this as *mut WasmCapiTest));
        let _shared = rt::guard(&raw mut shared);
        // Spawn threads.
        *g_traces.p() = 0;
        let mut mutex = mutex::new();
        rt::local!(threads, [thread; kNumThreads as usize]);
        rt::construct_array(threads as *mut thread, rt::len(threads), |e_1| *e_1 = thread::new());
        let _threads = rt::guard(threads);
        let mut i: i32 = 0;
        while i < kNumThreads {
            {
                let mut t_4 = rt::room!(*mut Engine);
                let mut t_5 = rt::room!(*mut Shared_Module);
                let mut t_6 = rt::room!(*mut mutex);
                rt::temp!(t_2, thread);
                thread::ctor_fn_ref_f1b3(
                    t_2.p(),
                    Some(Main),
                    {
                        t_4 = WasmCapiTest::engine(this as *mut WasmCapiTest);
                        &raw mut t_4
                    },
                    {
                        t_5 = shared.get();
                        &raw mut t_5
                    },
                    {
                        t_6 = &raw mut mutex;
                        &raw mut t_6
                    },
                    &raw mut i,
                );
                let a_3 = t_2.live();
                thread::op_assign((threads as *mut thread).offset(i as isize), a_3);
            }
            i = i.wrapping_add(1);
        }
        for i in 0..kNumThreads {
            join((threads as *mut thread).offset(i as isize));
        }
        // Each thread in each iteration adds its ID to {traces}, so in the end
        // we expect kIterationsPerThread * sum([0, ..., kNumThreads-1]).
        // Per Gauss:
        let kExpected = kIterationsPerThread * (kNumThreads - 1) * kNumThreads / 2;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kExpected".as_ptr(),
                c"g_traces".as_ptr(),
                &raw const kExpected,
                g_traces.p(),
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
                        c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Threads_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Threads_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Threads_Test_test_info_() {
    *WasmCapiTest_Threads_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Threads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                74,
            ),
            unique_ptr_65be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Threads_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Threads_Test,
                >::internal_new_1eb7e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Threads_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_MultiStoresOneThread_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_MultiStoresOneThread_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_MultiStoresOneThread_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_MultiStoresOneThread_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_MultiStoresOneThread_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_MultiStoresOneThread_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_MultiStoresOneThread_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_MultiStoresOneThread_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_MultiStoresOneThread_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCapiTest_MultiStoresOneThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCapiTest_MultiStoresOneThread_Test_vtable {
        destroy: WasmCapiTest_MultiStoresOneThread_Test::dtor,
        delete: |p0| unsafe {
            WasmCapiTest_MultiStoresOneThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmCapiTest_MultiStoresOneThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCapiTest_MultiStoresOneThread_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // These Stores intentionally have overlapping, but non-nested lifetimes.
        let mut store1 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest));
        let _store1 = rt::guard(&raw mut store1);
        let mut store2 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest));
        let _store2 = rt::guard(&raw mut store2);
        let mut store3 = Store::make(WasmCapiTest::engine(this as *mut WasmCapiTest));
        let _store3 = rt::guard(&raw mut store3);
        __Cr_unique_ptr_3dab3::<Store, destroyer>::reset_Store_ptr(&raw mut store1, std::ptr::null_mut::<Store>());
        __Cr_unique_ptr_3dab3::<Store, destroyer>::reset_Store_ptr(&raw mut store2, std::ptr::null_mut::<Store>());
        __Cr_unique_ptr_3dab3::<Store, destroyer>::reset_Store_ptr(&raw mut store3, std::ptr::null_mut::<Store>());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_MultiStoresOneThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_MultiStoresOneThread_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_MultiStoresOneThread_Test_test_info_() {
    *WasmCapiTest_MultiStoresOneThread_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6e88);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MultiStoresOneThread".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_WasmCapiTest(),
                SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                    106,
                ),
                SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/wasm-api-tests/threads.cc".as_ptr(),
                    106,
                ),
                unique_ptr_6e88::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_MultiStoresOneThread_Test>>(
                        TestFactoryImpl::<WasmCapiTest_MultiStoresOneThread_Test>::internal_new_d83a7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmCapiTest_MultiStoresOneThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
