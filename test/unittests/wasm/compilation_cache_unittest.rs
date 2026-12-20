// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/compilation-cache-unittest.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming_ModuleCachingInterface;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_32a6d, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_4220, unique_ptr_4bad, unique_ptr_6ac4, unique_ptr_7494, unique_ptr_d7ef,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_shared_ptr_NativeModule;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_a67a9, base_CmpNEImpl_T_T_425_71631};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_ZoneBuffer, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::union::JSAny;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    kCodeSectionCode, kFunctionSectionCode, kTypeSectionCode, kWasmFunctionTypeCode, kWasmMagic, kWasmVersion,
};
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_opcodes::{kExprDrop, kExprEnd, kExprI32Const};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::make_shared_TestResolver_atomic_i32_ptr_0;
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_i32_u8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, GetTypeId_WasmUninitializedTestBase,
};
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WithWasmTrapHandlerMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_WasmUninitializedTestBase, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut TestResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut TestResolver, usize),
    pub destroy: unsafe fn(*mut TestResolver),
    pub delete: unsafe fn(*mut TestResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResolver {
    pub base: CompilationResultResolver,
    pub native_module_: CppGCManaged_Ptr<NativeModule>,
    pub pending_: *mut atomic_i32,
}

pub static TestResolver_VTABLE: rt::Const<(rt::VTable<TestResolver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestResolver_vtable {
        OnCompilationSucceeded: |p0, p1| unsafe { TestResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1)) },
        OnCompilationFailed: |p0, p1| unsafe { TestResolver::OnCompilationFailed(p0, rt::same_bytes(p1)) },
        destroy: TestResolver::dtor,
        delete: |p0| unsafe {
            TestResolver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TestResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestResolver_VTABLE.0.0.slots as *const rt::Table;
        CppGCManaged_Ptr::<NativeModule>::dtor(&raw mut (*this).native_module_);
        CompilationResultResolver::dtor(this as *mut CompilationResultResolver);
    }

    #[inline]
    pub unsafe fn new(pending: *mut atomic_i32) -> Self {
        let mut this = Self {
            base: CompilationResultResolver::new(),
            native_module_: CppGCManaged_Ptr::<NativeModule>::new(),
            pending_: pending,
        };
        this.base.vptr = &raw const TestResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, module: DirectHandle<WasmModuleObject>) {
        if !module.is_null() {
            CppGCManaged_Ptr::<NativeModule>::op_assign(
                &raw mut (*this).native_module_,
                &mut rt::scoped(WasmModuleObject::native_module(
                    module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            );
            __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
                (*this).pending_ as *mut __Cr___atomic_base_b8bb1<i32>,
                1,
                memory_order_seq_cst,
            );
        }
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> *mut NativeModule {
        CppGCManaged_Ptr::<NativeModule>::raw(&raw mut (*this).native_module_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamTester {
    pub internal_scope_: HandleScope,
    pub stream_: shared_ptr<StreamingDecoder, *mut StreamingDecoder>,
    pub test_resolver_: shared_ptr<TestResolver, *mut TestResolver>,
}

impl rt::Destroy for StreamTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamTester) { StreamTester::dtor(this) }
}

impl StreamTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<TestResolver, *mut TestResolver>::dtor(&raw mut (*this).test_resolver_);
        shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::dtor(&raw mut (*this).stream_);
        HandleScope::dtor(&raw mut (*this).internal_scope_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut test_resolver: shared_ptr<TestResolver, *mut TestResolver>) {
        let _test_resolver = rt::guard(&raw mut test_resolver);
        (*this).internal_scope_ = HandleScope::new(WasmExecutionTestBase::current_i_isolate());
        (*this).stream_ = shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::__Cr_new_2f63b();
        (*this).test_resolver_ = shared_ptr::<TestResolver, *mut TestResolver>::__Cr_new_T_d58d3(test_resolver);
        let i_isolate = WasmExecutionTestBase::current_i_isolate();
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, shared_ptr<StreamingDecoder, *mut StreamingDecoder>);
            *t_2.p() = WasmEngine::StartStreamingCompilation(
                GetWasmEngine(),
                WasmEnabledFeatures::FromIsolate(i_isolate),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                c"WebAssembly.compileStreaming()".as_ptr(),
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
                    TestResolver,
                >((*this).test_resolver_),
            );
            shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).stream_,
                t_2.live(),
            );
        }
        StreamingDecoder::InitializeIsolateSpecificInfo((*this).stream_.op_arrow(), i_isolate);
    }

    #[inline]
    pub unsafe fn OnBytesReceived(this: *mut Self, start: *const u8, length: usize) {
        StreamingDecoder::OnBytesReceived(
            (*this).stream_.op_arrow(),
            base_Vector_d161b::<u8>::new_T_usize(start, length),
        );
    }

    #[inline]
    pub unsafe fn FinishStream(this: *mut Self) {
        StreamingDecoder::Finish((*this).stream_.op_arrow(), &mut rt::scoped(__Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_new_5da57()).0, false);
    }
}

/// Create a valid module such that the bytes depend on {n}.
pub unsafe fn GetValidModuleBytes(zone: *mut Zone, n: u8) -> ZoneBuffer {
    let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
    let sigs = rt::room!(TestSignatures);
    rt::local!(builder, WasmModuleBuilder);
    WasmModuleBuilder::ctor(builder, zone);
    let _builder = rt::guard(builder);
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::v_v());
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list::<u8> {
            __begin_: &[kExprI32Const as u8, n, kExprDrop as u8, kExprEnd as u8] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
    buffer
}

pub unsafe fn SyncCompile(bytes: base_Vector_d161b<u8>) -> CppGCManaged_Ptr<NativeModule> {
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, WasmExecutionTestBase::current_i_isolate(), c"Test".as_ptr());
    let _thrower = rt::guard(thrower);
    let enabled_features = WasmEnabledFeatures::FromIsolate(WasmExecutionTestBase::current_i_isolate());
    let module: DirectHandle<WasmModuleObject> = {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_3, UniqueArray<u8, *mut u8>);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            WasmExecutionTestBase::current_i_isolate(),
            enabled_features,
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                    base_UniqueCopyOf_T_189_36b79::<u8>(t_3.p(), bytes);
                    t_3.live()
                });
                t_2.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked()
    };
    WasmModuleObject::native_module(module.op_arrow().internal_op_arrow_const_e867b().op_arrow())
}

/// Shared prefix.
pub static kPrefix: rt::Const<[u8; 22]> = rt::Const::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    (1 + 3) & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    kWasmFunctionTypeCode,
    0,
    0,
    kFunctionSectionCode as u8,
    2 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    0,
    kCodeSectionCode as u8,
    7 & ((1 << 7) - 1),
    1 & ((1 << 7) - 1),
    5,
]);

pub static kFunctionA: rt::Const<[u8; 5]> =
    rt::Const::new([0 & ((1 << 7) - 1), kExprI32Const as u8, 0 & ((1 << 7) - 1), kExprDrop as u8, kExprEnd as u8]);

pub static kFunctionB: rt::Const<[u8; 5]> =
    rt::Const::new([0 & ((1 << 7) - 1), kExprI32Const as u8, 1 & ((1 << 7) - 1), kExprDrop as u8, kExprEnd as u8]);

pub const kPrefixSize: usize = rt::len(kPrefix.p());

pub const kFunctionSize: usize = rt::len(kFunctionA.p());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTest_TestAsyncCache_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTest_TestAsyncCache_Test_vtable {
    pub destroy: unsafe fn(*mut CompilationCacheTest_TestAsyncCache_Test),
    pub delete: unsafe fn(*mut CompilationCacheTest_TestAsyncCache_Test),
    pub SetUp: unsafe fn(*mut CompilationCacheTest_TestAsyncCache_Test),
    pub TearDown: unsafe fn(*mut CompilationCacheTest_TestAsyncCache_Test),
    pub TestBody: unsafe fn(*mut CompilationCacheTest_TestAsyncCache_Test),
    pub Setup: unsafe fn(*mut CompilationCacheTest_TestAsyncCache_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilationCacheTest_TestAsyncCache_Test_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheTest_TestAsyncCache_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationCacheTest_TestAsyncCache_Test_vtable {
        destroy: CompilationCacheTest_TestAsyncCache_Test::dtor,
        delete: |p0| unsafe {
            CompilationCacheTest_TestAsyncCache_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilationCacheTest_TestAsyncCache_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilationCacheTest_TestAsyncCache_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CompilationCacheTest_TestAsyncCache_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmExecutionTestBase::InitIsolateOnce();
        let _internal_scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"CompilationCacheTester".as_ptr());
        let _zone = rt::guard(zone);
        let bufferA = GetValidModuleBytes(zone, 0);
        let bufferB = GetValidModuleBytes(zone, 1);
        let mut pending = atomic_i32::__Cr_new_T_c444d(3);
        let mut resolverA1 = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolverA1 = rt::guard(&raw mut resolverA1);
        let mut resolverA2 = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolverA2 = rt::guard(&raw mut resolverA2);
        let mut resolverB = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolverB = rt::guard(&raw mut resolverB);
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8, *mut u8>);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::AsyncCompile(
                GetWasmEngine(),
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::All(),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
                    TestResolver,
                >(resolverA1),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                        UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const bufferA);
                        t_3.live()
                    });
                    t_2.live()
                },
                c"WebAssembly.compile".as_ptr(),
            );
        }
        {
            rt::temp!(t_4, CompileTimeImports);
            rt::temp!(t_6, UniqueArray<u8, *mut u8>);
            rt::temp!(t_5, UniqueArray<u8, *const u8>);
            WasmEngine::AsyncCompile(
                GetWasmEngine(),
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::All(),
                {
                    CompileTimeImports::ctor(t_4.p());
                    t_4.live()
                },
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
                    TestResolver,
                >(resolverA2),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_5.p(), {
                        UniqueCopyOf_ZoneBuffer(t_6.p(), &raw const bufferA);
                        t_6.live()
                    });
                    t_5.live()
                },
                c"WebAssembly.compile".as_ptr(),
            );
        }
        {
            rt::temp!(t_7, CompileTimeImports);
            rt::temp!(t_9, UniqueArray<u8, *mut u8>);
            rt::temp!(t_8, UniqueArray<u8, *const u8>);
            WasmEngine::AsyncCompile(
                GetWasmEngine(),
                WasmExecutionTestBase::current_i_isolate(),
                WasmEnabledFeatures::All(),
                {
                    CompileTimeImports::ctor(t_7.p());
                    t_7.live()
                },
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_407_d4e4d::<
                    TestResolver,
                >(resolverB),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_8.p(), {
                        UniqueCopyOf_ZoneBuffer(t_9.p(), &raw const bufferB);
                        t_9.live()
                    });
                    t_8.live()
                },
                c"WebAssembly.compile".as_ptr(),
            );
        }
        while __atomic_base_i32_0::to_i32(&raw const pending.base.base) > 0 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                WasmExecutionTestBase::current_isolate(),
                message_loop_behavior::kDoNotWait,
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<NativeModule>(
            TestResolver::native_module(resolverA1.op_arrow()),
            TestResolver::native_module(resolverA2.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"resolverA1->native_module() == resolverA2->native_module()");
        let _cmp = base_CmpNEImpl_T_T_425_71631::<NativeModule>(
            TestResolver::native_module(resolverA1.op_arrow()),
            TestResolver::native_module(resolverB.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"resolverA1->native_module() != resolverB->native_module()");
    }
}

pub static CompilationCacheTest_TestAsyncCache_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilationCacheTest_TestAsyncCache_Test_test_info_() {
    *CompilationCacheTest_TestAsyncCache_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7494);
            string::ctor_0(t_1.p(), c"CompilationCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestAsyncCache".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_WasmExecutionTestBase(),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                    135,
                ),
                SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                    135,
                ),
                unique_ptr_7494::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompilationCacheTest_TestAsyncCache_Test>>(
                        TestFactoryImpl::<CompilationCacheTest_TestAsyncCache_Test>::internal_new_ccf8c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CompilationCacheTest_TestAsyncCache_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTest_TestStreamingCache_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTest_TestStreamingCache_Test_vtable {
    pub destroy: unsafe fn(*mut CompilationCacheTest_TestStreamingCache_Test),
    pub delete: unsafe fn(*mut CompilationCacheTest_TestStreamingCache_Test),
    pub SetUp: unsafe fn(*mut CompilationCacheTest_TestStreamingCache_Test),
    pub TearDown: unsafe fn(*mut CompilationCacheTest_TestStreamingCache_Test),
    pub TestBody: unsafe fn(*mut CompilationCacheTest_TestStreamingCache_Test),
    pub Setup: unsafe fn(*mut CompilationCacheTest_TestStreamingCache_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilationCacheTest_TestStreamingCache_Test_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheTest_TestStreamingCache_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationCacheTest_TestStreamingCache_Test_vtable {
        destroy: CompilationCacheTest_TestStreamingCache_Test::dtor,
        delete: |p0| unsafe {
            CompilationCacheTest_TestStreamingCache_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilationCacheTest_TestStreamingCache_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilationCacheTest_TestStreamingCache_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CompilationCacheTest_TestStreamingCache_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmExecutionTestBase::InitIsolateOnce();
        let mut pending = atomic_i32::__Cr_new_T_c444d(3);
        let mut resolverA1 = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolverA1 = rt::guard(&raw mut resolverA1);
        let mut resolverA2 = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolverA2 = rt::guard(&raw mut resolverA2);
        let mut resolverB = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolverB = rt::guard(&raw mut resolverB);
        rt::local!(testerA1, StreamTester);
        StreamTester::ctor(testerA1, shared_ptr::<TestResolver, *mut TestResolver>::__Cr_new_T_d58d3(resolverA1));
        let _testerA1 = rt::guard(testerA1);
        rt::local!(testerA2, StreamTester);
        StreamTester::ctor(testerA2, shared_ptr::<TestResolver, *mut TestResolver>::__Cr_new_T_d58d3(resolverA2));
        let _testerA2 = rt::guard(testerA2);
        rt::local!(testerB, StreamTester);
        StreamTester::ctor(testerB, shared_ptr::<TestResolver, *mut TestResolver>::__Cr_new_T_d58d3(resolverB));
        let _testerB = rt::guard(testerB);
        // Start receiving kPrefix bytes.
        StreamTester::OnBytesReceived(testerA1, kPrefix.p() as *const u8, kPrefixSize);
        StreamTester::OnBytesReceived(testerA2, kPrefix.p() as *const u8, kPrefixSize);
        StreamTester::OnBytesReceived(testerB, kPrefix.p() as *const u8, kPrefixSize);
        // Receive function bytes and start streaming compilation.
        StreamTester::OnBytesReceived(testerA1, kFunctionA.p() as *const u8, kFunctionSize);
        StreamTester::FinishStream(testerA1);
        StreamTester::OnBytesReceived(testerA2, kFunctionA.p() as *const u8, kFunctionSize);
        StreamTester::FinishStream(testerA2);
        StreamTester::OnBytesReceived(testerB, kFunctionB.p() as *const u8, kFunctionSize);
        StreamTester::FinishStream(testerB);
        while __atomic_base_i32_0::to_i32(&raw const pending.base.base) > 0 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                WasmExecutionTestBase::current_isolate(),
                message_loop_behavior::kDoNotWait,
            );
        }
        let native_module_A1 = TestResolver::native_module(resolverA1.op_arrow());
        let native_module_A2 = TestResolver::native_module(resolverA2.op_arrow());
        let native_module_B = TestResolver::native_module(resolverB.op_arrow());
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<NativeModule>(native_module_A1, native_module_A2);
        rt::check!(_cmp, V8_Fatal, c"native_module_A1 == native_module_A2");
        let _cmp = base_CmpNEImpl_T_T_425_71631::<NativeModule>(native_module_A1, native_module_B);
        rt::check!(_cmp, V8_Fatal, c"native_module_A1 != native_module_B");
    }
}

pub static CompilationCacheTest_TestStreamingCache_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilationCacheTest_TestStreamingCache_Test_test_info_() {
    *CompilationCacheTest_TestStreamingCache_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4220);
        string::ctor_0(t_1.p(), c"CompilationCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestStreamingCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                171,
            ),
            unique_ptr_4220::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompilationCacheTest_TestStreamingCache_Test>>(
                    TestFactoryImpl::<CompilationCacheTest_TestStreamingCache_Test>::internal_new_c703c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheTest_TestStreamingCache_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTest_TestStreamingAndSyncCache_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheTest_TestStreamingAndSyncCache_Test_vtable {
    pub destroy: unsafe fn(*mut CompilationCacheTest_TestStreamingAndSyncCache_Test),
    pub delete: unsafe fn(*mut CompilationCacheTest_TestStreamingAndSyncCache_Test),
    pub SetUp: unsafe fn(*mut CompilationCacheTest_TestStreamingAndSyncCache_Test),
    pub TearDown: unsafe fn(*mut CompilationCacheTest_TestStreamingAndSyncCache_Test),
    pub TestBody: unsafe fn(*mut CompilationCacheTest_TestStreamingAndSyncCache_Test),
    pub Setup:
        unsafe fn(*mut CompilationCacheTest_TestStreamingAndSyncCache_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilationCacheTest_TestStreamingAndSyncCache_Test_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheTest_TestStreamingAndSyncCache_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationCacheTest_TestStreamingAndSyncCache_Test_vtable {
        destroy: CompilationCacheTest_TestStreamingAndSyncCache_Test::dtor,
        delete: |p0| unsafe {
            CompilationCacheTest_TestStreamingAndSyncCache_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilationCacheTest_TestStreamingAndSyncCache_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilationCacheTest_TestStreamingAndSyncCache_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CompilationCacheTest_TestStreamingAndSyncCache_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        WasmExecutionTestBase::InitIsolateOnce();
        let mut pending = atomic_i32::__Cr_new_T_c444d(1);
        let mut resolver = make_shared_TestResolver_atomic_i32_ptr_0(&raw mut pending);
        let _resolver = rt::guard(&raw mut resolver);
        rt::local!(tester, StreamTester);
        StreamTester::ctor(tester, shared_ptr::<TestResolver, *mut TestResolver>::__Cr_new_T_d58d3(resolver));
        let _tester = rt::guard(tester);
        StreamTester::OnBytesReceived(tester, kPrefix.p() as *const u8, kPrefixSize);
        // Compile the same module synchronously to make sure we don't deadlock
        // waiting for streaming compilation to finish.
        let mut full_bytes = rt::room!(UniqueArray<u8, *mut u8>);
        UniqueArray::<u8, *mut u8>::base_New_usize_ecb4d(&raw mut full_bytes, kPrefixSize + kFunctionSize);
        let _full_bytes = rt::guard(&raw mut full_bytes);
        rt::memcpy_inline(
            UniqueArray::<u8, *mut u8>::begin(&raw const full_bytes) as *mut rt::c_void,
            kPrefix.p() as *const rt::c_void,
            kPrefixSize,
        );
        rt::memcpy_inline(
            UniqueArray::<u8, *mut u8>::begin(&raw const full_bytes).add(kPrefixSize) as *mut rt::c_void,
            kFunctionA.p() as *const rt::c_void,
            kFunctionSize,
        );
        let mut native_module_sync = SyncCompile(base_Vector_d161b::<u8>::base_new_T_59_166bb(
            UniqueArray::<u8, *mut u8>::base_as_span_const_05b4d(&raw const full_bytes),
        ));
        let _native_module_sync = rt::guard(&raw mut native_module_sync);
        // Streaming compilation should just discard its native module now and use the
        // one inserted in the cache by sync compilation.
        StreamTester::OnBytesReceived(tester, kFunctionA.p() as *const u8, kFunctionSize);
        StreamTester::FinishStream(tester);
        while __atomic_base_i32_0::to_i32(&raw const pending.base.base) > 0 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                WasmExecutionTestBase::current_isolate(),
                message_loop_behavior::kDoNotWait,
            );
        }
        let native_module_streaming = TestResolver::native_module(resolver.op_arrow());
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<NativeModule>(
            native_module_streaming,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module_sync),
        );
        rt::check!(_cmp, V8_Fatal, c"native_module_streaming == native_module_sync.raw()");
    }
}

pub static CompilationCacheTest_TestStreamingAndSyncCache_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompilationCacheTest_TestStreamingAndSyncCache_Test_test_info_() {
    *CompilationCacheTest_TestStreamingAndSyncCache_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ac4);
        string::ctor_0(t_1.p(), c"CompilationCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestStreamingAndSyncCache".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_6ac4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompilationCacheTest_TestStreamingAndSyncCache_Test>>(
                    TestFactoryImpl::<CompilationCacheTest_TestStreamingAndSyncCache_Test>::internal_new_4c2b7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheTest_TestStreamingAndSyncCache_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn TestModuleSharingBetweenIsolates() {
    let mut modules = vector_shared_ptr_NativeModule::new();
    let _modules = rt::guard(&raw mut modules);
    rt::local!(mutex, Mutex);
    Mutex::ctor(mutex);
    let _mutex = rt::guard(mutex);
    let register_module = TestModuleSharingBetweenIsolates_Lambda { mutex, modules: &raw mut modules };
    rt::local!(thread1, TestModuleSharingBetweenIsolates_ShareModuleThread);
    {
        rt::temp!(t_1, __Cr_function_fn_32a6d);
        TestModuleSharingBetweenIsolates_ShareModuleThread::ctor(thread1, c"ShareModuleThread1".as_ptr(), {
            __Cr_function_fn_32a6d::__Cr_ctor_Lambda_void_Lambda_647_f4e8e(t_1.p(), register_module);
            t_1.live()
        });
    }
    let _thread1 = rt::guard(thread1);
    rt::check!(Thread::Start(thread1 as *mut Thread), V8_Fatal, c"thread1.Start()");
    Thread::Join(thread1 as *mut Thread);
    // Start a second thread which should get the cached module.
    rt::local!(thread2, TestModuleSharingBetweenIsolates_ShareModuleThread);
    {
        rt::temp!(t_2, __Cr_function_fn_32a6d);
        TestModuleSharingBetweenIsolates_ShareModuleThread::ctor(thread2, c"ShareModuleThread2".as_ptr(), {
            __Cr_function_fn_32a6d::__Cr_ctor_Lambda_void_Lambda_647_f4e8e(t_2.p(), register_module);
            t_2.live()
        });
    }
    let _thread2 = rt::guard(thread2);
    rt::check!(Thread::Start(thread2 as *mut Thread), V8_Fatal, c"thread2.Start()");
    Thread::Join(thread2 as *mut Thread);
    let _cmp = CmpEQImpl_i32_usize(2, vector_shared_ptr_NativeModule::size(&raw const modules));
    rt::check!(_cmp, V8_Fatal, c"2 == modules.size()");
    let _cmp = base_CmpEQImpl_T_T_424_a67a9::<NativeModule>(
        (*vector_shared_ptr_NativeModule::op_index(&raw mut modules, 0)).get(),
        (*vector_shared_ptr_NativeModule::op_index(&raw mut modules, 1)).get(),
    );
    rt::check!(_cmp, V8_Fatal, c"modules[0].get() == modules[1].get()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModuleSharingBetweenIsolates_ShareModuleThread {
    pub base: Thread,
    pub register_module_: __Cr_function_fn_32a6d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModuleSharingBetweenIsolates_ShareModuleThread_vtable {
    pub destroy: unsafe fn(*mut TestModuleSharingBetweenIsolates_ShareModuleThread),
    pub delete: unsafe fn(*mut TestModuleSharingBetweenIsolates_ShareModuleThread),
    pub Run: unsafe fn(*mut TestModuleSharingBetweenIsolates_ShareModuleThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TestModuleSharingBetweenIsolates_ShareModuleThread),
    pub Dispatch: unsafe fn(*mut TestModuleSharingBetweenIsolates_ShareModuleThread),
}

impl rt::Destroy for TestModuleSharingBetweenIsolates_ShareModuleThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestModuleSharingBetweenIsolates_ShareModuleThread) {
        TestModuleSharingBetweenIsolates_ShareModuleThread::dtor(this)
    }
}

pub static TestModuleSharingBetweenIsolates_ShareModuleThread_VTABLE: rt::Const<(
    rt::VTable<TestModuleSharingBetweenIsolates_ShareModuleThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestModuleSharingBetweenIsolates_ShareModuleThread_vtable {
        destroy: TestModuleSharingBetweenIsolates_ShareModuleThread::dtor,
        delete: |p0| unsafe {
            TestModuleSharingBetweenIsolates_ShareModuleThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TestModuleSharingBetweenIsolates_ShareModuleThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl TestModuleSharingBetweenIsolates_ShareModuleThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const TestModuleSharingBetweenIsolates_ShareModuleThread_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_32a6d::__Cr_dtor_cd9bd(&raw mut (*this).register_module_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8, register_module: *mut __Cr_function_fn_32a6d) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(name, 0));
        (*this).base.vptr =
            &raw const TestModuleSharingBetweenIsolates_ShareModuleThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).register_module_ = __Cr_function_fn_32a6d::__Cr_new_function_fn_ref_8b0d7(register_module);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(isolate_create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(isolate_create_params);
        let _isolate_create_params = rt::guard(isolate_create_params);
        let ab_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
        (*isolate_create_params).array_buffer_allocator = ab_allocator;
        let isolate = Isolate::New(isolate_create_params);
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        Isolate::Enter(isolate);
        {
            let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
            Context::Enter(Local::<Context>::op_arrow(&Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            )));
            let mut full_bytes = rt::room!(UniqueArray<u8, *mut u8>);
            UniqueArray::<u8, *mut u8>::base_New_usize_ecb4d(&raw mut full_bytes, kPrefixSize + kFunctionSize);
            let _full_bytes = rt::guard(&raw mut full_bytes);
            rt::memcpy_inline(
                UniqueArray::<u8, *mut u8>::begin(&raw const full_bytes) as *mut rt::c_void,
                kPrefix.p() as *const rt::c_void,
                kPrefixSize,
            );
            rt::memcpy_inline(
                UniqueArray::<u8, *mut u8>::begin(&raw const full_bytes).add(kPrefixSize) as *mut rt::c_void,
                kFunctionA.p() as *const rt::c_void,
                kFunctionSize,
            );
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, i_isolate, c"Test".as_ptr());
            let _thrower = rt::guard(thrower);
            let mut native_module: CppGCManaged_Ptr<NativeModule> = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                WasmModuleObject::native_module(
                    WasmEngine::SyncCompile(
                        GetWasmEngine(),
                        i_isolate,
                        WasmEnabledFeatures::All(),
                        {
                            CompileTimeImports::ctor(t_1.p());
                            t_1.live()
                        },
                        thrower,
                        {
                            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), &raw mut full_bytes);
                            t_2.live()
                        },
                        basic_string_view::<i8, char_traits_i8>::new(),
                        MaybeDirectHandle::<Map>::new(),
                    )
                    .ToHandleChecked()
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
            };
            let _native_module = rt::guard(&raw mut native_module);
            __Cr_function_fn_32a6d::call_shared_ptr_NativeModule(
                &raw const (*this).register_module_,
                CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_0c017(&raw mut native_module),
            );
            // Check that we can access the code (see https://crbug.com/1280451).
            rt::local!(code_ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(code_ref_scope);
            let _code_ref_scope = rt::guard(code_ref_scope);
            let code_start = WasmCode::instructions(NativeModule::GetCode(
                CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module),
                0,
            ))
            .begin();
            // Use the loaded value in a CHECK to prevent the compiler from just
            // optimizing it away. Even {volatile} would require that.
            let _cmp = CmpNEImpl_i32_u8(0, *code_start);
            rt::check!(_cmp, V8_Fatal, c"0 != *code_start");
        }
        Isolate::Exit(isolate);
        Isolate::Dispose(isolate);
        if !ab_allocator.is_null() {
            ((**(ab_allocator as *const *const ArrayBuffer_Allocator_vtable)).delete)(ab_allocator);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestModuleSharingBetweenIsolates_Lambda {
    pub mutex: *mut Mutex,
    pub modules: *mut vector_shared_ptr_NativeModule,
}

impl TestModuleSharingBetweenIsolates_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut module: shared_ptr<NativeModule, *mut NativeModule>) {
        let _module = rt::guard(&raw mut module);
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex));
        vector_shared_ptr_NativeModule::__Cr_emplace_back_T_1091_0c095((*this).modules, &raw mut module);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_vtable {
    pub destroy: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test),
    pub delete: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test),
    pub SetUp: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test),
    pub TearDown: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test),
    pub TestBody: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test),
    pub Setup: unsafe fn(
        *mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_vtable {
        destroy: CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test::dtor,
        delete: |p0| unsafe {
            CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_lazy_compilation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_lazy_compilation,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            false,
        );
        let _no_lazy_compilation = rt::guard(no_lazy_compilation);
        TestModuleSharingBetweenIsolates();
    }
}

pub static CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_test_info_() {
    *CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7ef);
        string::ctor_0(t_1.p(), c"CompilationCacheUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoIsolatesShareNativeModule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                310,
            ),
            unique_ptr_d7ef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test>,
                >(TestFactoryImpl::<
                    CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test,
                >::internal_new_dee88());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheUninitializedTest_TwoIsolatesShareNativeModule_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_vtable {
    pub destroy: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test),
    pub delete: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test),
    pub SetUp: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test),
    pub TearDown: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test),
    pub TestBody: unsafe fn(*mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test),
    pub Setup: unsafe fn(
        *mut CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_VTABLE: rt::Const<(
    rt::VTable<CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_vtable {
        destroy: CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test::dtor,
        delete: |p0| unsafe {
            CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_lazy_compilation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_lazy_compilation,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            false,
        );
        let _no_lazy_compilation = rt::guard(no_lazy_compilation);
        rt::local!(enable_pku, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(enable_pku, &raw mut (*v8_flags.p()).memory_protection_keys, true);
        let _enable_pku = rt::guard(enable_pku);
        TestModuleSharingBetweenIsolates();
    }
}

pub static CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_test_info_() {
    *CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bad);
        string::ctor_0(t_1.p(), c"CompilationCacheUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoIsolatesShareNativeModuleWithPku".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/compilation-cache-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_4bad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test>,
                >(TestFactoryImpl::<
                    CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test,
                >::internal_new_eccd2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilationCacheUninitializedTest_TwoIsolatesShareNativeModuleWithPku_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}
