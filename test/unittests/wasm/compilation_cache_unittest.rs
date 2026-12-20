// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/compilation-cache-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::atomic::{AtomicBaseI32, AtomicBaseTrue, AtomicI32, MEMORY_ORDER_SEQ_CST};
use crate::lib::functional::{__policy_storage, function, function_75};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCompilationCacheTestTestAsyncCacheTest, UniquePtrCompilationCacheTestTestStreamingAndSyncCacheTest,
    UniquePtrCompilationCacheTestTestStreamingCacheTest,
    UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest,
    UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest, allocator, make_shared,
    make_unique, shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorNativeModuleSharedPtrAllocator;
use crate::src::base::logging::{
    check, cmp_eq_impl_i32_usize, cmp_eq_impl_ptr_2, cmp_ne_impl_i32, cmp_ne_impl_ptr, v8_fatal,
};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_2};
use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, FUNCTION_SECTION_CODE, TYPE_SECTION_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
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
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WithWasmTrapHandlerMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverWasmUninitializedTestBase, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub native_module: CppGCManagedPtr<NativeModule>,
    pub pending: *mut AtomicI32,
}

impl TestResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        CppGCManagedPtr::<NativeModule>::destroy(&raw mut (*this).native_module);
        CompilationResultResolver::destroy(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn new(pending: *mut AtomicI32) -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            native_module: CppGCManagedPtr::<NativeModule>::new(),
            pending,
        };
        this.base.vptr = &raw const TEST_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        if !module.is_null() {
            CppGCManagedPtr::<NativeModule>::assign_move(
                &raw mut (*this).native_module,
                &mut rt::scoped(WasmModuleObject::native_module(module.arrow().arrow().arrow())).0,
            );
            AtomicBaseTrue::<i32>::fetch_sub((*this).pending as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
        }
    }

    #[inline]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<UnionHeapNumberBigInt>) {
        check!(false, c"false");
    }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> *mut NativeModule {
        CppGCManagedPtr::<NativeModule>::raw(&raw mut (*this).native_module)
    }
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
    type_info: std::ptr::null(),
    slots: TestResolverVtable {
        on_compilation_succeeded: |p0, p1| unsafe { TestResolver::on_compilation_succeeded(p0, rt::same_bytes(p1)) },
        on_compilation_failed: |p0, p1| unsafe { TestResolver::on_compilation_failed(p0, rt::same_bytes(p1)) },
        destroy: TestResolver::destroy,
        delete: |p0| unsafe {
            TestResolver::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl New<*mut AtomicI32, false, (), (), (), false> for TestResolver {
    #[inline(always)]
    unsafe fn new(pending: *mut AtomicI32) -> Self { TestResolver::new(pending) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester {
    pub internal_scope: HandleScope,
    pub stream: shared_ptr<StreamingDecoder>,
    pub test_resolver: shared_ptr<TestResolver>,
}

impl StreamTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<TestResolver>>::destroy(&raw mut (*this).test_resolver);
        <shared_ptr<StreamingDecoder>>::destroy(&raw mut (*this).stream);
        HandleScope::destroy(&raw mut (*this).internal_scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut test_resolver: shared_ptr<TestResolver>) {
        let _test_resolver = rt::guard(&raw mut test_resolver);
        (*this).internal_scope = HandleScope::new(WasmExecutionTestBase::current_i_isolate());
        (*this).stream = <shared_ptr<StreamingDecoder>>::new();
        (*this).test_resolver = <shared_ptr<TestResolver>>::new_copy(test_resolver);
        let i_isolate = WasmExecutionTestBase::current_i_isolate();
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, shared_ptr<StreamingDecoder>);
            *t_2.p() = WasmEngine::start_streaming_compilation(
                get_wasm_engine(),
                WasmEnabledFeatures::from_isolate(i_isolate),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                c"WebAssembly.compileStreaming()".as_ptr(),
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<TestResolver>((*this).test_resolver),
            );
            <shared_ptr<StreamingDecoder>>::assign_move(&raw mut (*this).stream, t_2.live());
        }
        StreamingDecoder::initialize_isolate_specific_info((*this).stream.arrow(), i_isolate);
    }

    #[inline]
    pub unsafe fn on_bytes_received(this: *mut Self, start: *const u8, length: usize) {
        StreamingDecoder::on_bytes_received((*this).stream.arrow(), ConstVector::<u8>::with_data(start, length));
    }

    #[inline]
    pub unsafe fn finish_stream(this: *mut Self) {
        StreamingDecoder::finish(
            (*this).stream.arrow(),
            &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
            false,
        );
    }
}

impl rt::Destroy for StreamTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamTester) { StreamTester::destroy(this) }
}

/// Create a valid module such that the bytes depend on {n}.
pub unsafe fn get_valid_module_bytes(zone: *mut Zone, n: u8) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::INITIAL_SIZE);
    let sigs = rt::room!(TestSignatures);
    rt::object!(builder = WasmModuleBuilder::construct(zone));
    let f = WasmModuleBuilder::add_function(builder, TestSignatures::v_v());
    WasmFunctionBuilder::emit_code(
        f,
        initializer_list::<u8> {
            __begin: &[EXPR_I32_CONST as u8, n, EXPR_DROP as u8, EXPR_END as u8] as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    WasmModuleBuilder::write_to(builder, &raw mut buffer);
    buffer
}

pub unsafe fn sync_compile(bytes: ConstVector<u8>) -> CppGCManagedPtr<NativeModule> {
    rt::object!(thrower = ErrorThrower::construct(WasmExecutionTestBase::current_i_isolate(), c"Test".as_ptr()));
    let enabled_features = WasmEnabledFeatures::from_isolate(WasmExecutionTestBase::current_i_isolate());
    let module: DirectHandle<WasmModuleObject> = {
        rt::temp!(t, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::sync_compile(
            get_wasm_engine(),
            WasmExecutionTestBase::current_i_isolate(),
            enabled_features,
            {
                CompileTimeImports::construct(t.p());
                t.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                    unique_copy_of::<u8, ConstVector<u8>, ConstVector<u8>>(t_3.p(), bytes);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, CharTraitsI8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked()
    };
    WasmModuleObject::native_module(module.arrow().arrow().arrow())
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

impl CompilationCacheTestTestAsyncCacheTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmExecutionTestBase::init_isolate_once();
        let _internal_scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"CompilationCacheTester".as_ptr()));
        let buffer_a = get_valid_module_bytes(zone, 0);
        let buffer_b = get_valid_module_bytes(zone, 1);
        let mut pending = AtomicI32::from_d(3);
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver_a1 = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver_a2 = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver_b = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8>);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::async_compile(
                get_wasm_engine(),
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::all(),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<TestResolver>(resolver_a1),
                {
                    UniqueArray::<u8, *const u8>::construct_2(t_2.p(), {
                        unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_3.p(), &raw const buffer_a);
                        t_3.live()
                    });
                    t_2.live()
                },
                c"WebAssembly.compile".as_ptr(),
            );
        }
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8, *const u8>);
            WasmEngine::async_compile(
                get_wasm_engine(),
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::all(),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<TestResolver>(resolver_a2),
                {
                    UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                        unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_2.p(), &raw const buffer_a);
                        t_2.live()
                    });
                    t_3.live()
                },
                c"WebAssembly.compile".as_ptr(),
            );
        }
        {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            rt::temp!(t_3, UniqueArray<u8, *const u8>);
            WasmEngine::async_compile(
                get_wasm_engine(),
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::all(),
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                <shared_ptr<CompilationResultResolver>>::from_shared_ptr::<TestResolver>(resolver_b),
                {
                    UniqueArray::<u8, *const u8>::construct_2(t_3.p(), {
                        unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t_2.p(), &raw const buffer_b);
                        t_2.live()
                    });
                    t_3.live()
                },
                c"WebAssembly.compile".as_ptr(),
            );
        }
        while AtomicBaseI32::to_i32(&raw const pending.base.base) > 0 {
            pump_message_loop(
                V8::get_current_platform(),
                WasmExecutionTestBase::current_isolate(),
                MessageLoopBehavior::DoNotWait,
            );
        }
        let _cmp = cmp_eq_impl_ptr_2::<NativeModule>(
            TestResolver::native_module(resolver_a1.arrow()),
            TestResolver::native_module(resolver_a2.arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"resolverA1->native_module() == resolverA2->native_module()");
        let _cmp = cmp_ne_impl_ptr::<NativeModule>(
            TestResolver::native_module(resolver_a1.arrow()),
            TestResolver::native_module(resolver_b.arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"resolverA1->native_module() != resolverB->native_module()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilationCacheTestTestAsyncCacheTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilationCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestAsyncCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrCompilationCacheTestTestAsyncCacheTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilationCacheTestTestAsyncCacheTest>>(TestFactoryImplVtable::<CompilationCacheTestTestAsyncCacheTest>::new_compilation_cache_test_test_async_cache_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheTestTestAsyncCacheTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const COMPILATION_CACHE_TEST_TEST_ASYNC_CACHE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CompilationCacheTestTestAsyncCacheTestVtable {
        destroy: CompilationCacheTestTestAsyncCacheTest::destroy,
        delete: |p0| unsafe {
            CompilationCacheTestTestAsyncCacheTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilationCacheTestTestAsyncCacheTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTestTestStreamingCacheTest {
    pub base: WasmExecutionTestBase,
}

impl CompilationCacheTestTestStreamingCacheTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmExecutionTestBase::init_isolate_once();
        let mut pending = AtomicI32::from_d(3);
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver_a1 = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver_a2 = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver_b = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        rt::object!(tester_a1 = StreamTester::construct(<shared_ptr<TestResolver>>::new_copy(resolver_a1)));
        rt::object!(tester_a2 = StreamTester::construct(<shared_ptr<TestResolver>>::new_copy(resolver_a2)));
        rt::object!(tester_b = StreamTester::construct(<shared_ptr<TestResolver>>::new_copy(resolver_b)));
        // Start receiving kPrefix bytes.
        StreamTester::on_bytes_received(tester_a1, PREFIX.p() as *const u8, PREFIX_SIZE);
        StreamTester::on_bytes_received(tester_a2, PREFIX.p() as *const u8, PREFIX_SIZE);
        StreamTester::on_bytes_received(tester_b, PREFIX.p() as *const u8, PREFIX_SIZE);
        // Receive function bytes and start streaming compilation.
        StreamTester::on_bytes_received(tester_a1, FUNCTION_A.p() as *const u8, FUNCTION_SIZE);
        StreamTester::finish_stream(tester_a1);
        StreamTester::on_bytes_received(tester_a2, FUNCTION_A.p() as *const u8, FUNCTION_SIZE);
        StreamTester::finish_stream(tester_a2);
        StreamTester::on_bytes_received(tester_b, FUNCTION_B.p() as *const u8, FUNCTION_SIZE);
        StreamTester::finish_stream(tester_b);
        while AtomicBaseI32::to_i32(&raw const pending.base.base) > 0 {
            pump_message_loop(
                V8::get_current_platform(),
                WasmExecutionTestBase::current_isolate(),
                MessageLoopBehavior::DoNotWait,
            );
        }
        let native_module_a1 = TestResolver::native_module(resolver_a1.arrow());
        let native_module_a2 = TestResolver::native_module(resolver_a2.arrow());
        let native_module_b = TestResolver::native_module(resolver_b.arrow());
        let _cmp = cmp_eq_impl_ptr_2::<NativeModule>(native_module_a1, native_module_a2);
        rt::check!(_cmp, v8_fatal, c"native_module_A1 == native_module_A2");
        let _cmp = cmp_ne_impl_ptr::<NativeModule>(native_module_a1, native_module_b);
        rt::check!(_cmp, v8_fatal, c"native_module_A1 != native_module_B");
    }
}

pub static COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compilation_cache_test_test_streaming_cache_test_test_info() {
    *COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilationCacheTestTestStreamingCacheTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilationCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestStreamingCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                171,
            ),
            UniquePtrCompilationCacheTestTestStreamingCacheTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilationCacheTestTestStreamingCacheTest>>(TestFactoryImplVtable::<CompilationCacheTestTestStreamingCacheTest>::new_compilation_cache_test_test_streaming_cache_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheTestTestStreamingCacheTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const COMPILATION_CACHE_TEST_TEST_STREAMING_CACHE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CompilationCacheTestTestStreamingCacheTestVtable {
        destroy: CompilationCacheTestTestStreamingCacheTest::destroy,
        delete: |p0| unsafe {
            CompilationCacheTestTestStreamingCacheTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilationCacheTestTestStreamingCacheTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTestTestStreamingAndSyncCacheTest {
    pub base: WasmExecutionTestBase,
}

impl CompilationCacheTestTestStreamingAndSyncCacheTest {
    pub unsafe fn test_body(this: *mut Self) {
        WasmExecutionTestBase::init_isolate_once();
        let mut pending = AtomicI32::from_d(1);
        rt::scoped!(
            shared_ptr<TestResolver>,
            resolver = make_shared::<*mut AtomicI32, TestResolver, *mut AtomicI32>(&raw mut pending)
        );
        rt::object!(tester = StreamTester::construct(<shared_ptr<TestResolver>>::new_copy(resolver)));
        StreamTester::on_bytes_received(tester, PREFIX.p() as *const u8, PREFIX_SIZE);
        // Compile the same module synchronously to make sure we don't deadlock
        // waiting for streaming compilation to finish.
        let mut full_bytes = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut full_bytes, PREFIX_SIZE + FUNCTION_SIZE);
        let _full_bytes = rt::guard(&raw mut full_bytes);
        rt::memcpy_inline(
            <UniqueArray<u8>>::begin(&raw const full_bytes) as *mut rt::c_void,
            PREFIX.p() as *const rt::c_void,
            PREFIX_SIZE,
        );
        rt::memcpy_inline(
            <UniqueArray<u8>>::begin(&raw const full_bytes).add(PREFIX_SIZE) as *mut rt::c_void,
            FUNCTION_A.p() as *const rt::c_void,
            FUNCTION_SIZE,
        );
        rt::scoped!(
            CppGCManagedPtr<NativeModule>,
            native_module_sync =
                sync_compile(ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const full_bytes)))
        );
        // Streaming compilation should just discard its native module now and use the
        // one inserted in the cache by sync compilation.
        StreamTester::on_bytes_received(tester, FUNCTION_A.p() as *const u8, FUNCTION_SIZE);
        StreamTester::finish_stream(tester);
        while AtomicBaseI32::to_i32(&raw const pending.base.base) > 0 {
            pump_message_loop(
                V8::get_current_platform(),
                WasmExecutionTestBase::current_isolate(),
                MessageLoopBehavior::DoNotWait,
            );
        }
        let native_module_streaming = TestResolver::native_module(resolver.arrow());
        let _cmp = cmp_eq_impl_ptr_2::<NativeModule>(
            native_module_streaming,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module_sync),
        );
        rt::check!(_cmp, v8_fatal, c"native_module_streaming == native_module_sync.raw()");
    }
}

pub static COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compilation_cache_test_test_streaming_and_sync_cache_test_test_info() {
    *COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilationCacheTestTestStreamingAndSyncCacheTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilationCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestStreamingAndSyncCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrCompilationCacheTestTestStreamingAndSyncCacheTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilationCacheTestTestStreamingAndSyncCacheTest>>(TestFactoryImplVtable::<CompilationCacheTestTestStreamingAndSyncCacheTest>::new_compilation_cache_test_test_streaming_and_sync_cache_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheTestTestStreamingAndSyncCacheTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const COMPILATION_CACHE_TEST_TEST_STREAMING_AND_SYNC_CACHE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CompilationCacheTestTestStreamingAndSyncCacheTestVtable {
        destroy: CompilationCacheTestTestStreamingAndSyncCacheTest::destroy,
        delete: |p0| unsafe {
            CompilationCacheTestTestStreamingAndSyncCacheTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilationCacheTestTestStreamingAndSyncCacheTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_module_sharing_between_isolates() {
    rt::scoped!(VectorNativeModuleSharedPtrAllocator, modules = VectorNativeModuleSharedPtrAllocator::new());
    rt::object!(mutex = Mutex::construct());
    let register_module = TestModuleSharingBetweenIsolatesClosure { mutex, modules: &raw mut modules };
    rt::local!(thread1, ShareModuleThread);
    {
        rt::temp!(t, function_75);
        ShareModuleThread::construct(thread1, c"ShareModuleThread1".as_ptr(), {
            function_75::construct::<TestModuleSharingBetweenIsolatesClosure>(t.p(), register_module);
            t.live()
        });
    }
    let _thread1 = rt::guard(thread1);
    check!(Thread::start(thread1 as *mut Thread), c"thread1.Start()");
    Thread::join(thread1 as *mut Thread);
    // Start a second thread which should get the cached module.
    rt::local!(thread2, ShareModuleThread);
    {
        rt::temp!(t, function_75);
        ShareModuleThread::construct(thread2, c"ShareModuleThread2".as_ptr(), {
            function_75::construct::<TestModuleSharingBetweenIsolatesClosure>(t.p(), register_module);
            t.live()
        });
    }
    let _thread2 = rt::guard(thread2);
    check!(Thread::start(thread2 as *mut Thread), c"thread2.Start()");
    Thread::join(thread2 as *mut Thread);
    let _cmp = cmp_eq_impl_i32_usize(2, VectorNativeModuleSharedPtrAllocator::size(&raw const modules));
    rt::check!(_cmp, v8_fatal, c"2 == modules.size()");
    let _cmp = cmp_eq_impl_ptr_2::<NativeModule>(
        (*VectorNativeModuleSharedPtrAllocator::index(&raw mut modules, 0)).get(),
        (*VectorNativeModuleSharedPtrAllocator::index(&raw mut modules, 1)).get(),
    );
    rt::check!(_cmp, v8_fatal, c"modules[0].get() == modules[1].get()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShareModuleThread {
    pub base: Thread,
    pub register_module: function_75,
}

impl ShareModuleThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SHARE_MODULE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        function_75::destroy(&raw mut (*this).register_module);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const i8, register_module: *mut function_75) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(name, 0));
        (*this).base.vptr = &raw const SHARE_MODULE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).register_module = function_75::new_move(register_module);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(isolate_create_params = CreateParams::construct());
        let ab_allocator = ArrayBufferAllocator::new_default_allocator();
        (*isolate_create_params).array_buffer_allocator = ab_allocator;
        let isolate = Isolate::make(isolate_create_params);
        let i_isolate = isolate as *mut isolate::Isolate;
        Isolate::enter(isolate);
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            Context::enter(Local::<Context>::arrow(&Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            )));
            let mut full_bytes = rt::room!(UniqueArray<u8>);
            <UniqueArray<u8>>::make(&raw mut full_bytes, PREFIX_SIZE + FUNCTION_SIZE);
            let _full_bytes = rt::guard(&raw mut full_bytes);
            rt::memcpy_inline(
                <UniqueArray<u8>>::begin(&raw const full_bytes) as *mut rt::c_void,
                PREFIX.p() as *const rt::c_void,
                PREFIX_SIZE,
            );
            rt::memcpy_inline(
                <UniqueArray<u8>>::begin(&raw const full_bytes).add(PREFIX_SIZE) as *mut rt::c_void,
                FUNCTION_A.p() as *const rt::c_void,
                FUNCTION_SIZE,
            );
            rt::object!(thrower = ErrorThrower::construct(i_isolate, c"Test".as_ptr()));
            rt::scoped!(
                CppGCManagedPtr<NativeModule>,
                native_module = {
                    rt::temp!(t, CompileTimeImports);
                    rt::temp!(t_2, UniqueArray<u8, *const u8>);
                    WasmModuleObject::native_module(
                        WasmEngine::sync_compile(
                            get_wasm_engine(),
                            i_isolate,
                            WasmEnabledFeatures::all(),
                            {
                                CompileTimeImports::construct(t.p());
                                t.live()
                            },
                            thrower,
                            {
                                UniqueArray::<u8, *const u8>::construct_2(t_2.p(), &raw mut full_bytes);
                                t_2.live()
                            },
                            basic_string_view::<i8, CharTraitsI8>::new(),
                            MaybeDirectHandle::<Map>::new(),
                        )
                        .to_handle_checked()
                        .arrow()
                        .arrow()
                        .arrow(),
                    )
                }
            );
            function_75::call_native_module(
                &raw const (*this).register_module,
                CppGCManagedPtr::<NativeModule>::as_shared_ptr(&raw mut native_module),
            );
            // Check that we can access the code (see https://crbug.com/1280451).
            rt::object!(code_ref_scope = WasmCodeRefScope::construct());
            let code_start = WasmCode::instructions(NativeModule::get_code(
                CppGCManagedPtr::<NativeModule>::arrow(&raw mut native_module),
                0,
            ))
            .begin();
            // Use the loaded value in a CHECK to prevent the compiler from just
            // optimizing it away. Even {volatile} would require that.
            let _cmp = cmp_ne_impl_i32::<u8>(0, *code_start);
            rt::check!(_cmp, v8_fatal, c"0 != *code_start");
        }
        Isolate::exit(isolate);
        Isolate::dispose(isolate);
        if !ab_allocator.is_null() {
            ((**(ab_allocator as *const *const ArrayBufferAllocatorVtable)).delete)(ab_allocator);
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
    unsafe fn destroy(this: *mut ShareModuleThread) { ShareModuleThread::destroy(this) }
}

pub static SHARE_MODULE_THREAD_VTABLE: rt::Const<(rt::VTable<ShareModuleThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ShareModuleThreadVtable {
            destroy: ShareModuleThread::destroy,
            delete: |p0| unsafe {
                ShareModuleThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ShareModuleThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModuleSharingBetweenIsolatesClosure {
    pub mutex: *mut Mutex,
    pub modules: *mut VectorNativeModuleSharedPtrAllocator,
}

impl TestModuleSharingBetweenIsolatesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module: shared_ptr<NativeModule>) {
        let _module = rt::guard(&raw mut module);
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex));
        VectorNativeModuleSharedPtrAllocator::emplace_back_13::<*mut shared_ptr<NativeModule>>(
            (*this).modules,
            &raw mut module,
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, module: shared_ptr<NativeModule>);
}

impl Call for TestModuleSharingBetweenIsolatesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, module: shared_ptr<NativeModule>) {
        TestModuleSharingBetweenIsolatesClosure::call(this, module)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            no_lazy_compilation = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
        );
        test_module_sharing_between_isolates();
    }
}

pub static COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_compilation_cache_uninitialized_test_two_isolates_share_native_module_test_test_info() {
    *COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CompilationCacheUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoIsolatesShareNativeModule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    310,
                );
                t_2.live()
            },
            get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(),
            SuiteApiResolverWasmUninitializedTestBase::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolverWasmUninitializedTestBase::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                310,
            ),
            UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest>>(TestFactoryImplVtable::<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest>::new_compilation_cache_uninitialized_test_two_isolates_share_native_module_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTestVtable {
        destroy: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest::destroy,
        delete: |p0| unsafe {
            CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            no_lazy_compilation = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_lazy_compilation, false)
        );
        rt::object!(enable_pku = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).memory_protection_keys, true));
        test_module_sharing_between_isolates();
    }
}

pub static COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_compilation_cache_uninitialized_test_two_isolates_share_native_module_with_pku_test_test_info() {
    *COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CompilationCacheUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoIsolatesShareNativeModuleWithPku".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(),
            SuiteApiResolverWasmUninitializedTestBase::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolverWasmUninitializedTestBase::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                315,
            ),
            UniquePtrCompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest>>(TestFactoryImplVtable::<CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest>::new_compilation_cache_uninitialized_test_two_isolates_share_native_module_with_pku_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILATION_CACHE_UNINITIALIZED_TEST_TWO_ISOLATES_SHARE_NATIVE_MODULE_WITH_PKU_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTestVtable {
        destroy: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest::destroy,
        delete: |p0| unsafe {
            CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilationCacheUninitializedTestTwoIsolatesShareNativeModuleWithPkuTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
