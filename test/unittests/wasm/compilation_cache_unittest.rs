// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/compilation-cache-unittest.cc

use std::ptr;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCompilationCacheTestTestAsyncCacheTest, UniquePtrCompilationCacheTestTestStreamingAndSyncCacheTest,
    UniquePtrCompilationCacheTestTestStreamingCacheTest,
    UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest,
    UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest, allocator, make_shared_with_arg,
    make_unique, shared_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorNativeModuleSharedPtr;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_ne, cmp_ne_impl_i32, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_zone_buffer};
use crate::src::base::vector::Vector;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, FUNCTION_SECTION_CODE, TYPE_SECTION_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_opcodes::{EXPR_DROP, EXPR_END, EXPR_I32_CONST};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_wasm_execution_test_base, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmUninitializedTestBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub native_module: CppGCManagedPtr<NativeModule>,
    pub pending: Ptr<atomic<i32, __atomic_base<i32>>>,
}

rt::derives!(TestResolver, base: CompilationResultResolver);

impl TestResolver {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<TestResolverVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_RESOLVER_VTABLE));
        self.native_module.destroy();
        CompilationResultResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn new(pending: Ptr<atomic<i32, __atomic_base<i32>>>) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), native_module: CppGCManagedPtr::new(), pending };
        this.vptr = Ptr::new(rt::table!(TEST_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(&self, module: DirectHandle<WasmModuleObject>) {
        if !module.is_null() {
            self.native_module.assign_move(Ptr::to(&mut rt::scoped(module.native_module()).0));
            self.pending.fetch_sub(1, MEMORY_ORDER_SEQ_CST);
        }
    }

    #[inline]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        check!(false, c"false");
    }

    #[inline]
    pub unsafe fn native_module(&self) -> Ptr<NativeModule> { self.native_module.raw() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut TestResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut TestResolver, usize),
    pub destroy: unsafe fn(*mut TestResolver),
    pub delete: unsafe fn(*mut TestResolver),
}

pub static TEST_RESOLVER_VTABLE: rt::Const<(rt::VTable<TestResolverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { (*p0).on_compilation_succeeded(rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { (*p0).on_compilation_failed(rt::same_bytes(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(TestResolver as NewWithZone<Ptr<atomic<i32, __atomic_base<i32>>>, false, (), (), (), false>: new(pending: Ptr<atomic<i32, __atomic_base<i32>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester {
    pub internal_scope: HandleScope,
    pub stream: shared_ptr<StreamingDecoder>,
    pub test_resolver: shared_ptr<TestResolver>,
}

impl StreamTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.test_resolver.destroy();
        self.stream.destroy();
        self.internal_scope.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, mut test_resolver: shared_ptr<TestResolver>) {
        let _test_resolver = rt::guard(test_resolver.p());
        self.m().internal_scope = HandleScope::new(WasmExecutionTestBase::current_i_isolate());
        self.m().stream = <shared_ptr<StreamingDecoder>>::new();
        self.m().test_resolver = shared_ptr::new_copy(test_resolver);
        let i_isolate = WasmExecutionTestBase::current_i_isolate();
        self.stream.assign_move(Ptr::to(
            &mut rt::scoped(get_wasm_engine().start_streaming_compilation(
                WasmEnabledFeatures::from_isolate(i_isolate),
                Ptr::to(&mut rt::scoped(CompileTimeImports::new()).0),
                c"WebAssembly.compileStreaming()".p(),
                shared_ptr::from_shared_ptr_copy(self.test_resolver),
            ))
            .0,
        ));
        self.stream.initialize_isolate_specific_info(i_isolate);
    }

    #[inline]
    pub unsafe fn on_bytes_received(&self, start: Ptr<u8>, length: usize) {
        self.stream.on_bytes_received(Vector::with_data(start, length));
    }

    #[inline]
    pub unsafe fn finish_stream(&self) {
        self.stream.finish(
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
            false,
        );
    }
}

impl rt::Destroy for StreamTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamTester) { StreamTester::destroy(&*this) }
}

/// Create a valid module such that the bytes depend on {n}.
pub unsafe fn get_valid_module_bytes(zone: Ptr<Zone>, n: u8) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    let f = builder.add_function(TestSignatures::v_v());
    f.emit_code(initializer_list::of(&[EXPR_I32_CONST as u8, n, EXPR_DROP as u8, EXPR_END as u8]));
    builder.write_to(buffer.p());
    buffer
}

pub unsafe fn sync_compile(bytes: Vector<u8>) -> CppGCManagedPtr<NativeModule> {
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(WasmExecutionTestBase::current_i_isolate(), c"Test".p()));
    let enabled_features = WasmEnabledFeatures::from_isolate(WasmExecutionTestBase::current_i_isolate());
    let module: DirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8>);
        rt::temp!(t_3, UniqueArray<u8>);
        get_wasm_engine()
            .sync_compile(
                WasmExecutionTestBase::current_i_isolate(),
                enabled_features,
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                thrower.p(),
                {
                    unique_copy_of(t_2.p(), bytes);
                    t_3.p().construct_2(t_2.live());
                    t_3.live()
                },
                string_view::new(),
                MaybeDirectHandle::new(),
            )
            .to_handle_checked()
    };
    module.native_module()
}

/// Shared prefix.
pub static PREFIX: rt::Const<[u8; 22]> = rt::Const::new([
    WASM_MAGIC as u8,
    (WASM_MAGIC >> 8) as u8,
    (WASM_MAGIC >> 16) as u8,
    (WASM_MAGIC >> 24) as u8,
    WASM_VERSION as u8,
    (WASM_VERSION >> 8) as u8,
    (WASM_VERSION >> 16) as u8,
    (WASM_VERSION >> 24) as u8,
    TYPE_SECTION_CODE as u8,
    (1 + 3) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    WASM_FUNCTION_TYPE_CODE,
    0,
    0,
    FUNCTION_SECTION_CODE as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    CODE_SECTION_CODE as u8,
    7 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    5,
]);

pub static FUNCTION_A: rt::Const<[u8; 5]> =
    rt::Const::new([0 & ((1 << 7) - 1), EXPR_I32_CONST as u8, 0 & ((1 << 7) - 1), EXPR_DROP as u8, EXPR_END as u8]);

pub static FUNCTION_B: rt::Const<[u8; 5]> =
    rt::Const::new([0 & ((1 << 7) - 1), EXPR_I32_CONST as u8, 1 & ((1 << 7) - 1), EXPR_DROP as u8, EXPR_END as u8]);

pub const PREFIX_SIZE: usize = rt::len(PREFIX.p());

pub const FUNCTION_SIZE: usize = rt::len(FUNCTION_A.p());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTestTestAsyncCacheTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CompilationCacheTestTestAsyncCacheTest, base: WasmExecutionTestBase);

impl CompilationCacheTestTestAsyncCacheTest {
    pub unsafe fn test_body(&self) {
        WasmExecutionTestBase::init_isolate_once();
        let _internal_scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"CompilationCacheTester".p()));
        let buffer_a = get_valid_module_bytes(zone, 0);
        let buffer_b = get_valid_module_bytes(zone, 1);
        let mut pending = atomic::<i32, __atomic_base<i32>>::from_value(3);
        rt::scoped!(shared_ptr<TestResolver>, resolver_a1 = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        rt::scoped!(shared_ptr<TestResolver>, resolver_a2 = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        rt::scoped!(shared_ptr<TestResolver>, resolver_b = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8>);
            get_wasm_engine().async_compile(
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::all(),
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                shared_ptr::from_shared_ptr_copy(resolver_a1),
                {
                    unique_copy_of_zone_buffer(t_2.p(), buffer_a.p());
                    t_3.p().construct_2(t_2.live());
                    t_3.live()
                },
                c"WebAssembly.compile".p(),
            );
        }
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8>);
            get_wasm_engine().async_compile(
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::all(),
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                shared_ptr::from_shared_ptr_copy(resolver_a2),
                {
                    unique_copy_of_zone_buffer(t_2.p(), buffer_a.p());
                    t_3.p().construct_2(t_2.live());
                    t_3.live()
                },
                c"WebAssembly.compile".p(),
            );
        }
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8>);
            get_wasm_engine().async_compile(
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::all(),
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                shared_ptr::from_shared_ptr_copy(resolver_b),
                {
                    unique_copy_of_zone_buffer(t_2.p(), buffer_b.p());
                    t_3.p().construct_2(t_2.live());
                    t_3.live()
                },
                c"WebAssembly.compile".p(),
            );
        }
        while pending.to_value() > 0 {
            pump_message_loop(
                V8::get_current_platform(),
                WasmExecutionTestBase::current_isolate(),
                MessageLoopBehavior::DoNotWait,
            );
        }
        check_eq!(
            resolver_a1.native_module(),
            resolver_a2.native_module(),
            c"resolverA1->native_module() == resolverA2->native_module()"
        );
        check_ne!(
            resolver_a1.native_module(),
            resolver_b.native_module(),
            c"resolverA1->native_module() != resolverB->native_module()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilationCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestAsyncCache".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 135), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilationCacheTestTestAsyncCacheTest>(TestFactoryImpl::<CompilationCacheTestTestAsyncCacheTest>::new_compilation_cache_test_test_async_cache_test())).0).release().cast())
    };
}

impl CompilationCacheTestTestAsyncCacheTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILATION_CACHE_TEST_TEST_ASYNC_CACHE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTestTestAsyncCacheTestVtable {
    pub destroy: unsafe fn(*mut CompilationCacheTestTestAsyncCacheTest),
    pub delete: unsafe fn(*mut CompilationCacheTestTestAsyncCacheTest),
    pub set_up: unsafe fn(*mut CompilationCacheTestTestAsyncCacheTest),
    pub tear_down: unsafe fn(*mut CompilationCacheTestTestAsyncCacheTest),
    pub test_body: unsafe fn(*mut CompilationCacheTestTestAsyncCacheTest),
    pub setup: unsafe fn(*mut CompilationCacheTestTestAsyncCacheTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILATION_CACHE_TEST_TEST_ASYNC_CACHE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheTestTestAsyncCacheTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilationCacheTestTestAsyncCacheTestVtable {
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
pub struct CompilationCacheTestTestStreamingCacheTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CompilationCacheTestTestStreamingCacheTest, base: WasmExecutionTestBase);

impl CompilationCacheTestTestStreamingCacheTest {
    pub unsafe fn test_body(&self) {
        WasmExecutionTestBase::init_isolate_once();
        let mut pending = atomic::<i32, __atomic_base<i32>>::from_value(3);
        rt::scoped!(shared_ptr<TestResolver>, resolver_a1 = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        rt::scoped!(shared_ptr<TestResolver>, resolver_a2 = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        rt::scoped!(shared_ptr<TestResolver>, resolver_b = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        rt::object!(tester_a1 = StreamTester::construct(shared_ptr::new_copy(resolver_a1)));
        rt::object!(tester_a2 = StreamTester::construct(shared_ptr::new_copy(resolver_a2)));
        rt::object!(tester_b = StreamTester::construct(shared_ptr::new_copy(resolver_b)));
        // Start receiving kPrefix bytes.
        tester_a1.on_bytes_received(PREFIX.p().cast(), PREFIX_SIZE);
        tester_a2.on_bytes_received(PREFIX.p().cast(), PREFIX_SIZE);
        tester_b.on_bytes_received(PREFIX.p().cast(), PREFIX_SIZE);
        // Receive function bytes and start streaming compilation.
        tester_a1.on_bytes_received(FUNCTION_A.p().cast(), FUNCTION_SIZE);
        tester_a1.finish_stream();
        tester_a2.on_bytes_received(FUNCTION_A.p().cast(), FUNCTION_SIZE);
        tester_a2.finish_stream();
        tester_b.on_bytes_received(FUNCTION_B.p().cast(), FUNCTION_SIZE);
        tester_b.finish_stream();
        while pending.to_value() > 0 {
            pump_message_loop(
                V8::get_current_platform(),
                WasmExecutionTestBase::current_isolate(),
                MessageLoopBehavior::DoNotWait,
            );
        }
        let native_module_a1 = resolver_a1.native_module();
        let native_module_a2 = resolver_a2.native_module();
        let native_module_b = resolver_b.native_module();
        check_eq!(native_module_a1, native_module_a2, c"native_module_A1 == native_module_A2");
        check_ne!(native_module_a1, native_module_b, c"native_module_A1 != native_module_B");
    }
}

pub static COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compilation_cache_test_test_streaming_cache_test_test_info() {
    *COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilationCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestStreamingCache".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 171)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 171), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 171), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilationCacheTestTestStreamingCacheTest>(TestFactoryImpl::<CompilationCacheTestTestStreamingCacheTest>::new_compilation_cache_test_test_streaming_cache_test())).0).release().cast())
    };
}

impl CompilationCacheTestTestStreamingCacheTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTestTestStreamingCacheTestVtable {
    pub destroy: unsafe fn(*mut CompilationCacheTestTestStreamingCacheTest),
    pub delete: unsafe fn(*mut CompilationCacheTestTestStreamingCacheTest),
    pub set_up: unsafe fn(*mut CompilationCacheTestTestStreamingCacheTest),
    pub tear_down: unsafe fn(*mut CompilationCacheTestTestStreamingCacheTest),
    pub test_body: unsafe fn(*mut CompilationCacheTestTestStreamingCacheTest),
    pub setup: unsafe fn(*mut CompilationCacheTestTestStreamingCacheTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheTestTestStreamingCacheTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilationCacheTestTestStreamingCacheTestVtable {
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
pub struct CompilationCacheTestTestStreamingAndSyncCacheTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CompilationCacheTestTestStreamingAndSyncCacheTest, base: WasmExecutionTestBase);

impl CompilationCacheTestTestStreamingAndSyncCacheTest {
    pub unsafe fn test_body(&self) {
        WasmExecutionTestBase::init_isolate_once();
        let mut pending = atomic::<i32, __atomic_base<i32>>::from_value(1);
        rt::scoped!(shared_ptr<TestResolver>, resolver = make_shared_with_arg::<TestResolver, _, _>(pending.p()));
        rt::object!(tester = StreamTester::construct(shared_ptr::new_copy(resolver)));
        tester.on_bytes_received(PREFIX.p().cast(), PREFIX_SIZE);
        // Compile the same module synchronously to make sure we don't deadlock
        // waiting for streaming compilation to finish.
        rt::object!(mut full_bytes = UniqueArray::<u8>::make(PREFIX_SIZE + FUNCTION_SIZE));
        rt::memcpy_inline(full_bytes.begin().cast::<rt::c_void>(), PREFIX.p().cast::<rt::c_void>(), PREFIX_SIZE);
        rt::memcpy_inline(
            full_bytes.begin().add(PREFIX_SIZE).cast::<rt::c_void>(),
            FUNCTION_A.p().cast::<rt::c_void>(),
            FUNCTION_SIZE,
        );
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module_sync = sync_compile(Vector::from_span_2(full_bytes.as_span()))
        );
        // Streaming compilation should just discard its native module now and use the
        // one inserted in the cache by sync compilation.
        tester.on_bytes_received(FUNCTION_A.p().cast(), FUNCTION_SIZE);
        tester.finish_stream();
        while pending.to_value() > 0 {
            pump_message_loop(
                V8::get_current_platform(),
                WasmExecutionTestBase::current_isolate(),
                MessageLoopBehavior::DoNotWait,
            );
        }
        let native_module_streaming = resolver.native_module();
        check_eq!(
            native_module_streaming,
            native_module_sync.raw(),
            c"native_module_streaming == native_module_sync.raw()"
        );
    }
}

pub static COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compilation_cache_test_test_streaming_and_sync_cache_test_test_info() {
    *COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilationCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestStreamingAndSyncCache".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 208), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilationCacheTestTestStreamingAndSyncCacheTest>(TestFactoryImpl::<CompilationCacheTestTestStreamingAndSyncCacheTest>::new_compilation_cache_test_test_streaming_and_sync_cache_test())).0).release().cast())
    };
}

impl CompilationCacheTestTestStreamingAndSyncCacheTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTestTestStreamingAndSyncCacheTestVtable {
    pub destroy: unsafe fn(*mut CompilationCacheTestTestStreamingAndSyncCacheTest),
    pub delete: unsafe fn(*mut CompilationCacheTestTestStreamingAndSyncCacheTest),
    pub set_up: unsafe fn(*mut CompilationCacheTestTestStreamingAndSyncCacheTest),
    pub tear_down: unsafe fn(*mut CompilationCacheTestTestStreamingAndSyncCacheTest),
    pub test_body: unsafe fn(*mut CompilationCacheTestTestStreamingAndSyncCacheTest),
    pub setup: unsafe fn(*mut CompilationCacheTestTestStreamingAndSyncCacheTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheTestTestStreamingAndSyncCacheTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilationCacheTestTestStreamingAndSyncCacheTestVtable {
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

pub unsafe fn test_module_sharing_between_isolates() {
    rt::scoped!(VectorNativeModuleSharedPtr, modules = VectorNativeModuleSharedPtr::new());
    rt::object!(mutex = Mutex::construct());
    let register_module = TestModuleSharingBetweenIsolatesClosure { mutex, modules: modules.p() };
    rt::local!(thread1, ShareModuleThread);
    {
        rt::object!(
            function<*const __policy_storage, *mut shared_ptr<NativeModule>>,
            t = function::<*const __policy_storage, *mut shared_ptr<NativeModule>>::construct::<
                TestModuleSharingBetweenIsolatesClosure,
            >(register_module)
        );
        thread1.construct(c"ShareModuleThread1".p(), t);
    }
    let _thread1 = rt::guard(thread1);
    check!(thread1.start(), c"thread1.Start()");
    thread1.join();
    // Start a second thread which should get the cached module.
    rt::local!(thread2, ShareModuleThread);
    {
        rt::object!(
            function<*const __policy_storage, *mut shared_ptr<NativeModule>>,
            t = function::<*const __policy_storage, *mut shared_ptr<NativeModule>>::construct::<
                TestModuleSharingBetweenIsolatesClosure,
            >(register_module)
        );
        thread2.construct(c"ShareModuleThread2".p(), t);
    }
    let _thread2 = rt::guard(thread2);
    check!(thread2.start(), c"thread2.Start()");
    thread2.join();
    check_eq_2!(2, modules.size(), c"2 == modules.size()");
    check_eq!(modules.index_mut(0).get(), modules.index_mut(1).get(), c"modules[0].get() == modules[1].get()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShareModuleThread {
    pub base: Thread,
    pub register_module: function<*const __policy_storage, *mut shared_ptr<NativeModule>>,
}

rt::derives!(ShareModuleThread, base: Thread);

impl ShareModuleThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SHARE_MODULE_THREAD_VTABLE));
        self.register_module.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        register_module: Ptr<function<*const __policy_storage, *mut shared_ptr<NativeModule>>>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(name, 0)));
        self.m().vptr = Ptr::new(rt::table!(SHARE_MODULE_THREAD_VTABLE));
        self.m().register_module = function::new_move(register_module);
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(isolate_create_params = CreateParams::construct());
        let ab_allocator = ArrayBufferAllocator::new_default_allocator();
        isolate_create_params.m().array_buffer_allocator = ab_allocator;
        let isolate = Isolate::make(isolate_create_params);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        isolate.enter();
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            )
            .enter();
            rt::object!(mut full_bytes = UniqueArray::<u8>::make(PREFIX_SIZE + FUNCTION_SIZE));
            rt::memcpy_inline(full_bytes.begin().cast::<rt::c_void>(), PREFIX.p().cast::<rt::c_void>(), PREFIX_SIZE);
            rt::memcpy_inline(
                full_bytes.begin().add(PREFIX_SIZE).cast::<rt::c_void>(),
                FUNCTION_A.p().cast::<rt::c_void>(),
                FUNCTION_SIZE,
            );
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(i_isolate, c"Test".p()));
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = {
                    rt::temp!(t, CompileTimeImports);
                    rt::temp!(t_2, UniqueArray<u8>);
                    get_wasm_engine()
                        .sync_compile(
                            i_isolate,
                            WasmEnabledFeatures::all(),
                            {
                                *t.p().m() = CompileTimeImports::new();
                                t.live()
                            },
                            thrower.p(),
                            {
                                t_2.p().construct_2(full_bytes.p());
                                t_2.live()
                            },
                            string_view::new(),
                            MaybeDirectHandle::new(),
                        )
                        .to_handle_checked()
                        .native_module()
                }
            );
            self.register_module.call_native_module(native_module.as_shared_ptr());
            // Check that we can access the code (see https://crbug.com/1280451).
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code_start = native_module.arrow_mut().get_code(0).instructions().begin();
            // Use the loaded value in a CHECK to prevent the compiler from just
            // optimizing it away. Even {volatile} would require that.
            let _cmp = cmp_ne_impl_i32(0, *code_start);
            rt::check!(_cmp, v8_fatal, c"0 != *code_start");
        }
        isolate.exit();
        isolate.dispose();
        if !ab_allocator.is_null() {
            ab_allocator.delete();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShareModuleThreadVtable {
    pub destroy: unsafe fn(*mut ShareModuleThread),
    pub delete: unsafe fn(*mut ShareModuleThread),
    pub run: unsafe fn(*mut ShareModuleThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ShareModuleThread),
    pub dispatch: unsafe fn(*mut ShareModuleThread),
}

impl rt::Destroy for ShareModuleThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShareModuleThread) { ShareModuleThread::destroy(&*this) }
}

pub static SHARE_MODULE_THREAD_VTABLE: rt::Const<(rt::VTable<ShareModuleThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ShareModuleThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModuleSharingBetweenIsolatesClosure {
    pub mutex: Ptr<Mutex>,
    pub modules: Ptr<VectorNativeModuleSharedPtr>,
}

impl TestModuleSharingBetweenIsolatesClosure {
    #[inline]
    pub unsafe fn call(&self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(module.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex));
        self.modules.emplace_back_with_arg::<shared_ptr<NativeModule>, _>(module.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest, base: WasmUninitializedTestBase);

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_lazy_compilation = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
        test_module_sharing_between_isolates();
    }
}

pub static COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_compilation_cache_uninitialized_test_two_isolates_share_native_module_test_test_info() {
    *COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilationCacheUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoIsolatesShareNativeModule".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 310)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 310), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 310), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest>(TestFactoryImpl::<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest>::new_compilation_cache_uninitialized_test_two_isolates_share_native_module_test())).0).release().cast())
    };
}

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTestVtable {
    pub destroy: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest),
    pub delete: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest),
    pub set_up: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest),
    pub tear_down: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest),
    pub test_body: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest),
    pub setup: unsafe fn(
        *mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTestVtable {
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
pub struct CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest {
    pub base: WasmUninitializedTestBase,
}

rt::derives!(CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest, base: WasmUninitializedTestBase);

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest {
    pub unsafe fn test_body(&self) {
        rt::object!(no_lazy_compilation = FlagScope::<bool>::construct(V8_FLAGS.p().wasm_lazy_compilation.p(), false));
        rt::object!(enable_pku = FlagScope::<bool>::construct(V8_FLAGS.p().memory_protection_keys.p(), true));
        test_module_sharing_between_isolates();
    }
}

pub static COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_compilation_cache_uninitialized_test_two_isolates_share_native_module_with_pku_test_test_info() {
    *COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilationCacheUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoIsolatesShareNativeModuleWithPku".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 315)).0), get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WasmUninitializedTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 315), SuiteApiResolver::<WasmUninitializedTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/compilation-cache-unittest.cc".p(), 315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest>(TestFactoryImpl::<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest>::new_compilation_cache_uninitialized_test_two_isolates_share_native_module_with_pku_test())).0).release().cast())
    };
}

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmUninitializedTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTestVtable {
    pub destroy: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest),
    pub delete: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest),
    pub set_up: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest),
    pub tear_down: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest),
    pub test_body: unsafe fn(*mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest),
    pub setup: unsafe fn(
        *mut CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTestVtable {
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
