// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-shared-engine-unittest.cc

use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_local_handle::{HandleScope, Local_Context, MaybeLocal_ObjectTemplate, MaybeLocal_Value};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{shared_ptr_CompilationResultResolver, shared_ptr_NativeModule};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_ZoneBuffer};
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Allocator, unique_ptr_InstantiationResultResolver, unique_ptr_Zone, unique_ptr_const_i8_array,
};
use crate::src::copies::lib::__vector::vector::vector_WasmFunction;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_WasmInstanceObject, DirectHandle_WasmModuleObject, Handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map};
use crate::src::init::v8::V8;
use crate::src::objects::casting::Cast_WasmInstanceObject_Object_Handle;
use crate::src::objects::heap_object::{HeapObject, IsWasmInstanceObject};
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::{CompilationResultResolver, GetWasmEngine, InstantiationResultResolver, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprI32Const};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tier::execution_tier;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_module_runner::{CallWasmFunctionForTesting, CompileAndInstantiateForTesting};
use crate::test_::unittests::copies::lib::__functional::function::__Cr_function_fn_dd7c2;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_08cb, make_unique_4f3a, make_unique_573a, make_unique_5b45, make_unique_71e8,
    make_unique_8ee5_NewIsolateScope_ptr_ref, make_unique_91c6, make_unique_fdae, unique_ptr_07cc, unique_ptr_2c3b,
    unique_ptr_5b7e, unique_ptr_7694, unique_ptr_MockCompilationResolver, unique_ptr_bbd7, unique_ptr_d79e,
};
use crate::test_::unittests::copies::lib::list::{
    __list_iterator_ThreadWithNewIsolate_void_ptr, list_ThreadWithNewIsolate,
    op_ne___list_iterator_ThreadWithNewIsolate_void_ptr_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmUninitializedTestBase, SuiteApiResolver_WasmUninitializedTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::WasmUninitializedTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Create a new Isolate and a context and enter both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewIsolateScope {
    pub isolate_: *mut Isolate,
    pub array_buffer_allocator_: unique_ptr_Allocator,
    pub zone_: unique_ptr_Zone,
}

impl rt::Destroy for NewIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NewIsolateScope) { NewIsolateScope::dtor(this) }
}

impl NewIsolateScope {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            isolate_: Isolate::Allocate(),
            array_buffer_allocator_: unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
                ArrayBuffer_Allocator::NewDefaultAllocator(),
            ),
            zone_: unique_ptr_Zone::new_default_delete_Zone_0(),
        };
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = this.array_buffer_allocator_.get();
        Isolate::Initialize(this.isolate_, create_params);
        Isolate::Enter(Self::v8_isolate(&raw mut this));
        let _handle_scope = rt::scoped(HandleScope::new(Self::v8_isolate(&raw mut this)));
        Context::Enter(Local_Context::op_arrow(&Context::New(
            Self::v8_isolate(&raw mut this),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
        let p_1 = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::ctor(
            p_1,
            crate::src::execution::isolate::Isolate::allocator(Self::isolate(&raw mut this)),
            c"NewIsolateScope".as_ptr(),
        );
        unique_ptr_Zone::reset(&raw mut this.zone_, p_1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Zone::reset(&raw mut (*this).zone_, std::ptr::null_mut::<Zone>());
        Isolate::Exit(Self::v8_isolate(this));
        Isolate::Dispose((*this).isolate_);
        unique_ptr_Zone::dtor(&raw mut (*this).zone_);
        unique_ptr_Allocator::dtor(&raw mut (*this).array_buffer_allocator_);
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_.get() }

    #[inline]
    pub unsafe fn v8_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn CompileAndInstantiate(this: *mut Self, buffer: *mut ZoneBuffer) -> DirectHandle_WasmInstanceObject {
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, Self::isolate(this), c"CompileAndInstantiate".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let instance = CompileAndInstantiateForTesting(
            Self::isolate(this),
            &raw mut thrower,
            VectorOf_ZoneBuffer_ref(buffer).to_Vector_const_u8_u8(),
        );
        instance.ToHandleChecked()
    }

    #[inline]
    pub unsafe fn ImportInstance(
        this: *mut Self,
        mut shared_module: shared_ptr_NativeModule,
    ) -> DirectHandle_WasmInstanceObject {
        let _shared_module = rt::guard(&raw mut shared_module);
        let module_object = WasmEngine::ImportNativeModule(
            GetWasmEngine(),
            Self::isolate(this),
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(shared_module),
            string_view::__Cr_new_41bb1(),
        );
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, Self::isolate(this), c"ImportInstance".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let instance = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            Self::isolate(this),
            &raw mut thrower,
            module_object,
            MaybeDirectHandle_JSReceiver::new(),
            MaybeDirectHandle_Map::new(),
        );
        instance.ToHandleChecked()
    }

    #[inline]
    pub unsafe fn ExportInstance(
        this: *mut Self,
        instance: DirectHandle_WasmInstanceObject,
    ) -> shared_ptr_NativeModule {
        CppGCManaged_NativeModule_Ptr::internal_as_shared_ptr_c593a(
            &mut rt::scoped(WasmModuleObject::native_module(
                WasmInstanceObject::module_object(instance.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ))
            .0,
        )
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, instance: DirectHandle_WasmInstanceObject) -> i32 {
        CallWasmFunctionForTesting(
            Self::isolate(this),
            instance,
            c"main".as_ptr(),
            Vector_const_DirectHandle_Object::new(),
            std::ptr::null_mut::<unique_ptr_const_i8_array>(),
        )
    }
}

// A thread that executes a callback in a new isolate and context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithNewIsolate {
    pub base: SandboxableThread,
    pub callback_: __Cr_function_fn_dd7c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithNewIsolate_vtable {
    pub destroy: unsafe fn(*mut ThreadWithNewIsolate),
    pub delete: unsafe fn(*mut ThreadWithNewIsolate),
    pub Run: unsafe fn(*mut ThreadWithNewIsolate),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadWithNewIsolate),
    pub Dispatch: unsafe fn(*mut ThreadWithNewIsolate),
}

impl rt::Destroy for ThreadWithNewIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithNewIsolate) { ThreadWithNewIsolate::dtor(this) }
}

pub static ThreadWithNewIsolate_VTABLE: rt::Const<(rt::VTable<ThreadWithNewIsolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadWithNewIsolate_vtable {
            destroy: ThreadWithNewIsolate::dtor,
            delete: |p0| unsafe {
                ThreadWithNewIsolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ThreadWithNewIsolate::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl ThreadWithNewIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ThreadWithNewIsolate_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_dd7c2::dtor(&raw mut (*this).callback_);
        SandboxableThread::dtor(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, callback: *mut __Cr_function_fn_dd7c2) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"ThreadWithNewIsolate".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const ThreadWithNewIsolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).callback_ = __Cr_function_fn_dd7c2::new(callback);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut isolate = NewIsolateScope::new();
        let _isolate = rt::guard(&raw mut isolate);
        __Cr_function_fn_dd7c2::call(&raw const (*this).callback_, &raw mut isolate);
    }
}

pub unsafe fn BuildReturnConstantModule(mut zone: *mut Zone, constant: i32) -> *mut ZoneBuffer {
    let sigs = rt::room!(TestSignatures);
    let buffer = Zone::New_ZoneBuffer_Zone_ptr_ref(zone, &raw mut zone);
    let builder = Zone::New_WasmModuleBuilder_Zone_ptr_ref(zone, &raw mut zone);
    let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_v());
    WasmModuleBuilder::AddExport(
        WasmFunctionBuilder::builder(f),
        string_view { __data_: c"main".as_ptr(), __size_: 4 },
        f,
    );
    WasmFunctionBuilder::EmitCode(
        f,
        initializer_list_const_u8 {
            __begin_: &[
                kExprI32Const as u8,
                ((constant & ((1 << 7) - 1)) | 0x80) as u8,
                ((constant >> 7) & ((1 << 7) - 1)) as u8,
                kExprEnd as u8,
            ] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    WasmModuleBuilder::WriteTo(builder, buffer);
    buffer
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockInstantiationResolver_vtable {
    pub OnInstantiationSucceeded: unsafe fn(*mut MockInstantiationResolver, usize),
    pub OnInstantiationFailed: unsafe fn(*mut MockInstantiationResolver, usize),
    pub destroy: unsafe fn(*mut MockInstantiationResolver),
    pub delete: unsafe fn(*mut MockInstantiationResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockInstantiationResolver {
    pub base: InstantiationResultResolver,
    pub out_instance_: *mut Handle_Object,
}

pub static MockInstantiationResolver_VTABLE: rt::Const<(rt::VTable<MockInstantiationResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockInstantiationResolver_vtable {
            OnInstantiationSucceeded: |p0, p1| unsafe {
                MockInstantiationResolver::OnInstantiationSucceeded(p0, rt::same_bytes(p1))
            },
            OnInstantiationFailed: |p0, p1| unsafe {
                MockInstantiationResolver::OnInstantiationFailed(p0, rt::same_bytes(p1))
            },
            destroy: MockInstantiationResolver::dtor,
            delete: |p0| unsafe {
                MockInstantiationResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl MockInstantiationResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstantiationResultResolver::dtor(this as *mut InstantiationResultResolver); }

    #[inline]
    pub unsafe fn new(out_instance: *mut Handle_Object) -> Self {
        let mut this = Self { base: InstantiationResultResolver::new(), out_instance_: out_instance };
        this.base.vptr = &raw const MockInstantiationResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnInstantiationSucceeded(this: *mut Self, result: DirectHandle_WasmInstanceObject) {
        *(*(*this).out_instance_).base.location() =
            HeapObject::ptr(&raw const (*result.op_arrow().op_arrow().op_arrow()).base.base.base);
    }

    #[inline]
    pub unsafe fn OnInstantiationFailed(this: *mut Self, error_reason: DirectHandle_JSAny) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockCompilationResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut MockCompilationResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut MockCompilationResolver, usize),
    pub destroy: unsafe fn(*mut MockCompilationResolver),
    pub delete: unsafe fn(*mut MockCompilationResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockCompilationResolver {
    pub base: CompilationResultResolver,
    pub isolate_: *mut NewIsolateScope,
    pub out_instance_: *mut Handle_Object,
}

pub static MockCompilationResolver_VTABLE: rt::Const<(rt::VTable<MockCompilationResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockCompilationResolver_vtable {
            OnCompilationSucceeded: |p0, p1| unsafe {
                MockCompilationResolver::OnCompilationSucceeded(p0, rt::same_bytes(p1))
            },
            OnCompilationFailed: |p0, p1| unsafe {
                MockCompilationResolver::OnCompilationFailed(p0, rt::same_bytes(p1))
            },
            destroy: MockCompilationResolver::dtor,
            delete: |p0| unsafe {
                MockCompilationResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl MockCompilationResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationResultResolver::dtor(this as *mut CompilationResultResolver); }

    #[inline]
    pub unsafe fn new(isolate: *mut NewIsolateScope, out_instance: *mut Handle_Object) -> Self {
        let mut this = Self { base: CompilationResultResolver::new(), isolate_: isolate, out_instance_: out_instance };
        this.base.vptr = &raw const MockCompilationResolver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnCompilationSucceeded(this: *mut Self, result: DirectHandle_WasmModuleObject) {
        WasmEngine::AsyncInstantiate(
            GetWasmEngine(),
            NewIsolateScope::isolate((*this).isolate_),
            unique_ptr_InstantiationResultResolver::new_de06(
                &mut rt::scoped(make_unique_5b45((*this).out_instance_)).0,
            ),
            result,
            MaybeDirectHandle_JSReceiver::new(),
        );
    }

    #[inline]
    pub unsafe fn OnCompilationFailed(this: *mut Self, error_reason: DirectHandle_JSAny) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn PumpMessageLoop(isolate: *mut NewIsolateScope) {
    crate::src::libplatform::default_platform::PumpMessageLoop(
        V8::GetCurrentPlatform(),
        NewIsolateScope::v8_isolate(isolate),
        message_loop_behavior::kWaitForWork,
    );
    crate::src::execution::microtask_queue::MicrotaskQueue::RunMicrotasks(
        crate::src::execution::isolate::Isolate::default_microtask_queue(NewIsolateScope::isolate(isolate)),
        NewIsolateScope::isolate(isolate),
    );
}

pub unsafe fn CompileAndInstantiateAsync(
    isolate: *mut NewIsolateScope,
    buffer: *mut ZoneBuffer,
) -> DirectHandle_WasmInstanceObject {
    let mut maybe_instance = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
        NewIsolateScope::isolate(isolate),
    );
    let enabled_features = WasmEnabledFeatures::FromIsolate(NewIsolateScope::isolate(isolate));
    let kAPIMethodName: *const i8 = c"Test.CompileAndInstantiateAsync".as_ptr();
    {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_4, unique_ptr_MockCompilationResolver);
        rt::temp!(t_3, UniqueArray_u8);
        rt::temp!(t_2, UniqueArray_const_u8);
        WasmEngine::AsyncCompile(
            GetWasmEngine(),
            NewIsolateScope::isolate(isolate),
            enabled_features,
            {
                CompileTimeImports::ctor(t_1.p());
                t_1.live()
            },
            shared_ptr_CompilationResultResolver::new_e258({
                *t_4.p() = make_unique_8ee5_NewIsolateScope_ptr_ref(isolate, &raw mut maybe_instance);
                t_4.live()
            }),
            {
                UniqueArray_const_u8::ctor_u8(t_2.p(), {
                    UniqueCopyOf_ZoneBuffer(t_3.p(), buffer);
                    t_3.live()
                });
                t_2.live()
            },
            kAPIMethodName,
        );
    }
    while !IsWasmInstanceObject(maybe_instance.op_deref()) {
        PumpMessageLoop(isolate);
    }
    let instance = DirectHandle_WasmInstanceObject::new_WasmInstanceObject(Cast_WasmInstanceObject_Object_Handle(
        maybe_instance,
        SourceLocation::CurrentIfDebug(),
    ));
    instance
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunSeparated_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunSeparated_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTest_RunSeparated_Test),
    pub delete: unsafe fn(*mut WasmSharedEngineTest_RunSeparated_Test),
    pub SetUp: unsafe fn(*mut WasmSharedEngineTest_RunSeparated_Test),
    pub TearDown: unsafe fn(*mut WasmSharedEngineTest_RunSeparated_Test),
    pub TestBody: unsafe fn(*mut WasmSharedEngineTest_RunSeparated_Test),
    pub Setup: unsafe fn(*mut WasmSharedEngineTest_RunSeparated_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSharedEngineTest_RunSeparated_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTest_RunSeparated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTest_RunSeparated_Test_vtable {
        destroy: WasmSharedEngineTest_RunSeparated_Test::dtor,
        delete: |p0| unsafe {
            WasmSharedEngineTest_RunSeparated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSharedEngineTest_RunSeparated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSharedEngineTest_RunSeparated_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut isolate = NewIsolateScope::new();
            let _isolate = rt::guard(&raw mut isolate);
            let _scope =
                rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = BuildReturnConstantModule(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::CompileAndInstantiate(&raw mut isolate, buffer);
            let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(&raw mut isolate, instance));
            rt::check!(_cmp, V8_Fatal, c"23 == isolate.Run(instance)");
        }
        {
            let mut isolate = NewIsolateScope::new();
            let _isolate_2 = rt::guard(&raw mut isolate);
            let _scope_2 =
                rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = BuildReturnConstantModule(NewIsolateScope::zone(&raw const isolate), 42);
            let instance = NewIsolateScope::CompileAndInstantiate(&raw mut isolate, buffer);
            let _cmp = CmpEQImpl_i32_i32(42, NewIsolateScope::Run(&raw mut isolate, instance));
            rt::check!(_cmp, V8_Fatal, c"42 == isolate.Run(instance)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSharedEngineTest_RunSeparated_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSharedEngineTest_RunSeparated_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSharedEngineTest_RunSeparated_Test_test_info_() {
    *WasmSharedEngineTest_RunSeparated_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c3b);
        string::ctor_0(t_1.p(), c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunSeparated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                179,
            ),
            unique_ptr_2c3b::release({
                *t_4.p() = make_unique_4f3a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSharedEngineTest_RunSeparated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunImported_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunImported_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTest_RunImported_Test),
    pub delete: unsafe fn(*mut WasmSharedEngineTest_RunImported_Test),
    pub SetUp: unsafe fn(*mut WasmSharedEngineTest_RunImported_Test),
    pub TearDown: unsafe fn(*mut WasmSharedEngineTest_RunImported_Test),
    pub TestBody: unsafe fn(*mut WasmSharedEngineTest_RunImported_Test),
    pub Setup: unsafe fn(*mut WasmSharedEngineTest_RunImported_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSharedEngineTest_RunImported_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTest_RunImported_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTest_RunImported_Test_vtable {
        destroy: WasmSharedEngineTest_RunImported_Test::dtor,
        delete: |p0| unsafe {
            WasmSharedEngineTest_RunImported_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSharedEngineTest_RunImported_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSharedEngineTest_RunImported_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut module = shared_ptr_NativeModule::new();
        let _module = rt::guard(&raw mut module);
        {
            let mut isolate = NewIsolateScope::new();
            let _isolate = rt::guard(&raw mut isolate);
            let _scope =
                rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = BuildReturnConstantModule(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::CompileAndInstantiate(&raw mut isolate, buffer);
            shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(
                &raw mut module,
                &mut rt::scoped(NewIsolateScope::ExportInstance(&raw mut isolate, instance)).0,
            );
            let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(&raw mut isolate, instance));
            rt::check!(_cmp, V8_Fatal, c"23 == isolate.Run(instance)");
        }
        {
            let mut isolate = NewIsolateScope::new();
            let _isolate_2 = rt::guard(&raw mut isolate);
            let _scope_2 =
                rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let instance = NewIsolateScope::ImportInstance(
                &raw mut isolate,
                shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(module),
            );
            let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(&raw mut isolate, instance));
            rt::check!(_cmp, V8_Fatal, c"23 == isolate.Run(instance)");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSharedEngineTest_RunImported_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSharedEngineTest_RunImported_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSharedEngineTest_RunImported_Test_test_info_() {
    *WasmSharedEngineTest_RunImported_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7694);
        string::ctor_0(t_1.p(), c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunImported".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                198,
            ),
            unique_ptr_7694::release({
                *t_4.p() = make_unique_fdae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSharedEngineTest_RunImported_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingSync_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingSync_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingSync_Test),
    pub delete: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingSync_Test),
    pub SetUp: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingSync_Test),
    pub TearDown: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingSync_Test),
    pub TestBody: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingSync_Test),
    pub Setup:
        unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingSync_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSharedEngineTest_RunThreadedBuildingSync_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTest_RunThreadedBuildingSync_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTest_RunThreadedBuildingSync_Test_vtable {
        destroy: WasmSharedEngineTest_RunThreadedBuildingSync_Test::dtor,
        delete: |p0| unsafe {
            WasmSharedEngineTest_RunThreadedBuildingSync_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSharedEngineTest_RunThreadedBuildingSync_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSharedEngineTest_RunThreadedBuildingSync_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(thread1, ThreadWithNewIsolate);
        {
            rt::large_temp!(t_1, __Cr_function_fn_dd7c2);
            __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_34b07(
                t_1.p(),
                WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218 { _empty: 0 },
            );
            ThreadWithNewIsolate::ctor(thread1, t_1.live());
        }
        let _thread1 = rt::guard(thread1);
        rt::large!(thread2, ThreadWithNewIsolate);
        {
            rt::large_temp!(t_2, __Cr_function_fn_dd7c2);
            __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_afba5(
                t_2.p(),
                WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225 { _empty: 0 },
            );
            ThreadWithNewIsolate::ctor(thread2, t_2.live());
        }
        let _thread2 = rt::guard(thread2);
        rt::check!(Thread::Start(thread1 as *mut Thread), V8_Fatal, c"thread1.Start()");
        rt::check!(Thread::Start(thread2 as *mut Thread), V8_Fatal, c"thread2.Start()");
        Thread::Join(thread1 as *mut Thread);
        Thread::Join(thread2 as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSharedEngineTest_RunThreadedBuildingSync_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSharedEngineTest_RunThreadedBuildingSync_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSharedEngineTest_RunThreadedBuildingSync_Test_test_info_() {
    *WasmSharedEngineTest_RunThreadedBuildingSync_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d79e);
        string::ctor_0(t_1.p(), c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunThreadedBuildingSync".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_d79e::release({
                *t_4.p() = make_unique_08cb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSharedEngineTest_RunThreadedBuildingSync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218 {
    pub _empty: u8,
}

impl WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_218 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = BuildReturnConstantModule(NewIsolateScope::zone(isolate), 23);
        let instance = NewIsolateScope::CompileAndInstantiate(isolate, buffer);
        let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"23 == isolate->Run(instance)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225 {
    pub _empty: u8,
}

impl WasmSharedEngineTest_RunThreadedBuildingSync_Test_TestBody_Lambda_225 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = BuildReturnConstantModule(NewIsolateScope::zone(isolate), 42);
        let instance = NewIsolateScope::CompileAndInstantiate(isolate, buffer);
        let _cmp = CmpEQImpl_i32_i32(42, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"42 == isolate->Run(instance)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingAsync_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingAsync_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test),
    pub delete: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test),
    pub SetUp: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test),
    pub TearDown: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test),
    pub TestBody: unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test),
    pub Setup:
        unsafe fn(*mut WasmSharedEngineTest_RunThreadedBuildingAsync_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSharedEngineTest_RunThreadedBuildingAsync_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTest_RunThreadedBuildingAsync_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTest_RunThreadedBuildingAsync_Test_vtable {
        destroy: WasmSharedEngineTest_RunThreadedBuildingAsync_Test::dtor,
        delete: |p0| unsafe {
            WasmSharedEngineTest_RunThreadedBuildingAsync_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSharedEngineTest_RunThreadedBuildingAsync_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSharedEngineTest_RunThreadedBuildingAsync_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(thread1, ThreadWithNewIsolate);
        {
            rt::large_temp!(t_1, __Cr_function_fn_dd7c2);
            __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_efca2(
                t_1.p(),
                WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239 { _empty: 0 },
            );
            ThreadWithNewIsolate::ctor(thread1, t_1.live());
        }
        let _thread1 = rt::guard(thread1);
        rt::large!(thread2, ThreadWithNewIsolate);
        {
            rt::large_temp!(t_2, __Cr_function_fn_dd7c2);
            __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_ce494(
                t_2.p(),
                WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246 { _empty: 0 },
            );
            ThreadWithNewIsolate::ctor(thread2, t_2.live());
        }
        let _thread2 = rt::guard(thread2);
        rt::check!(Thread::Start(thread1 as *mut Thread), V8_Fatal, c"thread1.Start()");
        rt::check!(Thread::Start(thread2 as *mut Thread), V8_Fatal, c"thread2.Start()");
        Thread::Join(thread1 as *mut Thread);
        Thread::Join(thread2 as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSharedEngineTest_RunThreadedBuildingAsync_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSharedEngineTest_RunThreadedBuildingAsync_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSharedEngineTest_RunThreadedBuildingAsync_Test_test_info_() {
    *WasmSharedEngineTest_RunThreadedBuildingAsync_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bbd7);
        string::ctor_0(t_1.p(), c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunThreadedBuildingAsync".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_bbd7::release({
                *t_4.p() = make_unique_91c6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSharedEngineTest_RunThreadedBuildingAsync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239 {
    pub _empty: u8,
}

impl WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_239 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = BuildReturnConstantModule(NewIsolateScope::zone(isolate), 23);
        let instance = CompileAndInstantiateAsync(isolate, buffer);
        let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"23 == isolate->Run(instance)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246 {
    pub _empty: u8,
}

impl WasmSharedEngineTest_RunThreadedBuildingAsync_Test_TestBody_Lambda_246 {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let buffer = BuildReturnConstantModule(NewIsolateScope::zone(isolate), 42);
        let instance = CompileAndInstantiateAsync(isolate, buffer);
        let _cmp = CmpEQImpl_i32_i32(42, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"42 == isolate->Run(instance)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedExecution_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedExecution_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTest_RunThreadedExecution_Test),
    pub delete: unsafe fn(*mut WasmSharedEngineTest_RunThreadedExecution_Test),
    pub SetUp: unsafe fn(*mut WasmSharedEngineTest_RunThreadedExecution_Test),
    pub TearDown: unsafe fn(*mut WasmSharedEngineTest_RunThreadedExecution_Test),
    pub TestBody: unsafe fn(*mut WasmSharedEngineTest_RunThreadedExecution_Test),
    pub Setup:
        unsafe fn(*mut WasmSharedEngineTest_RunThreadedExecution_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSharedEngineTest_RunThreadedExecution_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTest_RunThreadedExecution_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTest_RunThreadedExecution_Test_vtable {
        destroy: WasmSharedEngineTest_RunThreadedExecution_Test::dtor,
        delete: |p0| unsafe {
            WasmSharedEngineTest_RunThreadedExecution_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSharedEngineTest_RunThreadedExecution_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSharedEngineTest_RunThreadedExecution_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut module = shared_ptr_NativeModule::new();
        let _module = rt::guard(&raw mut module);
        {
            let mut isolate = NewIsolateScope::new();
            let _isolate = rt::guard(&raw mut isolate);
            let _scope =
                rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = BuildReturnConstantModule(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::CompileAndInstantiate(&raw mut isolate, buffer);
            shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(
                &raw mut module,
                &mut rt::scoped(NewIsolateScope::ExportInstance(&raw mut isolate, instance)).0,
            );
        }
        rt::large!(thread1, ThreadWithNewIsolate);
        {
            rt::large_temp!(t_1, __Cr_function_fn_dd7c2);
            __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_ededd(
                t_1.p(),
                WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269 {
                    module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(module),
                },
            );
            ThreadWithNewIsolate::ctor(thread1, t_1.live());
        }
        let _thread1 = rt::guard(thread1);
        rt::large!(thread2, ThreadWithNewIsolate);
        {
            rt::large_temp!(t_2, __Cr_function_fn_dd7c2);
            __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_ccf7e(
                t_2.p(),
                WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274 {
                    module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(module),
                },
            );
            ThreadWithNewIsolate::ctor(thread2, t_2.live());
        }
        let _thread2 = rt::guard(thread2);
        rt::check!(Thread::Start(thread1 as *mut Thread), V8_Fatal, c"thread1.Start()");
        rt::check!(Thread::Start(thread2 as *mut Thread), V8_Fatal, c"thread2.Start()");
        Thread::Join(thread1 as *mut Thread);
        Thread::Join(thread2 as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSharedEngineTest_RunThreadedExecution_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSharedEngineTest_RunThreadedExecution_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSharedEngineTest_RunThreadedExecution_Test_test_info_() {
    *WasmSharedEngineTest_RunThreadedExecution_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07cc);
        string::ctor_0(t_1.p(), c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunThreadedExecution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                259,
            ),
            unique_ptr_07cc::release({
                *t_4.p() = make_unique_573a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSharedEngineTest_RunThreadedExecution_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269 {
    pub module: shared_ptr_NativeModule,
}

impl rt::Destroy for WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269) {
        WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269::dtor(this)
    }
}

impl WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_269 {
    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_3b957(p1: *const Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*p1).module) }
    }

    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_88e23(p1: *mut Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut (*p1).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::ImportInstance(
            isolate,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*this).module),
        );
        let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_NativeModule::dtor(&raw mut (*this).module); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274 {
    pub module: shared_ptr_NativeModule,
}

impl rt::Destroy for WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274) {
        WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274::dtor(this)
    }
}

impl WasmSharedEngineTest_RunThreadedExecution_Test_TestBody_Lambda_274 {
    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_9f703(p1: *const Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*p1).module) }
    }

    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_88cf0(p1: *mut Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut (*p1).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::ImportInstance(
            isolate,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*this).module),
        );
        let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_NativeModule::dtor(&raw mut (*this).module); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedTierUp_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedTierUp_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSharedEngineTest_RunThreadedTierUp_Test),
    pub delete: unsafe fn(*mut WasmSharedEngineTest_RunThreadedTierUp_Test),
    pub SetUp: unsafe fn(*mut WasmSharedEngineTest_RunThreadedTierUp_Test),
    pub TearDown: unsafe fn(*mut WasmSharedEngineTest_RunThreadedTierUp_Test),
    pub TestBody: unsafe fn(*mut WasmSharedEngineTest_RunThreadedTierUp_Test),
    pub Setup: unsafe fn(*mut WasmSharedEngineTest_RunThreadedTierUp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSharedEngineTest_RunThreadedTierUp_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSharedEngineTest_RunThreadedTierUp_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSharedEngineTest_RunThreadedTierUp_Test_vtable {
        destroy: WasmSharedEngineTest_RunThreadedTierUp_Test::dtor,
        delete: |p0| unsafe {
            WasmSharedEngineTest_RunThreadedTierUp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSharedEngineTest_RunThreadedTierUp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSharedEngineTest_RunThreadedTierUp_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut module = shared_ptr_NativeModule::new();
        let _module = rt::guard(&raw mut module);
        {
            let mut isolate = NewIsolateScope::new();
            let _isolate = rt::guard(&raw mut isolate);
            let _scope =
                rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(&raw mut isolate)));
            let buffer = BuildReturnConstantModule(NewIsolateScope::zone(&raw const isolate), 23);
            let instance = NewIsolateScope::CompileAndInstantiate(&raw mut isolate, buffer);
            shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(
                &raw mut module,
                &mut rt::scoped(NewIsolateScope::ExportInstance(&raw mut isolate, instance)).0,
            );
        }
        let kNumberOfThreads: i32 = 5;
        let mut threads = rt::room!(list_ThreadWithNewIsolate);
        list_ThreadWithNewIsolate::ctor(&raw mut threads);
        let _threads = rt::guard(&raw mut threads);
        for _ in 0..kNumberOfThreads {
            list_ThreadWithNewIsolate::__Cr_emplace_back_Lambda_Lambda_ref_1357_9582a(
                &raw mut threads,
                &mut rt::scoped(WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298 {
                    module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(module),
                })
                .0,
            );
        }
        list_ThreadWithNewIsolate::__Cr_emplace_back_Lambda_Lambda_ref_1357_7e942(
            &raw mut threads,
            &mut rt::scoped(WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308 {
                module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(module),
            })
            .0,
        );
        let mut begin_1 = list_ThreadWithNewIsolate::begin(&raw mut threads);
        let end_1 = list_ThreadWithNewIsolate::end(&raw mut threads);
        while op_ne___list_iterator_ThreadWithNewIsolate_void_ptr_ref(begin_1, end_1) {
            let thread: *mut ThreadWithNewIsolate = begin_1.op_deref();
            rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
            __list_iterator_ThreadWithNewIsolate_void_ptr::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = list_ThreadWithNewIsolate::begin(&raw mut threads);
        let end_2 = list_ThreadWithNewIsolate::end(&raw mut threads);
        while op_ne___list_iterator_ThreadWithNewIsolate_void_ptr_ref(begin_2, end_2) {
            let thread: *mut ThreadWithNewIsolate = begin_2.op_deref();
            Thread::Join(thread as *mut Thread);
            __list_iterator_ThreadWithNewIsolate_void_ptr::op_inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSharedEngineTest_RunThreadedTierUp_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSharedEngineTest_RunThreadedTierUp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSharedEngineTest_RunThreadedTierUp_Test_test_info_() {
    *WasmSharedEngineTest_RunThreadedTierUp_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b7e);
        string::ctor_0(t_1.p(), c"WasmSharedEngineTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunThreadedTierUp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-shared-engine-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_5b7e::release({
                *t_4.p() = make_unique_71e8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSharedEngineTest_RunThreadedTierUp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298 {
    pub module: shared_ptr_NativeModule,
}

impl rt::Destroy for WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298) {
        WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298::dtor(this)
    }
}

impl WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298 {
    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_c6a56(p1: *const Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*p1).module) }
    }

    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_7a592(p1: *mut Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut (*p1).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let kNumberOfIterations: i32 = 100;
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::ImportInstance(
            isolate,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*this).module),
        );
        for _ in 0..kNumberOfIterations {
            let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(isolate, instance));
            rt::check!(_cmp, V8_Fatal, c"23 == isolate->Run(instance)");
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_NativeModule::dtor(&raw mut (*this).module); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308 {
    pub module: shared_ptr_NativeModule,
}

impl rt::Destroy for WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308) {
        WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308::dtor(this)
    }
}

impl WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308 {
    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_f9687(p1: *const Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*p1).module) }
    }

    #[inline]
    pub unsafe fn test_wasm_shared_engine_new_Lambda_ref_5723b(p1: *mut Self) -> Self {
        Self { module: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut (*p1).module) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut NewIsolateScope) {
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(NewIsolateScope::isolate(isolate)));
        let instance = NewIsolateScope::ImportInstance(
            isolate,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*this).module),
        );
        let mut detected = WasmDetectedFeatures::new();
        WasmCompilationUnit::CompileWasmFunction(
            (*this).module.get(),
            &raw mut detected,
            vector_WasmFunction::op_index_const(
                &raw const (*NativeModule::module((*this).module.op_arrow())).functions,
                0,
            ),
            execution_tier::kTurbofan,
        );
        let _cmp = CmpEQImpl_i32_i32(23, NewIsolateScope::Run(isolate, instance));
        rt::check!(_cmp, V8_Fatal, c"23 == isolate->Run(instance)");
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_NativeModule::dtor(&raw mut (*this).module); }
}
