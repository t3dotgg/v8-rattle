// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-serialization-unittest.cc

use crate::imports::chrono_now_726c2;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    Local_Context, Local_Object, Local_String_, Local_WasmModuleObject, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
    MaybeLocal_WasmModuleObject,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, OwnedBuffer};
use crate::lib::__atomic::atomic::__atomic_base_u32_1;
use crate::lib::__chrono::time_point::time_point_steady_clock_nanoseconds;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::weak_ptr_NativeModule;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::enum_set::EnumSet_WasmDetectedFeature_usize;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::unique_array::{
    UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_ZoneBuffer, UniqueCopyOf_span_const_u8,
};
use crate::src::base::vector::{VectorOf_span_const_u8_ref, Vector_const_DirectHandle_Object, Vector_const_u8, Vector_u8};
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase_RelocInfo};
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_Allocator, unique_ptr_const_i8_array, unique_ptr_u8_array};
use crate::src::copies::lib::__vector::vector::{vector_CanonicalTypeIndex, vector_CompiledWasmModule, vector_WasmFunction};
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
use crate::src::copies::lib::span::span_const_u8;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_JSReceiver, DirectHandle_Object, DirectHandle_WasmInstanceObject, DirectHandle_WasmModuleObject,
    HandleScope, direct_handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_WasmModuleObject,
};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::{Cast_String__Object_Tagged, Cast_WasmModuleObject_9f83};
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::trap_handler::handler_outside::g_is_trap_handler_enabled;
use crate::src::utils::version::Version;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex, kNoSuperType, kWasmFuncRef};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::kI32Code;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_opcodes::{
    kExprCallIndirect, kExprElse, kExprEnd, kExprI32Add, kExprI32Const, kExprI32Sub, kExprIf, kExprLocalGet,
    kExprReturnCall,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_serialization::{DeserializeNativeModule, WasmSerializer};
use crate::src::wasm::wasm_tier::execution_tier;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::{FlagScope_bool, FlagScope_i32};
use crate::test_::common::version_utils::ScopedVersionEmbedderString;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte;
use crate::test_::common::wasm::wasm_module_runner::CallWasmFunctionForTesting;
use crate::test_::unittests::copies::lib::__chrono::duration::seconds;
use crate::test_::unittests::copies::lib::__chrono::time_point::{op_add_steady_clock_8409, op_cmp_steady_clock_be2c};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_d69f_712_6d69f, __Cr_unique_ptr_2ed5_32ed5, __Cr_unique_ptr_e72c_ce72c, make_unique_0268,
    make_unique_1506, make_unique_188f, make_unique_27d3, make_unique_2a8a, make_unique_34e3, make_unique_54cb,
    make_unique_7ab8, make_unique_824f, make_unique_94c0, make_unique_a0b8, make_unique_c753, make_unique_d901,
    make_unique_e189, make_unique_e1ad, unique_ptr_0147, unique_ptr_28c5, unique_ptr_540f, unique_ptr_5870,
    unique_ptr_73fe, unique_ptr_7ebd, unique_ptr_98ed, unique_ptr_aad5, unique_ptr_abdf, unique_ptr_ad91,
    unique_ptr_b614, unique_ptr_c3c6, unique_ptr_d171, unique_ptr_e16f,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_65bf, CmpEQImpl_9569, CmpEQImpl_ExecutionTier_ExecutionTier, CmpEQImpl_Ptr_ref_Ptr_ref,
    CmpEQImpl_string_ref_i8_ptr, CmpEQImpl_u32_atomic_u32_ref,
};
use crate::test_::unittests::copies::src::base::vector::ArrayVector_DirectHandle_Object_1;
use crate::test_::unittests::copies::src::objects::casting::Cast_JSObject_848c;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, GetTypeId_WasmUninitializedTestBase, SuiteApiResolver_WasmExecutionTestBase,
    SuiteApiResolver_WasmUninitializedTestBase,
};
use crate::test_::unittests::heap::heap_utils::InvokeMemoryReducingMajorGCs;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmUninitializedTestBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTester {
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    // TODO(14179): Add tests for de/serializing modules with compile-time
    // imports.
    pub compile_imports_: CompileTimeImports,
    pub data_: OwnedBuffer,
    pub wire_bytes_: span_const_u8,
    pub serialized_bytes_: span_const_u8,
    pub tier_up_quickly_: FlagScope_i32,
}

impl rt::Destroy for WasmSerializationTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSerializationTester) { WasmSerializationTester::dtor(this) }
}

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, embedder_string: *const i8) {
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WasmSerializationTester".as_ptr());
        CompileTimeImports::ctor(&raw mut (*this).compile_imports_);
        (*this).data_ = OwnedBuffer::new();
        (*this).wire_bytes_ = span_const_u8::new();
        (*this).serialized_bytes_ = span_const_u8::new();
        FlagScope_i32::ctor(&raw mut (*this).tier_up_quickly_, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1000);
        Self::SetUp(this, embedder_string);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        while Isolate::InContext(WasmExecutionTestBase::current_isolate()) {
            Context::Exit(Local_Context::op_arrow(&Isolate::GetCurrentContext(
                WasmExecutionTestBase::current_isolate(),
            )));
        }
        FlagScope_i32::dtor(&raw mut (*this).tier_up_quickly_);
        OwnedBuffer::dtor(&raw mut (*this).data_);
        CompileTimeImports::dtor(&raw mut (*this).compile_imports_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
    }
}

pub static WasmSerializationTester_kFunctionName: rt::Const<*const i8> = rt::Const::new(c"increment".as_ptr());

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn BuildWireBytes(mut zone: *mut Zone, buffer: *mut ZoneBuffer) {
        let builder = Zone::New_WasmModuleBuilder_Zone_ptr_ref(zone, &raw mut zone);
        let sigs = rt::room!(TestSignatures);
        // Generate 3 functions, and export the last one with the name "increment".
        let mut f = std::ptr::null_mut::<WasmFunctionBuilder>();
        for _ in 0..3i32 {
            f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list_const_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprI32Const as u8, 1, kExprI32Add as u8, kExprEnd as u8]
                        as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
        }
        WasmModuleBuilder::AddExport(
            builder,
            string_view::__Cr_new_i8_ptr_1bb49(*WasmSerializationTester_kFunctionName.p()),
            f,
        );
        WasmModuleBuilder::WriteTo(builder, buffer);
    }

    #[inline]
    pub unsafe fn ClearSerializedData(this: *mut Self) { (*this).serialized_bytes_ = span_const_u8::new(); }

    #[inline]
    pub unsafe fn InvalidateVersion(this: *mut Self) {
        let slot = ((*this).serialized_bytes_.data() as *mut u8).add(WasmSerializer::kVersionHashOffset) as *mut u32;
        *slot = Version::Hash().wrapping_add(1);
    }

    #[inline]
    pub unsafe fn InvalidateWireBytes(this: *mut Self) {
        rt::memset((*this).wire_bytes_.data() as *mut rt::c_void, 0i32, (*this).wire_bytes_.size() / 2);
    }

    #[inline]
    pub unsafe fn Deserialize(this: *mut Self, source_url: string_view) -> MaybeDirectHandle_WasmModuleObject {
        // Create a separate copy because some tests want to deserialize multiple
        // times.
        let mut wire_bytes_copy = rt::room!(UniqueArray_const_u8);
        {
            rt::temp!(t_1, UniqueArray_u8);
            UniqueCopyOf_span_const_u8(t_1.p(), (*this).wire_bytes_);
            UniqueArray_const_u8::ctor_u8(&raw mut wire_bytes_copy, t_1.live());
        }
        let _wire_bytes_copy = rt::guard(&raw mut wire_bytes_copy);
        DeserializeNativeModule(
            WasmExecutionTestBase::current_i_isolate(),
            WasmEnabledFeatures::FromIsolate(WasmExecutionTestBase::current_i_isolate()),
            VectorOf_span_const_u8_ref((*this).serialized_bytes_),
            &raw mut wire_bytes_copy,
            &raw const (*this).compile_imports_,
            source_url,
        )
    }

    #[inline]
    pub unsafe fn DeserializeAndRun(this: *mut Self) {
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, WasmExecutionTestBase::current_i_isolate(), rt::EMPTY.as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let mut module_object = DirectHandle_WasmModuleObject::new();
        rt::check!(
            Self::Deserialize(this, string_view::__Cr_new_41bb1()).ToHandle_WasmModuleObject(&raw mut module_object),
            V8_Fatal,
            c"Deserialize().ToHandle(&module_object)"
        );
        {
            let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
            let _native_module = rt::guard(&raw mut native_module);
            let deserialized_module_wire_bytes =
                NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
            let _cmp = CmpEQImpl_usize_usize(deserialized_module_wire_bytes.size(), (*this).wire_bytes_.size());
            rt::check!(_cmp, V8_Fatal, c"deserialized_module_wire_bytes.size() == wire_bytes_.size()");
            let _cmp = CmpEQImpl_i32_i32(
                rt::memcmp(
                    deserialized_module_wire_bytes.begin() as *const rt::c_void,
                    (*this).wire_bytes_.data() as *const rt::c_void,
                    (*this).wire_bytes_.size(),
                ),
                0,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"memcmp(deserialized_module_wire_bytes.begin(), wire_bytes_.data(), wire_bytes_.size()) == 0"
            );
        }
        let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            WasmExecutionTestBase::current_i_isolate(),
            &raw mut thrower,
            module_object,
            MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(DirectHandle_JSReceiver::null()),
            MaybeDirectHandle_Map::new(),
        )
        .ToHandleChecked();
        let mut params: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
            Smi::FromInt(41),
            WasmExecutionTestBase::current_i_isolate(),
        ))];
        let result = CallWasmFunctionForTesting(
            WasmExecutionTestBase::current_i_isolate(),
            instance,
            *WasmSerializationTester_kFunctionName.p(),
            ArrayVector_DirectHandle_Object_1(&raw mut params)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            std::ptr::null_mut::<unique_ptr_const_i8_array>(),
        );
        let _cmp = CmpEQImpl_i32_i32(42, result);
        rt::check!(_cmp, V8_Fatal, c"42 == result");
    }

    #[inline]
    pub unsafe fn CollectGarbage(this: *mut Self) {
        // Try hard to collect all garbage and will therefore also invoke all weak
        // callbacks of actually unreachable persistent handles.
        // We need to invoke GC without stack, otherwise some objects may survive.
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut no_stack_scanning,
            WasmExecutionTestBase::current_heap(),
        );
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        InvokeMemoryReducingMajorGCs(WasmExecutionTestBase::current_i_isolate());
    }

    #[inline]
    pub unsafe fn wire_bytes(this: *const Self) -> span_const_u8 { (*this).wire_bytes_ }

    #[inline]
    pub unsafe fn MakeCompileTimeImports(ret: *mut CompileTimeImports, this: *mut Self) {
        CompileTimeImports::ctor(ret);
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self, embedder_string: *const i8) {
        WasmExecutionTestBase::InitIsolateOnce();
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone_, ZoneBuffer::kInitialSize);
        Self::BuildWireBytes(Self::zone(this), &raw mut buffer);
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            crate::src::execution::isolate::Isolate::array_buffer_allocator(WasmExecutionTestBase::current_i_isolate());
        let serialization_v8_isolate = Isolate::New(create_params);
        let serialization_isolate = serialization_v8_isolate as *mut crate::src::execution::isolate::Isolate;
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, serialization_isolate, rt::EMPTY.as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        // Keep a weak pointer so we can check that the native module dies after
        // serialization (when the isolate is disposed).
        let mut weak_native_module = weak_ptr_NativeModule::new();
        let _weak_native_module = rt::guard(&raw mut weak_native_module);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(serialization_v8_isolate));
            let _scope = rt::scoped(HandleScope::new(serialization_isolate));
            let serialization_context = Context::New(
                serialization_v8_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local_Context::op_arrow(&raw const serialization_context));
            let maybe_module_object: MaybeDirectHandle_WasmModuleObject = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_3, UniqueArray_u8);
                rt::temp!(t_2, UniqueArray_const_u8);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    serialization_isolate,
                    WasmEnabledFeatures::FromIsolate(serialization_isolate),
                    {
                        Self::MakeCompileTimeImports(t_1.p(), this);
                        t_1.live()
                    },
                    &raw mut thrower,
                    {
                        UniqueArray_const_u8::ctor_u8(t_2.p(), {
                            UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const buffer);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    string_view::__Cr_new_41bb1(),
                    MaybeDirectHandle_Map::new(),
                )
            };
            let module_object: DirectHandle_WasmModuleObject = maybe_module_object.ToHandleChecked();
            weak_ptr_NativeModule::op_assign_NativeModule_0(
                &raw mut weak_native_module,
                rt::scoped(CppGCManaged_NativeModule_Ptr::internal_as_shared_ptr_c593a(
                    &mut rt::scoped(WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow())).0,
                ))
                .0,
            );
            rt::check!(
                rt::scoped(weak_ptr_NativeModule::lock(&raw const weak_native_module)).0.to_bool(),
                V8_Fatal,
                c"weak_native_module.lock()"
            );
            let v8_module_obj = Utils::ToLocal_DirectHandle_JSObject(Cast_JSObject_848c(
                module_object,
                SourceLocation::CurrentIfDebug(),
            ));
            rt::check!(
                Value::IsWasmModuleObject(Local_Object::op_arrow(&raw const v8_module_obj) as *const Value),
                V8_Fatal,
                c"v8_module_obj->IsWasmModuleObject()"
            );
            let v8_module_object: Local_WasmModuleObject = v8_module_obj.As_WasmModuleObject();
            let mut compiled_module = rt::room!(CompiledWasmModule);
            crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                &raw mut compiled_module,
                Local_WasmModuleObject::op_arrow(&raw const v8_module_object),
            );
            let _compiled_module = rt::guard(&raw mut compiled_module);
            let uncompiled_bytes = CompiledWasmModule::GetWireBytesRef(&raw mut compiled_module);
            let bytes_copy = Zone::AllocateArray_u8_u8_array(Self::zone(this), uncompiled_bytes.size());
            rt::memcpy(
                bytes_copy as *mut rt::c_void,
                uncompiled_bytes.data() as *const rt::c_void,
                uncompiled_bytes.size(),
            );
            (*this).wire_bytes_ = span_const_u8::new_u8_ptr(bytes_copy, uncompiled_bytes.size());
            // Run the code until tier-up (of the single function) was observed.
            let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                serialization_isolate,
                &raw mut thrower,
                module_object,
                MaybeDirectHandle_JSReceiver::new(),
                MaybeDirectHandle_Map::new(),
            )
            .ToHandleChecked();
            rt::check!(OwnedBuffer::empty(&raw const (*this).data_), V8_Fatal, c"data_.empty()");
            while OwnedBuffer::empty(&raw const (*this).data_) {
                CallWasmFunctionForTesting(
                    serialization_isolate,
                    instance,
                    *WasmSerializationTester_kFunctionName.p(),
                    Vector_const_DirectHandle_Object::new(),
                    std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                );
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(embedder_string));
                {
                    rt::temp!(t_4, OwnedBuffer);
                    CompiledWasmModule::Serialize(t_4.p(), &raw mut compiled_module);
                    OwnedBuffer::op_assign(&raw mut (*this).data_, t_4.live())
                };
            }
            rt::check!(!OwnedBuffer::empty(&raw const (*this).data_), V8_Fatal, c"!data_.empty()");
        }
        // Dispose of serialization isolate to destroy the reference to the
        // NativeModule, which removes it from the module cache in the wasm engine
        // and forces de-serialization in the new isolate.
        Isolate::Dispose(serialization_v8_isolate);
        // Busy-wait for the NativeModule to really die. Background threads might
        // temporarily keep it alive (happens very rarely, see
        // https://crbug.com/v8/10148).
        while rt::scoped(weak_ptr_NativeModule::lock(&raw const weak_native_module)).0.to_bool() {}
        (*this).serialized_bytes_ = OwnedBuffer::as_span(&raw const (*this).data_);
        let _new_scope =
            rt::scoped(crate::include::v8_local_handle::HandleScope::new(WasmExecutionTestBase::current_isolate()));
        let deserialization_context = Context::New(
            WasmExecutionTestBase::current_isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const deserialization_context));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeValidModule_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeValidModule_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeValidModule_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeValidModule_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeValidModule_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeValidModule_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeValidModule_Test),
    pub Setup:
        unsafe fn(*mut WasmSerializationTest_DeserializeValidModule_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeValidModule_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeValidModule_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeValidModule_Test_vtable {
        destroy: WasmSerializationTest_DeserializeValidModule_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeValidModule_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeValidModule_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeValidModule_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::DeserializeAndRun(test);
        }
        WasmSerializationTester::CollectGarbage(test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeValidModule_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeValidModule_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeValidModule_Test_test_info_() {
    *WasmSerializationTest_DeserializeValidModule_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e16f);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeValidModule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                236,
            ),
            unique_ptr_e16f::release({
                *t_4.p() = make_unique_e1ad();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeValidModule_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeWithSourceUrl_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeWithSourceUrl_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeWithSourceUrl_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeWithSourceUrl_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeWithSourceUrl_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeWithSourceUrl_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeWithSourceUrl_Test),
    pub Setup:
        unsafe fn(*mut WasmSerializationTest_DeserializeWithSourceUrl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeWithSourceUrl_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeWithSourceUrl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeWithSourceUrl_Test_vtable {
        destroy: WasmSerializationTest_DeserializeWithSourceUrl_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeWithSourceUrl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeWithSourceUrl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeWithSourceUrl_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            let mut url = rt::room!(string);
            string::ctor_0(&raw mut url, c"http://example.com/example.wasm".as_ptr(), rt::zeroed!(allocator_i8));
            let _url = rt::guard(&raw mut url);
            let mut module_object = DirectHandle_WasmModuleObject::new();
            rt::check!(
                WasmSerializationTester::Deserialize(test, string::to_string_view(&raw const url))
                    .ToHandle_WasmModuleObject(&raw mut module_object),
                V8_Fatal,
                c"test.Deserialize(url).ToHandle(&module_object)"
            );
            let url_str = Cast_String__Object_Tagged(
                Script::name(WasmModuleObject::script(module_object.op_arrow().op_arrow().op_arrow()).op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = CmpEQImpl_string_ref_i8_ptr(
                &raw const url,
                rt::scoped(String_::ToCString(url_str.op_arrow(), std::ptr::null_mut::<usize>())).0.get(),
            );
            rt::check!(_cmp, V8_Fatal, c"url == url_str->ToCString().get()");
        }
        WasmSerializationTester::CollectGarbage(test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeWithSourceUrl_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeWithSourceUrl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeWithSourceUrl_Test_test_info_() {
    *WasmSerializationTest_DeserializeWithSourceUrl_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b614);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeWithSourceUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                245,
            ),
            unique_ptr_b614::release({
                *t_4.p() = make_unique_27d3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeWithSourceUrl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeMismatchingVersion_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeMismatchingVersion_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeMismatchingVersion_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeMismatchingVersion_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeMismatchingVersion_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeMismatchingVersion_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeMismatchingVersion_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_DeserializeMismatchingVersion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeMismatchingVersion_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeMismatchingVersion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeMismatchingVersion_Test_vtable {
        destroy: WasmSerializationTest_DeserializeMismatchingVersion_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeMismatchingVersion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeMismatchingVersion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeMismatchingVersion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::InvalidateVersion(test);
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::CollectGarbage(test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeMismatchingVersion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeMismatchingVersion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeMismatchingVersion_Test_test_info_() {
    *WasmSerializationTest_DeserializeMismatchingVersion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3c6);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeMismatchingVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_c3c6::release({
                *t_4.p() = make_unique_0268();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeMismatchingVersion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeEmbedderString_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeEmbedderString_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeEmbedderString_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeEmbedderString_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeEmbedderString_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeEmbedderString_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeEmbedderString_Test),
    pub Setup:
        unsafe fn(*mut WasmSerializationTest_DeserializeEmbedderString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeEmbedderString_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeEmbedderString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeEmbedderString_Test_vtable {
        destroy: WasmSerializationTest_DeserializeEmbedderString_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeEmbedderString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeEmbedderString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeEmbedderString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::large!(test, WasmSerializationTester);
            WasmSerializationTester::ctor(test, rt::EMPTY.as_ptr());
            let _test = rt::guard(test);
            {
                let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(rt::EMPTY.as_ptr()));
                rt::check!(
                    !WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                    V8_Fatal,
                    c"!test.Deserialize().is_null()"
                );
                let _mismatching_embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test".as_ptr()));
                rt::check!(
                    WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                    V8_Fatal,
                    c"test.Deserialize().is_null()"
                );
            }
            WasmSerializationTester::CollectGarbage(test);
        }
        {
            rt::large!(test, WasmSerializationTester);
            WasmSerializationTester::ctor(test, c"-test".as_ptr());
            let _test_2 = rt::guard(test);
            {
                let _scope_2 = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder_2 = rt::scoped(ScopedVersionEmbedderString::new(c"-test".as_ptr()));
                rt::check!(
                    !WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                    V8_Fatal,
                    c"!test.Deserialize().is_null()"
                );
                let _mismatching_embedder_2 = rt::scoped(ScopedVersionEmbedderString::new(c"-test.2".as_ptr()));
                rt::check!(
                    WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                    V8_Fatal,
                    c"test.Deserialize().is_null()"
                );
            }
            WasmSerializationTester::CollectGarbage(test);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeEmbedderString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeEmbedderString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeEmbedderString_Test_test_info_() {
    *WasmSerializationTest_DeserializeEmbedderString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_540f);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeEmbedderString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_540f::release({
                *t_4.p() = make_unique_2a8a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeEmbedderString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeNoSerializedData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeNoSerializedData_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeNoSerializedData_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeNoSerializedData_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeNoSerializedData_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeNoSerializedData_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeNoSerializedData_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_DeserializeNoSerializedData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeNoSerializedData_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeNoSerializedData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeNoSerializedData_Test_vtable {
        destroy: WasmSerializationTest_DeserializeNoSerializedData_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeNoSerializedData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeNoSerializedData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeNoSerializedData_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::ClearSerializedData(test);
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::CollectGarbage(test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeNoSerializedData_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeNoSerializedData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeNoSerializedData_Test_test_info_() {
    *WasmSerializationTest_DeserializeNoSerializedData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ebd);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeNoSerializedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_7ebd::release({
                *t_4.p() = make_unique_54cb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeNoSerializedData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_vtable {
        destroy: WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::InvalidateVersion(test);
            WasmSerializationTester::InvalidateWireBytes(test);
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::CollectGarbage(test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_test_info_() {
    *WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98ed);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeWireBytesAndSerializedDataInvalid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                304,
            ),
            unique_ptr_98ed::release({
                *t_4.p() = make_unique_824f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn False(context: Local_Context, source: Local_String_) -> bool { false }

pub unsafe fn False_plain(p0: usize, p1: usize) -> bool { False(rt::same_bytes(p0), rt::same_bytes(p1)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_vtable {
        destroy: WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            Isolate::SetAllowWasmCodeGenerationCallback(WasmExecutionTestBase::current_isolate(), Some(False_plain));
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
        }
        WasmSerializationTester::CollectGarbage(test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_test_info_() {
    *WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aad5);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockWasmCodeGenAtDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_aad5::release({
                *t_4.p() = make_unique_e189();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test {
    pub base: WasmUninitializedTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test),
    pub delete: unsafe fn(*mut WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_vtable {
        destroy: WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
        WasmSerializationTester::BuildWireBytes(&raw mut zone, &raw mut buffer);
        let mut array_buffer_allocator = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        let _array_buffer_allocator = rt::guard(&raw mut array_buffer_allocator);
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = array_buffer_allocator.get();
        let from_isolate = Isolate::New(create_params);
        let mut store = vector_CompiledWasmModule::new();
        let _store = rt::guard(&raw mut store);
        let mut original_native_module = CppGCManaged_NativeModule_Ptr::new();
        let _original_native_module = rt::guard(&raw mut original_native_module);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(from_isolate));
            let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(from_isolate));
            let env = Context::New(
                from_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, env);
            let _context_scope = rt::guard(&raw mut context_scope);
            let from_i_isolate = from_isolate as *mut crate::src::execution::isolate::Isolate;
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, from_i_isolate, c"TestCompiledWasmModulesTransfer".as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            let maybe_module_object: MaybeDirectHandle_WasmModuleObject = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_3, UniqueArray_u8);
                rt::temp!(t_2, UniqueArray_const_u8);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    from_i_isolate,
                    WasmEnabledFeatures::FromIsolate(from_i_isolate),
                    {
                        CompileTimeImports::ctor(t_1.p());
                        t_1.live()
                    },
                    &raw mut thrower,
                    {
                        UniqueArray_const_u8::ctor_u8(t_2.p(), {
                            UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const buffer);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    string_view::__Cr_new_41bb1(),
                    MaybeDirectHandle_Map::new(),
                )
            };
            let module_object: DirectHandle_WasmModuleObject = maybe_module_object.ToHandleChecked();
            let v8_module = Local_WasmModuleObject::Cast_Object(Utils::ToLocal_DirectHandle_JSObject(
                Cast_JSObject_848c(module_object, SourceLocation::CurrentIfDebug()),
            ));
            {
                rt::temp!(t_4, CompiledWasmModule);
                crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                    t_4.p(),
                    Local_WasmModuleObject::op_arrow(&raw const v8_module),
                );
                vector_CompiledWasmModule::push_back(&raw mut store, t_4.live());
            }
            CppGCManaged_NativeModule_Ptr::op_assign(
                &raw mut original_native_module,
                &mut rt::scoped(WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow())).0,
            );
        }
        let to_isolate = Isolate::New(create_params);
        {
            let _isolate_scope_2 = rt::scoped(Isolate_Scope::new(to_isolate));
            let _scope_2 = rt::scoped(crate::include::v8_local_handle::HandleScope::new(to_isolate));
            let env = Context::New(
                to_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let mut context_scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut context_scope, env);
            let _context_scope_2 = rt::guard(&raw mut context_scope);
            let mut transferred_module = crate::include::v8_wasm::WasmModuleObject::FromCompiledModule(
                to_isolate,
                vector_CompiledWasmModule::op_index(&raw mut store, 0),
            );
            rt::check!(!transferred_module.IsEmpty(), V8_Fatal, c"!transferred_module.IsEmpty()");
            let module_object = Cast_WasmModuleObject_9f83(
                Utils::OpenDirectHandle_Object_ptr(
                    Local_WasmModuleObject::op_deref(&MaybeLocal_WasmModuleObject::ToLocalChecked(
                        &raw mut transferred_module,
                    )) as *const Object,
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let mut transferred_native_module =
                WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
            let _transferred_native_module = rt::guard(&raw mut transferred_native_module);
            let _cmp = CmpEQImpl_Ptr_ref_Ptr_ref(&raw const original_native_module, transferred_native_module);
            rt::check!(_cmp, V8_Fatal, c"original_native_module == transferred_native_module");
        }
        Isolate::Dispose(to_isolate);
        CppGCManaged_NativeModule_Ptr::Reset(&raw mut original_native_module);
        Isolate::Dispose(from_isolate);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_test_info_() {
    *WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abdf);
        string::ctor_0(t_1.p(), c"WasmSerializationUninitializedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompiledWasmModulesTransfer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_abdf::release({
                *t_4.p() = make_unique_c753();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_TierDownAfterDeserialization_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_TierDownAfterDeserialization_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_TierDownAfterDeserialization_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_TierDownAfterDeserialization_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_TierDownAfterDeserialization_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_TierDownAfterDeserialization_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_TierDownAfterDeserialization_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_TierDownAfterDeserialization_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_TierDownAfterDeserialization_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_TierDownAfterDeserialization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_TierDownAfterDeserialization_Test_vtable {
        destroy: WasmSerializationTest_TierDownAfterDeserialization_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_TierDownAfterDeserialization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_TierDownAfterDeserialization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_TierDownAfterDeserialization_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut module_object = DirectHandle_WasmModuleObject::new();
        rt::check!(
            WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1())
                .ToHandle_WasmModuleObject(&raw mut module_object),
            V8_Fatal,
            c"test.Deserialize().ToHandle(&module_object)"
        );
        let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let _cmp = CmpEQImpl_i32_usize(
            3,
            vector_WasmFunction::size(
                &raw const (*NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)))
                    .functions,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == native_module->module()->functions.size()");
        let mut code_ref_scope = rt::room!(WasmCodeRefScope);
        WasmCodeRefScope::ctor(&raw mut code_ref_scope);
        let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
        // The deserialized code must be TurboFan (we wait for tier-up before
        // serializing).
        let turbofan_code = NativeModule::GetCode(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module), 2);
        rt::check!(!turbofan_code.is_null(), V8_Fatal, c"(turbofan_code) != nullptr");
        let _cmp = CmpEQImpl_ExecutionTier_ExecutionTier(execution_tier::kTurbofan, WasmCode::tier(turbofan_code));
        rt::check!(_cmp, V8_Fatal, c"ExecutionTier::kTurbofan == turbofan_code->tier()");
        WasmEngine::EnterDebuggingForIsolate(GetWasmEngine(), isolate);
        rt::check!(
            NativeModule::GetCode(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module), 0).is_null(),
            V8_Fatal,
            c"(native_module->GetCode(0)) == nullptr"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_TierDownAfterDeserialization_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_TierDownAfterDeserialization_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_TierDownAfterDeserialization_Test_test_info_() {
    *WasmSerializationTest_TierDownAfterDeserialization_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d171);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TierDownAfterDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    388,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                388,
            ),
            unique_ptr_d171::release({
                *t_4.p() = make_unique_a0b8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_TierDownAfterDeserialization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializeLiftoffModuleFails_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializeLiftoffModuleFails_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_SerializeLiftoffModuleFails_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_SerializeLiftoffModuleFails_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_SerializeLiftoffModuleFails_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_SerializeLiftoffModuleFails_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_SerializeLiftoffModuleFails_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_SerializeLiftoffModuleFails_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_SerializeLiftoffModuleFails_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_SerializeLiftoffModuleFails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_SerializeLiftoffModuleFails_Test_vtable {
        destroy: WasmSerializationTest_SerializeLiftoffModuleFails_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_SerializeLiftoffModuleFails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_SerializeLiftoffModuleFails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_SerializeLiftoffModuleFails_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Make sure that no function is tiered up to TurboFan.
        if !(*v8_flags.p()).liftoff.to_bool() {
            return;
        }
        let mut no_tier_up = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_tier_up, &raw mut (*v8_flags.p()).wasm_tier_up, false);
        let _no_tier_up = rt::guard(&raw mut no_tier_up);
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"test_zone".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        WasmExecutionTestBase::InitIsolateOnce();
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut wire_bytes_buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
        WasmSerializationTester::BuildWireBytes(&raw mut zone, &raw mut wire_bytes_buffer);
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, isolate, c"Test".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let maybe_module_object: MaybeDirectHandle_WasmModuleObject = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_3, UniqueArray_u8);
            rt::temp!(t_2, UniqueArray_const_u8);
            WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                WasmEnabledFeatures::FromIsolate(isolate),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                &raw mut thrower,
                {
                    UniqueArray_const_u8::ctor_u8(t_2.p(), {
                        UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const wire_bytes_buffer);
                        t_3.live()
                    });
                    t_2.live()
                },
                string_view::__Cr_new_41bb1(),
                MaybeDirectHandle_Map::new(),
            )
        };
        let module_object: DirectHandle_WasmModuleObject = maybe_module_object.ToHandleChecked();
        let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let mut wasm_serializer = rt::room!(WasmSerializer);
        WasmSerializer::ctor(&raw mut wasm_serializer, CppGCManaged_NativeModule_Ptr::raw(&raw mut native_module));
        let _wasm_serializer = rt::guard(&raw mut wasm_serializer);
        let buffer_size = WasmSerializer::GetSerializedNativeModuleSize(&raw const wasm_serializer);
        let mut buffer =
            unique_ptr_u8_array::new_u8_ptr_1296(rt::operator_new(rt::array_size::<u8>(buffer_size, 0)) as *mut u8);
        let _buffer = rt::guard(&raw mut buffer);
        rt::check!(
            !WasmSerializer::SerializeNativeModule(
                &raw const wasm_serializer,
                Vector_u8::new_u8_ptr(buffer.get(), buffer_size)
            ),
            V8_Fatal,
            c"!wasm_serializer.SerializeNativeModule({buffer.get(), buffer_size})"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializeLiftoffModuleFails_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_SerializeLiftoffModuleFails_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializeLiftoffModuleFails_Test_test_info_() {
    *WasmSerializationTest_SerializeLiftoffModuleFails_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ed5_32ed5);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializeLiftoffModuleFails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    413,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                413,
            ),
            __Cr_unique_ptr_2ed5_32ed5::release({
                *t_4.p() = make_unique_d901();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializeLiftoffModuleFails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializeTieringBudget_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializeTieringBudget_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_SerializeTieringBudget_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_SerializeTieringBudget_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_SerializeTieringBudget_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_SerializeTieringBudget_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_SerializeTieringBudget_Test),
    pub Setup:
        unsafe fn(*mut WasmSerializationTest_SerializeTieringBudget_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_SerializeTieringBudget_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_SerializeTieringBudget_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_SerializeTieringBudget_Test_vtable {
        destroy: WasmSerializationTest_SerializeTieringBudget_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_SerializeTieringBudget_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_SerializeTieringBudget_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_SerializeTieringBudget_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let mut serialized_bytes = OwnedBuffer::new();
        let _serialized_bytes = rt::guard(&raw mut serialized_bytes);
        let mut mock_budget: [u32; 3] = [1, 2, 3];
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut module_object = DirectHandle_WasmModuleObject::new();
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1())
                    .ToHandle_WasmModuleObject(&raw mut module_object),
                V8_Fatal,
                c"test.Deserialize().ToHandle(&module_object)"
            );
            let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
            let _native_module = rt::guard(&raw mut native_module);
            rt::memcpy_inline(
                NativeModule::tiering_budget_array(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))
                    as *mut rt::c_void,
                &raw mut mock_budget as *const rt::c_void,
                size_of::<[i8; 3]>() * size_of::<u32>(),
            );
            let v8_module_obj = Utils::ToLocal_DirectHandle_JSObject(Cast_JSObject_848c(
                module_object,
                SourceLocation::CurrentIfDebug(),
            ));
            rt::check!(
                Value::IsWasmModuleObject(Local_Object::op_arrow(&raw const v8_module_obj) as *const Value),
                V8_Fatal,
                c"v8_module_obj->IsWasmModuleObject()"
            );
            let v8_module_object: Local_WasmModuleObject = v8_module_obj.As_WasmModuleObject();
            {
                rt::temp!(t_2, CompiledWasmModule);
                rt::temp!(t_1, OwnedBuffer);
                CompiledWasmModule::Serialize(t_1.p(), {
                    crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                        t_2.p(),
                        Local_WasmModuleObject::op_arrow(&raw const v8_module_object),
                    );
                    t_2.live()
                });
                OwnedBuffer::op_assign(&raw mut serialized_bytes, t_1.live())
            };
            // Change one entry in the tiering budget after serialization to make sure
            // the module gets deserialized and not just loaded from the module cache.
            __atomic_base_u32_1::op_post_inc(
                NativeModule::tiering_budget_array(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))
                    .add(0) as *mut __atomic_base_u32_1,
                0,
            );
        }
        WasmSerializationTester::CollectGarbage(test);
        let _scope_2 = rt::scoped(HandleScope::new(isolate));
        let mut module_object = DirectHandle_WasmModuleObject::new();
        let mut compile_imports = rt::room!(CompileTimeImports);
        WasmSerializationTester::MakeCompileTimeImports(&raw mut compile_imports, test);
        let _compile_imports = rt::guard(&raw mut compile_imports);
        let mut wire_bytes_copy = rt::room!(UniqueArray_const_u8);
        {
            rt::temp!(t_3, UniqueArray_u8);
            UniqueCopyOf_span_const_u8(t_3.p(), WasmSerializationTester::wire_bytes(test));
            UniqueArray_const_u8::ctor_u8(&raw mut wire_bytes_copy, t_3.live());
        }
        let _wire_bytes_copy = rt::guard(&raw mut wire_bytes_copy);
        rt::check!(DeserializeNativeModule(isolate, WasmEnabledFeatures::FromIsolate(isolate), Vector_const_u8::new_const_u8_18446744073709551615(OwnedBuffer::as_span(&raw const serialized_bytes)), &raw mut wire_bytes_copy, &raw const compile_imports, string_view::__Cr_new_41bb1()).ToHandle_WasmModuleObject(&raw mut module_object), V8_Fatal, c"DeserializeNativeModule( isolate, WasmEnabledFeatures::FromIsolate(isolate), serialized_bytes.as_span(), wire_bytes_copy, compile_imports, {}) .ToHandle(&module_object)");
        let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
        let _native_module_2 = rt::guard(&raw mut native_module);
        let mut i: usize = 0;
        while i < size_of::<[i8; 3]>() {
            let _cmp = CmpEQImpl_u32_atomic_u32_ref(
                *(&raw mut mock_budget as *mut u32).add(i),
                NativeModule::tiering_budget_array(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))
                    .add(i),
            );
            rt::check!(_cmp, V8_Fatal, c"mock_budget[i] == native_module->tiering_budget_array()[i]");
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializeTieringBudget_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_SerializeTieringBudget_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializeTieringBudget_Test_test_info_() {
    *WasmSerializationTest_SerializeTieringBudget_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73fe);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializeTieringBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                445,
            ),
            unique_ptr_73fe::release({
                *t_4.p() = make_unique_1506();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializeTieringBudget_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFlags_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFlags_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFlags_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFlags_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFlags_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFlags_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFlags_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_SerializationFailsOnChangedFlags_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_SerializationFailsOnChangedFlags_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_SerializationFailsOnChangedFlags_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_SerializationFailsOnChangedFlags_Test_vtable {
        destroy: WasmSerializationTest_SerializationFailsOnChangedFlags_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_SerializationFailsOnChangedFlags_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_SerializationFailsOnChangedFlags_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_SerializationFailsOnChangedFlags_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            let mut no_bounds_checks = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(&raw mut no_bounds_checks, &raw mut (*v8_flags.p()).wasm_bounds_checks, false);
            let _no_bounds_checks = rt::guard(&raw mut no_bounds_checks);
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
            let mut bounds_checks = rt::room!(FlagScope_bool);
            FlagScope_bool::ctor(&raw mut bounds_checks, &raw mut (*v8_flags.p()).wasm_bounds_checks, true);
            let _bounds_checks = rt::guard(&raw mut bounds_checks);
            rt::check!(
                !WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"!test.Deserialize().is_null()"
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializationFailsOnChangedFlags_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_SerializationFailsOnChangedFlags_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializationFailsOnChangedFlags_Test_test_info_() {
    *WasmSerializationTest_SerializationFailsOnChangedFlags_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5870);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializationFailsOnChangedFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_5870::release({
                *t_4.p() = make_unique_7ab8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializationFailsOnChangedFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

// {g_is_trap_handler_enabled} is not a {FlagValue}, so {FlagScope} does not
// apply here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerScope {
    pub previous_value_: bool,
}

impl rt::Destroy for TrapHandlerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrapHandlerScope) { TrapHandlerScope::dtor(this) }
}

impl TrapHandlerScope {
    #[inline]
    pub unsafe fn new(enabled: bool) -> Self {
        let this = Self { previous_value_: *g_is_trap_handler_enabled.p() };
        *g_is_trap_handler_enabled.p() = enabled;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *g_is_trap_handler_enabled.p() = (*this).previous_value_; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_vtable {
        destroy: WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // The trap handler can only be enabled once per process, and embedders
        // decide whether to enable it independently of the flags. Emulate
        // deserializing in a process that decided differently.
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            {
                let _flipped = rt::scoped(TrapHandlerScope::new(!*g_is_trap_handler_enabled.p()));
                rt::check!(
                    WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                    V8_Fatal,
                    c"test.Deserialize().is_null()"
                );
            }
            rt::check!(
                !WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"!test.Deserialize().is_null()"
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_test_info_() {
    *WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_28c5);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializationFailsOnChangedTrapHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_28c5::release({
                *t_4.p() = make_unique_94c0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFeatures_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFeatures_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFeatures_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFeatures_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFeatures_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_SerializationFailsOnChangedFeatures_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_SerializationFailsOnChangedFeatures_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_vtable {
        destroy: WasmSerializationTest_SerializationFailsOnChangedFeatures_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_SerializationFailsOnChangedFeatures_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_SerializationFailsOnChangedFeatures_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_SerializationFailsOnChangedFeatures_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            Isolate::SetWasmCustomDescriptorsEnabledCallback(
                WasmExecutionTestBase::current_isolate(),
                WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_546::to_fn_Local_Context(
                    &WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_546 { _empty: 0 },
                ),
            );
            rt::check!(
                WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
            Isolate::SetWasmCustomDescriptorsEnabledCallback(
                WasmExecutionTestBase::current_isolate(),
                WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_550::to_fn_Local_Context(
                    &WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_550 { _empty: 0 },
                ),
            );
            rt::check!(
                !WasmSerializationTester::Deserialize(test, string_view::__Cr_new_41bb1()).is_null(),
                V8_Fatal,
                c"!test.Deserialize().is_null()"
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_test_info_() {
    *WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0147);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializationFailsOnChangedFeatures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_0147::release({
                *t_4.p() = __Cr_make_unique_d69f_712_6d69f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializationFailsOnChangedFeatures_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_546 {
    pub _empty: u8,
}

impl WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_546 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local_Context) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local_Context) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_550 {
    pub _empty: u8,
}

impl WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_550 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local_Context) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local_Context) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test),
    pub Setup: unsafe fn(
        *mut WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_vtable {
        destroy: WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Compile with Turbofan right away.
        let mut no_liftoff = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_liftoff, &raw mut (*v8_flags.p()).liftoff, false);
        let _no_liftoff = rt::guard(&raw mut no_liftoff);
        let mut no_lazy_compilation = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut no_lazy_compilation, &raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
        let _no_lazy_compilation = rt::guard(&raw mut no_lazy_compilation);
        let mut expose_gc = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut expose_gc, &raw mut (*v8_flags.p()).expose_gc, true);
        let _expose_gc = rt::guard(&raw mut expose_gc);
        let i_isolate = WasmExecutionTestBase::InitIsolateOnce();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with an indirect call.
        let mut zone_buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
        {
            rt::large!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, &raw mut zone);
            let _builder = rt::guard(builder);
            let sigs = rt::room!(TestSignatures);
            // Add the "call_indirect" function which calls table0[0].
            let sig_id = WasmModuleBuilder::AddSignature(builder, TestSignatures::i_i(), true, kNoSuperType);
            let f = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_id);
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list_const_u8 {
                    __begin_: &[
                        kExprLocalGet as u8,
                        0u8,
                        kExprIf as u8,
                        kI32Code,
                        kExprLocalGet as u8,
                        0u8,
                        kExprI32Const as u8,
                        (1i32 & ((1 << 7) - 1)) as u8,
                        kExprI32Sub as u8,
                        kExprI32Const as u8,
                        (0i32 & ((1 << 7) - 1)) as u8,
                        kExprCallIndirect as u8,
                        ToByte((sig_id.base.index & ((1i32 << 7) - 1) as u32) as u8 as i32),
                        0u8,
                        kExprElse as u8,
                        kExprI32Const as u8,
                        (42i32 & ((1 << 7) - 1)) as u8,
                        kExprEnd as u8,
                        kExprEnd as u8,
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
            WasmModuleBuilder::AddExport(builder, string_view { __data_: c"call_indirect".as_ptr(), __size_: 13 }, f);
            // Add a function table.
            let table_id = WasmModuleBuilder::AddTable(builder, kWasmFuncRef.base.to_ValueType(), 1);
            WasmModuleBuilder::SetIndirectFunction(builder, table_id, 0, WasmFunctionBuilder::func_index(f));
            // Write the final module into {buffer}.
            WasmModuleBuilder::WriteTo(builder, &raw mut zone_buffer);
        }
        // Compile the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        let mut weak_native_module = weak_ptr_NativeModule::new();
        let _weak_native_module = rt::guard(&raw mut weak_native_module);
        let mut serialized_module = OwnedBuffer::new();
        let _serialized_module = rt::guard(&raw mut serialized_module);
        let mut canonical_sig_id_before_serialization = rt::room!(CanonicalTypeIndex);
        {
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            {
                let _isolate_scope = rt::scoped(Isolate_Scope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::New(
                    v8_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                Context::Enter(Local_Context::op_arrow(&raw const serialization_context));
                let module_object: DirectHandle_WasmModuleObject = {
                    rt::temp!(t_1, CompileTimeImports);
                    rt::temp!(t_3, UniqueArray_u8);
                    rt::temp!(t_2, UniqueArray_const_u8);
                    WasmEngine::SyncCompile(
                        GetWasmEngine(),
                        i_isolate,
                        WasmEnabledFeatures::FromIsolate(i_isolate),
                        {
                            CompileTimeImports::ctor(t_1.p());
                            t_1.live()
                        },
                        &raw mut thrower,
                        {
                            UniqueArray_const_u8::ctor_u8(t_2.p(), {
                                UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const zone_buffer);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        string_view::__Cr_new_41bb1(),
                        MaybeDirectHandle_Map::new(),
                    )
                    .ToHandleChecked()
                };
                let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
                let _native_module = rt::guard(&raw mut native_module);
                weak_ptr_NativeModule::op_assign_NativeModule_0(
                    &raw mut weak_native_module,
                    rt::scoped(CppGCManaged_NativeModule_Ptr::internal_as_shared_ptr_35bd6(&raw mut native_module)).0,
                );
                // Retrieve the canonicalized signature ID.
                let canonical_type_ids: *const vector_CanonicalTypeIndex =
                    &raw const (*NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)))
                        .isorecursive_canonical_type_ids;
                let _cmp = CmpEQImpl_i32_usize(1, vector_CanonicalTypeIndex::size(canonical_type_ids));
                rt::check!(_cmp, V8_Fatal, c"1 == canonical_type_ids.size()");
                canonical_sig_id_before_serialization =
                    *vector_CanonicalTypeIndex::op_index_const(canonical_type_ids, 0);
                // Check that the embedded constant in the code is right.
                let mut code_ref_scope = rt::room!(WasmCodeRefScope);
                WasmCodeRefScope::ctor(&raw mut code_ref_scope);
                let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
                let code = NativeModule::GetCode(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module), 0);
                let mut reloc_it = rt::room!(RelocIterator);
                RelocIterator::ctor_Vector_u8(
                    &raw mut reloc_it,
                    WasmCode::instructions(code),
                    WasmCode::reloc_info(code),
                    WasmCode::constant_pool(code),
                    RelocInfo::ModeMask(RelocInfo::WASM_CANONICAL_SIG_ID),
                );
                rt::check!(!RelocIteratorBase_RelocInfo::done(&raw const reloc_it.base), V8_Fatal, c"!reloc_it.done()");
                let _cmp = CmpEQImpl_u32_u32(
                    canonical_sig_id_before_serialization.base.index,
                    RelocInfo::wasm_canonical_sig_id(RelocIteratorBase_RelocInfo::rinfo(&raw mut reloc_it.base)),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"canonical_sig_id_before_serialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
                );
                RelocIteratorBase_RelocInfo::next(&raw mut reloc_it.base);
                rt::check!(RelocIteratorBase_RelocInfo::done(&raw const reloc_it.base), V8_Fatal, c"reloc_it.done()");
                // Convert to API objects and serialize.
                let v8_module_object = Utils::ToLocal_DirectHandle_WasmModuleObject(module_object);
                {
                    rt::temp!(t_5, CompiledWasmModule);
                    rt::temp!(t_4, OwnedBuffer);
                    CompiledWasmModule::Serialize(t_4.p(), {
                        crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                            t_5.p(),
                            Local_WasmModuleObject::op_arrow(&raw const v8_module_object),
                        );
                        t_5.live()
                    });
                    OwnedBuffer::op_assign(&raw mut serialized_module, t_4.live())
                };
            }
            rt::check!(!OwnedBuffer::empty(&raw const serialized_module), V8_Fatal, c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point_steady_clock_nanoseconds = rt::same_bytes(chrono_now_726c2());
            let end_time = op_add_steady_clock_8409(start_time, seconds::new_i32_0(60));
            while rt::scoped(weak_ptr_NativeModule::lock(&raw const weak_native_module)).0.to_bool() {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    &raw mut no_stack_scanning,
                    crate::src::execution::isolate::Isolate::heap(i_isolate),
                );
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
                Isolate::RequestGarbageCollectionForTesting(v8_isolate, Isolate::kFullGarbageCollection);
                if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                    op_cmp_steady_clock_be2c(rt::same_bytes(chrono_now_726c2()), end_time),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    rt::fatal!(V8_Fatal, c"NativeModule did not die within 60 seconds");
                }
            }
        }
        // Clear canonicalized types, then compile another module which adds a
        // canonical type at the same index we used in the previous module.
        TypeCanonicalizer::EmptyStorageForTesting(GetTypeCanonicalizer());
        {
            let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
            rt::large!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, &raw mut zone);
            let _builder_2 = rt::guard(builder);
            let sigs = rt::room!(TestSignatures);
            let sig_id = WasmModuleBuilder::AddSignature(builder, TestSignatures::v_v(), true, kNoSuperType);
            let f = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_id);
            WasmFunctionBuilder::EmitByte(f, kExprEnd as u8);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower_2 = rt::guard(&raw mut thrower);
            {
                rt::temp!(t_6, CompileTimeImports);
                rt::temp!(t_8, UniqueArray_u8);
                rt::temp!(t_7, UniqueArray_const_u8);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    i_isolate,
                    WasmEnabledFeatures::FromIsolate(i_isolate),
                    {
                        CompileTimeImports::ctor(t_6.p());
                        t_6.live()
                    },
                    &raw mut thrower,
                    {
                        UniqueArray_const_u8::ctor_u8(t_7.p(), {
                            UniqueCopyOf_ZoneBuffer(t_8.p(), &raw const buffer);
                            t_8.live()
                        });
                        t_7.live()
                    },
                    string_view::__Cr_new_41bb1(),
                    MaybeDirectHandle_Map::new(),
                )
                .ToHandleChecked()
            };
        }
        // Now deserialize the previous module.
        let canonical_sig_id_after_deserialization = CanonicalTypeIndex {
            base: TypeIndex { index: canonical_sig_id_before_serialization.base.index.wrapping_add(1) },
        };
        {
            let deserialization_context = Context::New(
                WasmExecutionTestBase::current_isolate(),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local_Context::op_arrow(&raw const deserialization_context));
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower_3 = rt::guard(&raw mut thrower);
            let kNoSourceUrl = string_view::__Cr_new_41bb1();
            let mut wire_bytes_copy = rt::room!(UniqueArray_const_u8);
            {
                rt::temp!(t_9, UniqueArray_u8);
                UniqueCopyOf_ZoneBuffer(t_9.p(), &raw const zone_buffer);
                UniqueArray_const_u8::ctor_u8(&raw mut wire_bytes_copy, t_9.live());
            }
            let _wire_bytes_copy = rt::guard(&raw mut wire_bytes_copy);
            let module_object: DirectHandle_WasmModuleObject = {
                rt::temp!(t_10, CompileTimeImports);
                DeserializeNativeModule(
                    i_isolate,
                    WasmEnabledFeatures::FromIsolate(i_isolate),
                    Vector_const_u8::new_const_u8_18446744073709551615(OwnedBuffer::as_span(
                        &raw const serialized_module,
                    )),
                    &raw mut wire_bytes_copy,
                    {
                        CompileTimeImports::ctor(t_10.p());
                        t_10.live()
                    },
                    kNoSourceUrl,
                )
                .ToHandleChecked()
            };
            // Check that the signature ID got canonicalized to index 1.
            let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
            let _native_module_2 = rt::guard(&raw mut native_module);
            let canonical_type_ids: *const vector_CanonicalTypeIndex =
                &raw const (*NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)))
                    .isorecursive_canonical_type_ids;
            let _cmp = CmpEQImpl_i32_usize(1, vector_CanonicalTypeIndex::size(canonical_type_ids));
            rt::check!(_cmp, V8_Fatal, c"1 == canonical_type_ids.size()");
            let _cmp = CmpEQImpl_65bf(
                canonical_sig_id_after_deserialization,
                *vector_CanonicalTypeIndex::op_index_const(canonical_type_ids, 0),
            );
            rt::check!(_cmp, V8_Fatal, c"canonical_sig_id_after_deserialization == canonical_type_ids[0]");
            // Check that the embedded constant in the code is right.
            let mut code_ref_scope = rt::room!(WasmCodeRefScope);
            WasmCodeRefScope::ctor(&raw mut code_ref_scope);
            let _code_ref_scope_2 = rt::guard(&raw mut code_ref_scope);
            let code = NativeModule::GetCode(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module), 0);
            let mut reloc_it = rt::room!(RelocIterator);
            RelocIterator::ctor_Vector_u8(
                &raw mut reloc_it,
                WasmCode::instructions(code),
                WasmCode::reloc_info(code),
                WasmCode::constant_pool(code),
                RelocInfo::ModeMask(RelocInfo::WASM_CANONICAL_SIG_ID),
            );
            rt::check!(!RelocIteratorBase_RelocInfo::done(&raw const reloc_it.base), V8_Fatal, c"!reloc_it.done()");
            let _cmp = CmpEQImpl_u32_u32(
                canonical_sig_id_after_deserialization.base.index,
                RelocInfo::wasm_canonical_sig_id(RelocIteratorBase_RelocInfo::rinfo(&raw mut reloc_it.base)),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"canonical_sig_id_after_deserialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
            );
            RelocIteratorBase_RelocInfo::next(&raw mut reloc_it.base);
            rt::check!(RelocIteratorBase_RelocInfo::done(&raw const reloc_it.base), V8_Fatal, c"reloc_it.done()");
            // Now call the function.
            let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                &raw mut thrower,
                module_object,
                MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(DirectHandle_JSReceiver::null()),
                MaybeDirectHandle_Map::new(),
            )
            .ToHandleChecked();
            let mut params: [DirectHandle_Object; 1] =
                [DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(1), i_isolate))];
            let result = CallWasmFunctionForTesting(
                i_isolate,
                instance,
                c"call_indirect".as_ptr(),
                ArrayVector_DirectHandle_Object_1(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let _cmp = CmpEQImpl_i32_i32(42, result);
            rt::check!(_cmp, V8_Fatal, c"42 == result");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_test_info_() {
    *WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e72c_ce72c);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeIndirectCallWithDifferentCanonicalId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    555,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                555,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                555,
            ),
            __Cr_unique_ptr_e72c_ce72c::release({
                *t_4.p() = make_unique_188f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializeDetectedFeatures_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializeDetectedFeatures_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSerializationTest_SerializeDetectedFeatures_Test),
    pub delete: unsafe fn(*mut WasmSerializationTest_SerializeDetectedFeatures_Test),
    pub SetUp: unsafe fn(*mut WasmSerializationTest_SerializeDetectedFeatures_Test),
    pub TearDown: unsafe fn(*mut WasmSerializationTest_SerializeDetectedFeatures_Test),
    pub TestBody: unsafe fn(*mut WasmSerializationTest_SerializeDetectedFeatures_Test),
    pub Setup:
        unsafe fn(*mut WasmSerializationTest_SerializeDetectedFeatures_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSerializationTest_SerializeDetectedFeatures_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSerializationTest_SerializeDetectedFeatures_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSerializationTest_SerializeDetectedFeatures_Test_vtable {
        destroy: WasmSerializationTest_SerializeDetectedFeatures_Test::dtor,
        delete: |p0| unsafe {
            WasmSerializationTest_SerializeDetectedFeatures_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSerializationTest_SerializeDetectedFeatures_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSerializationTest_SerializeDetectedFeatures_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut tier_up_quickly = rt::room!(FlagScope_i32);
        FlagScope_i32::ctor(&raw mut tier_up_quickly, &raw mut (*v8_flags.p()).wasm_tiering_budget, 10);
        let _tier_up_quickly = rt::guard(&raw mut tier_up_quickly);
        let mut expose_gc = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut expose_gc, &raw mut (*v8_flags.p()).expose_gc, true);
        let _expose_gc = rt::guard(&raw mut expose_gc);
        let i_isolate = WasmExecutionTestBase::InitIsolateOnce();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with a tail call.
        let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
        {
            rt::large!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, &raw mut zone);
            let _builder = rt::guard(builder);
            // Add a function which is tail-called by another one.
            let sig_i_v = WasmModuleBuilder::AddSignature(builder, TestSignatures::i_v(), true, kNoSuperType);
            let a = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_i_v);
            WasmFunctionBuilder::EmitCode(
                a,
                initializer_list_const_u8 {
                    __begin_: &[kExprI32Const as u8, (11i32 & ((1 << 7) - 1)) as u8, kExprEnd as u8] as *const [u8; 3]
                        as *const u8,
                    __size_: 3,
                },
            );
            WasmModuleBuilder::AddExport(builder, string_view { __data_: c"a".as_ptr(), __size_: 1 }, a);
            // Add the function which tail-calls the first one.
            let b = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_i_v);
            WasmFunctionBuilder::EmitCode(
                b,
                initializer_list_const_u8 {
                    __begin_: &[kExprReturnCall as u8, WasmFunctionBuilder::func_index(a) as u8, kExprEnd as u8]
                        as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            WasmModuleBuilder::AddExport(builder, string_view { __data_: c"b".as_ptr(), __size_: 1 }, b);
            // Write the final module into {buffer}.
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
        }
        // Compile and initialize the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        let mut weak_native_module = weak_ptr_NativeModule::new();
        let _weak_native_module = rt::guard(&raw mut weak_native_module);
        let mut serialized_module = OwnedBuffer::new();
        let _serialized_module = rt::guard(&raw mut serialized_module);
        {
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower = rt::guard(&raw mut thrower);
            {
                let _isolate_scope = rt::scoped(Isolate_Scope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::New(
                    v8_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                Context::Enter(Local_Context::op_arrow(&raw const serialization_context));
                let module_object: DirectHandle_WasmModuleObject = {
                    rt::temp!(t_1, CompileTimeImports);
                    rt::temp!(t_3, UniqueArray_u8);
                    rt::temp!(t_2, UniqueArray_const_u8);
                    WasmEngine::SyncCompile(
                        GetWasmEngine(),
                        i_isolate,
                        WasmEnabledFeatures::FromIsolate(i_isolate),
                        {
                            CompileTimeImports::ctor(t_1.p());
                            t_1.live()
                        },
                        &raw mut thrower,
                        {
                            UniqueArray_const_u8::ctor_u8(t_2.p(), {
                                UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const buffer);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        string_view::__Cr_new_41bb1(),
                        MaybeDirectHandle_Map::new(),
                    )
                    .ToHandleChecked()
                };
                let _cmp = CmpEQImpl_9569(
                    WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(EnumSet_WasmDetectedFeature_usize {
                        bits_: 262144,
                    }),
                    CompilationState::detected_features(NativeModule::compilation_state(
                        CppGCManaged_NativeModule_Ptr::op_arrow(
                            &mut rt::scoped(WasmModuleObject::native_module(
                                module_object.op_arrow().op_arrow().op_arrow(),
                            ))
                            .0,
                        ),
                    )),
                );
                rt::check!(_cmp, V8_Fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
                weak_ptr_NativeModule::op_assign_NativeModule_0(
                    &raw mut weak_native_module,
                    rt::scoped(CppGCManaged_NativeModule_Ptr::internal_as_shared_ptr_c593a(
                        &mut rt::scoped(WasmModuleObject::native_module(
                            module_object.op_arrow().op_arrow().op_arrow(),
                        ))
                        .0,
                    ))
                    .0,
                );
                // Now call the tail-calling function "b". This triggers lazy compilation,
                // which should not DCHECK because of a new detected feature.
                let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
                    GetWasmEngine(),
                    i_isolate,
                    &raw mut thrower,
                    module_object,
                    MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(
                        DirectHandle_JSReceiver::null(),
                    ),
                    MaybeDirectHandle_Map::new(),
                )
                .ToHandleChecked();
                let v8_module_object = Utils::ToLocal_DirectHandle_WasmModuleObject(module_object);
                // Call function "a" until serialization succeeds (once we have TF code).
                let start_time: time_point_steady_clock_nanoseconds = rt::same_bytes(chrono_now_726c2());
                let end_time = op_add_steady_clock_8409(start_time, seconds::new_i32_0(60));
                loop {
                    let result = CallWasmFunctionForTesting(
                        i_isolate,
                        instance,
                        c"a".as_ptr(),
                        Vector_const_DirectHandle_Object::new(),
                        std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                    );
                    let _cmp = CmpEQImpl_i32_i32(11, result);
                    rt::check!(_cmp, V8_Fatal, c"11 == result");
                    {
                        rt::temp!(t_5, CompiledWasmModule);
                        rt::temp!(t_4, OwnedBuffer);
                        CompiledWasmModule::Serialize(t_4.p(), {
                            crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                                t_5.p(),
                                Local_WasmModuleObject::op_arrow(&raw const v8_module_object),
                            );
                            t_5.live()
                        });
                        OwnedBuffer::op_assign(&raw mut serialized_module, t_4.live())
                    };
                    if !OwnedBuffer::empty(&raw const serialized_module) {
                        break;
                    }
                    Isolate::RequestGarbageCollectionForTesting(v8_isolate, Isolate::kFullGarbageCollection);
                    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                        op_cmp_steady_clock_be2c(rt::same_bytes(chrono_now_726c2()), end_time),
                        _CmpUnspecifiedParam { _empty: 0 },
                    ) {
                        rt::fatal!(V8_Fatal, c"Tier-up didn't complete within 60 seconds");
                    }
                }
            }
            rt::check!(!OwnedBuffer::empty(&raw const serialized_module), V8_Fatal, c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point_steady_clock_nanoseconds = rt::same_bytes(chrono_now_726c2());
            let end_time = op_add_steady_clock_8409(start_time, seconds::new_i32_0(60));
            while rt::scoped(weak_ptr_NativeModule::lock(&raw const weak_native_module)).0.to_bool() {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    &raw mut no_stack_scanning,
                    crate::src::execution::isolate::Isolate::heap(i_isolate),
                );
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
                Isolate::RequestGarbageCollectionForTesting(v8_isolate, Isolate::kFullGarbageCollection);
                if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                    op_cmp_steady_clock_be2c(rt::same_bytes(chrono_now_726c2()), end_time),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) {
                    rt::fatal!(V8_Fatal, c"NativeModule did not die within 60 seconds");
                }
            }
        }
        // Now deserialize the module and check the detected features again.
        {
            let deserialization_context = Context::New(
                WasmExecutionTestBase::current_isolate(),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local_Context::op_arrow(&raw const deserialization_context));
            let mut thrower = rt::room!(ErrorThrower);
            ErrorThrower::ctor(&raw mut thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower_2 = rt::guard(&raw mut thrower);
            let kNoSourceUrl = string_view::__Cr_new_41bb1();
            let mut wire_bytes_copy = rt::room!(UniqueArray_const_u8);
            {
                rt::temp!(t_6, UniqueArray_u8);
                UniqueCopyOf_ZoneBuffer(t_6.p(), &raw const buffer);
                UniqueArray_const_u8::ctor_u8(&raw mut wire_bytes_copy, t_6.live());
            }
            let _wire_bytes_copy = rt::guard(&raw mut wire_bytes_copy);
            let module_object: DirectHandle_WasmModuleObject = {
                rt::temp!(t_7, CompileTimeImports);
                DeserializeNativeModule(
                    i_isolate,
                    WasmEnabledFeatures::FromIsolate(i_isolate),
                    Vector_const_u8::new_const_u8_18446744073709551615(OwnedBuffer::as_span(
                        &raw const serialized_module,
                    )),
                    &raw mut wire_bytes_copy,
                    {
                        CompileTimeImports::ctor(t_7.p());
                        t_7.live()
                    },
                    kNoSourceUrl,
                )
                .ToHandleChecked()
            };
            let _cmp = CmpEQImpl_9569(
                WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(EnumSet_WasmDetectedFeature_usize {
                    bits_: 262144,
                }),
                CompilationState::detected_features(NativeModule::compilation_state(
                    CppGCManaged_NativeModule_Ptr::op_arrow(
                        &mut rt::scoped(WasmModuleObject::native_module(
                            module_object.op_arrow().op_arrow().op_arrow(),
                        ))
                        .0,
                    ),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
            // Now call the tail-calling function "b". This triggers lazy compilation,
            // which should not DCHECK because of a new detected feature.
            let instance: DirectHandle_WasmInstanceObject = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                &raw mut thrower,
                module_object,
                MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(DirectHandle_JSReceiver::null()),
                MaybeDirectHandle_Map::new(),
            )
            .ToHandleChecked();
            let result = CallWasmFunctionForTesting(
                i_isolate,
                instance,
                c"b".as_ptr(),
                Vector_const_DirectHandle_Object::new(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let _cmp = CmpEQImpl_i32_i32(11, result);
            rt::check!(_cmp, V8_Fatal, c"11 == result");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializeDetectedFeatures_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSerializationTest_SerializeDetectedFeatures_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializeDetectedFeatures_Test_test_info_() {
    *WasmSerializationTest_SerializeDetectedFeatures_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad91);
        string::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializeDetectedFeatures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    744,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                744,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                744,
            ),
            unique_ptr_ad91::release({
                *t_4.p() = make_unique_34e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializeDetectedFeatures_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
