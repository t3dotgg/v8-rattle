// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-serialization-unittest.cc

use crate::imports::chrono_now_726c2;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{CompiledWasmModule, OwnedBuffer};
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__chrono::duration::{nanoseconds, seconds};
use crate::lib::__chrono::steady_clock::steady_clock;
use crate::lib::__chrono::time_point::time_point;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::weak_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2ed5_32ed5, __Cr_unique_ptr_e72c_ce72c, make_unique_T_712, unique_ptr_0147, unique_ptr_28c5,
    unique_ptr_540f, unique_ptr_5870, unique_ptr_73fe, unique_ptr_7ebd, unique_ptr_98ed, unique_ptr_Allocator,
    unique_ptr_aad5, unique_ptr_abdf, unique_ptr_ad91, unique_ptr_b614, unique_ptr_c3c6, unique_ptr_const_i8_array,
    unique_ptr_d171, unique_ptr_e16f, unique_ptr_u8_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_CanonicalTypeIndex, vector_CompiledWasmModule, vector_WasmFunction};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_d0d1d,
};
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_ZoneBuffer, UniqueCopyOf_span_const_u8};
use crate::src::base::vector::{
    VectorOf_span_const_u8_ref, base_ArrayVector_T_243_ac2ff, base_Vector_02473, base_Vector_d161b,
};
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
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
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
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
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::version_utils::ScopedVersionEmbedderString;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte;
use crate::test_::common::wasm::wasm_module_runner::CallWasmFunctionForTesting;
use crate::test_::unittests::copies::lib::__chrono::time_point::{op_add_steady_clock_8409, op_cmp_steady_clock_be2c};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_65bf, CmpEQImpl_9569, CmpEQImpl_Ptr_ref_Ptr_ref, CmpEQImpl_string_ref_i8_ptr,
    CmpEQImpl_u32_atomic_u32_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, GetTypeId_WasmUninitializedTestBase,
};
use crate::test_::unittests::heap::heap_utils::InvokeMemoryReducingMajorGCs;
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
pub struct WasmSerializationTester {
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    /// TODO(14179): Add tests for de/serializing modules with compile-time
    /// imports.
    pub compile_imports_: CompileTimeImports,
    pub data_: OwnedBuffer,
    pub wire_bytes_: __Cr_span_af3c9<u8, *const u8>,
    pub serialized_bytes_: __Cr_span_af3c9<u8, *const u8>,
    pub tier_up_quickly_: FlagScope<i32>,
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
        (*this).wire_bytes_ = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        (*this).serialized_bytes_ = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
        FlagScope::<i32>::ctor(&raw mut (*this).tier_up_quickly_, &raw mut (*v8_flags.p()).wasm_tiering_budget, 1000);
        Self::SetUp(this, embedder_string);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        while Isolate::InContext(WasmExecutionTestBase::current_isolate()) {
            Context::Exit(Local::<Context>::op_arrow(&Isolate::GetCurrentContext(
                WasmExecutionTestBase::current_isolate(),
            )));
        }
        FlagScope::<i32>::internal_dtor_cbb74(&raw mut (*this).tier_up_quickly_);
        OwnedBuffer::dtor(&raw mut (*this).data_);
        CompileTimeImports::dtor(&raw mut (*this).compile_imports_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
    }
}

pub static WasmSerializationTester_kFunctionName: rt::Const<*const i8> = rt::Const::new(c"increment".as_ptr());

impl WasmSerializationTester {
    #[inline]
    pub unsafe fn BuildWireBytes(zone: *mut Zone, buffer: *mut ZoneBuffer) {
        let builder = Zone::New_WasmModuleBuilder(zone, zone);
        let sigs = rt::room!(TestSignatures);
        // Generate 3 functions, and export the last one with the name "increment".
        let mut f = std::ptr::null_mut::<WasmFunctionBuilder>();
        for _ in 0..3i32 {
            f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_i());
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list::<u8> {
                    __begin_: &[kExprLocalGet as u8, 0, kExprI32Const as u8, 1, kExprI32Add as u8, kExprEnd as u8]
                        as *const [u8; 6] as *const u8,
                    __size_: 6,
                },
            );
        }
        WasmModuleBuilder::AddExport(
            builder,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*WasmSerializationTester_kFunctionName.p()),
            f,
        );
        WasmModuleBuilder::WriteTo(builder, buffer);
    }

    #[inline]
    pub unsafe fn ClearSerializedData(this: *mut Self) {
        (*this).serialized_bytes_ = __Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d();
    }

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
    pub unsafe fn Deserialize(
        this: *mut Self,
        source_url: basic_string_view<i8, char_traits_i8>,
    ) -> MaybeDirectHandle<WasmModuleObject> {
        // Create a separate copy because some tests want to deserialize multiple
        // times.
        rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t_1, UniqueArray<u8>);
            UniqueCopyOf_span_const_u8(t_1.p(), (*this).wire_bytes_);
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(wire_bytes_copy, t_1.live());
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        DeserializeNativeModule(
            WasmExecutionTestBase::current_i_isolate(),
            WasmEnabledFeatures::FromIsolate(WasmExecutionTestBase::current_i_isolate()),
            VectorOf_span_const_u8_ref((*this).serialized_bytes_),
            wire_bytes_copy,
            &raw const (*this).compile_imports_,
            source_url,
        )
    }

    #[inline]
    pub unsafe fn DeserializeAndRun(this: *mut Self) {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, WasmExecutionTestBase::current_i_isolate(), rt::EMPTY.as_ptr());
        let _thrower = rt::guard(thrower);
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        rt::check!(
            Self::Deserialize(this, basic_string_view::<i8, char_traits_i8>::new())
                .internal_ToHandle_T_const_282_87837(&raw mut module_object),
            V8_Fatal,
            c"Deserialize().ToHandle(&module_object)"
        );
        {
            let mut native_module =
                WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _native_module = rt::guard(&raw mut native_module);
            let deserialized_module_wire_bytes =
                NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
            let _cmp = CmpEQImpl_usize_usize(deserialized_module_wire_bytes.size(), (*this).wire_bytes_.size());
            rt::check!(_cmp, V8_Fatal, c"deserialized_module_wire_bytes.size() == wire_bytes_.size()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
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
        let instance = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            WasmExecutionTestBase::current_i_isolate(),
            thrower,
            module_object,
            MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(DirectHandle::<JSReceiver>::null()),
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked();
        let mut params: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(41),
            WasmExecutionTestBase::current_i_isolate(),
        ))];
        let result = CallWasmFunctionForTesting(
            WasmExecutionTestBase::current_i_isolate(),
            instance,
            *WasmSerializationTester_kFunctionName.p(),
            base_ArrayVector_T_243_ac2ff::<DirectHandle<Object>, 1>(&raw mut params)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
            std::ptr::null_mut::<unique_ptr_const_i8_array>(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, result);
        rt::check!(_cmp, V8_Fatal, c"42 == result");
    }

    #[inline]
    pub unsafe fn CollectGarbage(this: *mut Self) {
        // Try hard to collect all garbage and will therefore also invoke all weak
        // callbacks of actually unreachable persistent handles.
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, WasmExecutionTestBase::current_heap());
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        InvokeMemoryReducingMajorGCs(WasmExecutionTestBase::current_i_isolate());
    }

    #[inline]
    pub unsafe fn wire_bytes(this: *const Self) -> __Cr_span_af3c9<u8, *const u8> { (*this).wire_bytes_ }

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
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            crate::src::execution::isolate::Isolate::array_buffer_allocator(WasmExecutionTestBase::current_i_isolate());
        let serialization_v8_isolate = Isolate::New(create_params);
        let serialization_isolate = serialization_v8_isolate as *mut crate::src::execution::isolate::Isolate;
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, serialization_isolate, rt::EMPTY.as_ptr());
        let _thrower = rt::guard(thrower);
        // Keep a weak pointer so we can check that the native module dies after
        // serialization (when the isolate is disposed).
        let mut weak_native_module = weak_ptr::<NativeModule>::new();
        let _weak_native_module = rt::guard(&raw mut weak_native_module);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(serialization_v8_isolate));
            let _scope = rt::scoped(HandleScope::new(serialization_isolate));
            let serialization_context = Context::New(
                serialization_v8_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local::<Context>::op_arrow(&raw const serialization_context));
            let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    serialization_isolate,
                    WasmEnabledFeatures::FromIsolate(serialization_isolate),
                    {
                        Self::MakeCompileTimeImports(t_1.p(), this);
                        t_1.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                            UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const buffer);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    basic_string_view::<i8, char_traits_i8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            let module_object = maybe_module_object.ToHandleChecked();
            weak_ptr::<NativeModule>::op_assign_1228(
                &raw mut weak_native_module,
                rt::scoped(CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_8cdcb(
                    &mut rt::scoped(WasmModuleObject::native_module(
                        module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0,
                ))
                .0,
            );
            // Check that the native module exists at this point.
            rt::check!(
                rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.__Cr_to_bool_const_8afed(),
                V8_Fatal,
                c"weak_native_module.lock()"
            );
            let v8_module_obj =
                Utils::ToLocal_DirectHandle_JSObject(internal_Cast_T_SourceLocation_520_cef79::<
                    WasmModuleObject,
                    JSObject,
                >(module_object, SourceLocation::CurrentIfDebug()));
            rt::check!(
                Value::IsWasmModuleObject(
                    Local::<crate::include::v8_object::Object>::op_arrow(&raw const v8_module_obj) as *const Value
                ),
                V8_Fatal,
                c"v8_module_obj->IsWasmModuleObject()"
            );
            let v8_module_object = v8_module_obj.v8_As_const_432_fa655::<crate::include::v8_wasm::WasmModuleObject>();
            rt::local!(compiled_module, CompiledWasmModule);
            crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                compiled_module,
                Local::<crate::include::v8_wasm::WasmModuleObject>::op_arrow(&raw const v8_module_object),
            );
            let _compiled_module = rt::guard(compiled_module);
            let uncompiled_bytes = CompiledWasmModule::GetWireBytesRef(compiled_module);
            let bytes_copy =
                Zone::internal_AllocateArray_usize_115_61ec7::<u8>(Self::zone(this), uncompiled_bytes.size());
            rt::memcpy(
                bytes_copy as *mut rt::c_void,
                uncompiled_bytes.data() as *const rt::c_void,
                uncompiled_bytes.size(),
            );
            (*this).wire_bytes_ =
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_87c3f(bytes_copy, uncompiled_bytes.size());
            // Run the code until tier-up (of the single function) was observed.
            let instance = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                serialization_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked();
            rt::check!(OwnedBuffer::empty(&raw const (*this).data_), V8_Fatal, c"data_.empty()");
            while OwnedBuffer::empty(&raw const (*this).data_) {
                CallWasmFunctionForTesting(
                    serialization_isolate,
                    instance,
                    *WasmSerializationTester_kFunctionName.p(),
                    base_Vector_d161b::<DirectHandle<Object>>::new(),
                    std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                );
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(embedder_string));
                {
                    rt::temp!(t_4, OwnedBuffer);
                    CompiledWasmModule::Serialize(t_4.p(), compiled_module);
                    OwnedBuffer::op_assign(&raw mut (*this).data_, t_4.live());
                }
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
        while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.__Cr_to_bool_const_8afed() {}
        (*this).serialized_bytes_ = OwnedBuffer::as_span(&raw const (*this).data_);
        let _new_scope =
            rt::scoped(crate::include::v8_local_handle::HandleScope::new(WasmExecutionTestBase::current_isolate()));
        let deserialization_context = Context::New(
            WasmExecutionTestBase::current_isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const deserialization_context));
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
        rt::local!(test, WasmSerializationTester);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e16f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeValidModule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                236,
            ),
            unique_ptr_e16f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_DeserializeValidModule_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_DeserializeValidModule_Test>::internal_new_e6e3f(),
                );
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            rt::local!(url, basic_string<i8>);
            <basic_string<i8>>::ctor_0(url, c"http://example.com/example.wasm".as_ptr(), rt::zeroed!(allocator<i8>));
            let _url = rt::guard(url);
            let mut module_object = DirectHandle::<WasmModuleObject>::new();
            rt::check!(
                WasmSerializationTester::Deserialize(test, <basic_string<i8>>::to_string_view(url))
                    .internal_ToHandle_T_const_282_87837(&raw mut module_object),
                V8_Fatal,
                c"test.Deserialize(url).ToHandle(&module_object)"
            );
            let url_str = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                Script::name(
                    WasmModuleObject::script(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let _cmp = CmpEQImpl_string_ref_i8_ptr(
                url,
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b614);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeWithSourceUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                245,
            ),
            unique_ptr_b614::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_DeserializeWithSourceUrl_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_DeserializeWithSourceUrl_Test>::internal_new_2dc88(),
                );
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::InvalidateVersion(test);
            rt::check!(
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeMismatchingVersion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_c3c6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_DeserializeMismatchingVersion_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_DeserializeMismatchingVersion_Test>::internal_new_e4859(),
                );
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
            rt::local!(test, WasmSerializationTester);
            WasmSerializationTester::ctor(test, rt::EMPTY.as_ptr());
            let _test = rt::guard(test);
            {
                let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder = rt::scoped(ScopedVersionEmbedderString::new(rt::EMPTY.as_ptr()));
                rt::check!(
                    !WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                        .is_null(),
                    V8_Fatal,
                    c"!test.Deserialize().is_null()"
                );
                let _mismatching_embedder = rt::scoped(ScopedVersionEmbedderString::new(c"-test".as_ptr()));
                rt::check!(
                    WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                        .is_null(),
                    V8_Fatal,
                    c"test.Deserialize().is_null()"
                );
            }
            WasmSerializationTester::CollectGarbage(test);
        }
        {
            rt::local!(test, WasmSerializationTester);
            WasmSerializationTester::ctor(test, c"-test".as_ptr());
            let _test_2 = rt::guard(test);
            {
                let _scope_2 = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
                let _embedder_2 = rt::scoped(ScopedVersionEmbedderString::new(c"-test".as_ptr()));
                rt::check!(
                    !WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                        .is_null(),
                    V8_Fatal,
                    c"!test.Deserialize().is_null()"
                );
                let _mismatching_embedder_2 = rt::scoped(ScopedVersionEmbedderString::new(c"-test.2".as_ptr()));
                rt::check!(
                    WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                        .is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_540f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeEmbedderString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_540f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_DeserializeEmbedderString_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_DeserializeEmbedderString_Test>::internal_new_f99c2(),
                );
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::ClearSerializedData(test);
            rt::check!(
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ebd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeNoSerializedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_7ebd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_DeserializeNoSerializedData_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_DeserializeNoSerializedData_Test>::internal_new_cbf24(),
                );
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            WasmSerializationTester::InvalidateVersion(test);
            WasmSerializationTester::InvalidateWireBytes(test);
            rt::check!(
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98ed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeWireBytesAndSerializedDataInvalid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                304,
            ),
            unique_ptr_98ed::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test,
                >::internal_new_4040a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeWireBytesAndSerializedDataInvalid_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn False(context: Local<Context>, source: Local<crate::include::v8_primitive::String_>) -> bool { false }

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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            Isolate::SetAllowWasmCodeGenerationCallback(WasmExecutionTestBase::current_isolate(), Some(False_plain));
            rt::check!(
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aad5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BlockWasmCodeGenAtDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_aad5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationTest_BlockWasmCodeGenAtDeserialization_Test,
                >::internal_new_665c8());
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
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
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
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        WasmSerializationTester::BuildWireBytes(zone, &raw mut buffer);
        let mut array_buffer_allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _array_buffer_allocator = rt::guard(&raw mut array_buffer_allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = array_buffer_allocator.get();
        let from_isolate = Isolate::New(create_params);
        let mut store = vector_CompiledWasmModule::new();
        let _store = rt::guard(&raw mut store);
        let mut original_native_module = CppGCManaged_Ptr::<NativeModule>::new();
        let _original_native_module = rt::guard(&raw mut original_native_module);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(from_isolate));
            let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(from_isolate));
            let env = Context::New(
                from_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, env);
            let _context_scope = rt::guard(context_scope);
            let from_i_isolate = from_isolate as *mut crate::src::execution::isolate::Isolate;
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, from_i_isolate, c"TestCompiledWasmModulesTransfer".as_ptr());
            let _thrower = rt::guard(thrower);
            let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_3, UniqueArray<u8>);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    from_i_isolate,
                    WasmEnabledFeatures::FromIsolate(from_i_isolate),
                    {
                        CompileTimeImports::ctor(t_1.p());
                        t_1.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                            UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const buffer);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    basic_string_view::<i8, char_traits_i8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            let module_object = maybe_module_object.ToHandleChecked();
            let v8_module = Local::<crate::include::v8_wasm::WasmModuleObject>::v8_Cast_T_416_d5435::<
                crate::include::v8_object::Object,
            >(Utils::ToLocal_DirectHandle_JSObject(
                internal_Cast_T_SourceLocation_520_cef79::<WasmModuleObject, JSObject>(
                    module_object,
                    SourceLocation::CurrentIfDebug(),
                ),
            ));
            {
                rt::temp!(t_4, CompiledWasmModule);
                crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                    t_4.p(),
                    Local::<crate::include::v8_wasm::WasmModuleObject>::op_arrow(&raw const v8_module),
                );
                vector_CompiledWasmModule::push_back_CompiledWasmModule_ref(&raw mut store, t_4.live());
            }
            CppGCManaged_Ptr::<NativeModule>::op_assign(
                &raw mut original_native_module,
                &mut rt::scoped(WasmModuleObject::native_module(
                    module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            );
        }
        let to_isolate = Isolate::New(create_params);
        {
            let _isolate_scope_2 = rt::scoped(Isolate_Scope::new(to_isolate));
            let _scope_2 = rt::scoped(crate::include::v8_local_handle::HandleScope::new(to_isolate));
            let env = Context::New(
                to_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, env);
            let _context_scope_2 = rt::guard(context_scope);
            let mut transferred_module = crate::include::v8_wasm::WasmModuleObject::FromCompiledModule(
                to_isolate,
                vector_CompiledWasmModule::op_index(&raw mut store, 0),
            );
            rt::check!(!transferred_module.IsEmpty(), V8_Fatal, c"!transferred_module.IsEmpty()");
            let module_object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, WasmModuleObject>(
                Utils::OpenDirectHandle_Object_ptr(
                    Local::<crate::include::v8_wasm::WasmModuleObject>::op_deref(&MaybeLocal::<
                        crate::include::v8_wasm::WasmModuleObject,
                    >::ToLocalChecked(
                        &raw mut transferred_module
                    )) as *const crate::include::v8_object::Object,
                    false,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let mut transferred_native_module =
                WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _transferred_native_module = rt::guard(&raw mut transferred_native_module);
            let _cmp = CmpEQImpl_Ptr_ref_Ptr_ref(&raw const original_native_module, transferred_native_module);
            rt::check!(_cmp, V8_Fatal, c"original_native_module == transferred_native_module");
        }
        Isolate::Dispose(to_isolate);
        CppGCManaged_Ptr::<NativeModule>::Reset(&raw mut original_native_module);
        Isolate::Dispose(from_isolate);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_test_info_() {
    *WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abdf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompiledWasmModulesTransfer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    330,
                );
                t_2.live()
            },
            GetTypeId_WasmUninitializedTestBase(),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver_WasmUninitializedTestBase::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                330,
            ),
            unique_ptr_abdf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test,
                >::internal_new_1d983());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationUninitializedTest_CompiledWasmModulesTransfer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        rt::check!(
            WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                .internal_ToHandle_T_const_282_87837(&raw mut module_object),
            V8_Fatal,
            c"test.Deserialize().ToHandle(&module_object)"
        );
        let mut native_module =
            WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let _cmp = CmpEQImpl_i32_usize(
            3,
            vector_WasmFunction::size(
                &raw const (*NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)))
                    .functions,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == native_module->module()->functions.size()");
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        // The deserialized code must be TurboFan (we wait for tier-up before
        // serializing).
        let turbofan_code =
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module), 2);
        rt::check!(!turbofan_code.is_null(), V8_Fatal, c"(turbofan_code) != nullptr");
        let _cmp = base_CmpEQImpl_T_T_424_d0d1d(execution_tier::kTurbofan, WasmCode::tier(turbofan_code));
        rt::check!(_cmp, V8_Fatal, c"ExecutionTier::kTurbofan == turbofan_code->tier()");
        WasmEngine::EnterDebuggingForIsolate(GetWasmEngine(), isolate);
        // Entering debugging should delete all code, so that debug code gets compiled
        // lazily.
        rt::check!(
            NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module), 0).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d171);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TierDownAfterDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    388,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                388,
            ),
            unique_ptr_d171::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_TierDownAfterDeserialization_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_TierDownAfterDeserialization_Test>::internal_new_1e244(),
                );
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
        rt::local!(no_tier_up, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_tier_up, &raw mut (*v8_flags.p()).wasm_tier_up, false);
        let _no_tier_up = rt::guard(no_tier_up);
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"test_zone".as_ptr());
        let _zone = rt::guard(zone);
        WasmExecutionTestBase::InitIsolateOnce();
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut wire_bytes_buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        WasmSerializationTester::BuildWireBytes(zone, &raw mut wire_bytes_buffer);
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"Test".as_ptr());
        let _thrower = rt::guard(thrower);
        let maybe_module_object: MaybeDirectHandle<WasmModuleObject> = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8>);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                WasmEnabledFeatures::FromIsolate(isolate),
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                        UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const wire_bytes_buffer);
                        t_3.live()
                    });
                    t_2.live()
                },
                basic_string_view::<i8, char_traits_i8>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
        };
        let module_object = maybe_module_object.ToHandleChecked();
        let mut native_module =
            WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        rt::local!(wasm_serializer, WasmSerializer);
        WasmSerializer::ctor(wasm_serializer, CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module));
        let _wasm_serializer = rt::guard(wasm_serializer);
        let buffer_size = WasmSerializer::GetSerializedNativeModuleSize(wasm_serializer);
        let mut buffer =
            unique_ptr_u8_array::new_445(rt::operator_new(rt::array_size::<u8>(buffer_size, 0)) as *mut u8);
        let _buffer = rt::guard(&raw mut buffer);
        // Serialization is expected to fail if there is no TurboFan function to
        // serialize.
        rt::check!(
            !WasmSerializer::SerializeNativeModule(
                wasm_serializer,
                base_Vector_02473::<u8>::new_T_usize(buffer.get(), buffer_size)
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ed5_32ed5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializeLiftoffModuleFails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    413,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                413,
            ),
            __Cr_unique_ptr_2ed5_32ed5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_SerializeLiftoffModuleFails_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_SerializeLiftoffModuleFails_Test>::internal_new_94480(),
                );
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        let isolate = WasmExecutionTestBase::current_i_isolate();
        let mut serialized_bytes = OwnedBuffer::new();
        let _serialized_bytes = rt::guard(&raw mut serialized_bytes);
        let mut mock_budget: [u32; 3] = [1, 2, 3];
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut module_object = DirectHandle::<WasmModuleObject>::new();
            rt::check!(
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                    .internal_ToHandle_T_const_282_87837(&raw mut module_object),
                V8_Fatal,
                c"test.Deserialize().ToHandle(&module_object)"
            );
            let mut native_module =
                WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _native_module = rt::guard(&raw mut native_module);
            rt::memcpy_inline(
                NativeModule::tiering_budget_array(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module))
                    as *mut rt::c_void,
                &raw mut mock_budget as *const rt::c_void,
                rt::len(&raw const mock_budget) * size_of::<u32>(),
            );
            let v8_module_obj =
                Utils::ToLocal_DirectHandle_JSObject(internal_Cast_T_SourceLocation_520_cef79::<
                    WasmModuleObject,
                    JSObject,
                >(module_object, SourceLocation::CurrentIfDebug()));
            rt::check!(
                Value::IsWasmModuleObject(
                    Local::<crate::include::v8_object::Object>::op_arrow(&raw const v8_module_obj) as *const Value
                ),
                V8_Fatal,
                c"v8_module_obj->IsWasmModuleObject()"
            );
            let v8_module_object = v8_module_obj.v8_As_const_432_fa655::<crate::include::v8_wasm::WasmModuleObject>();
            {
                rt::temp!(t_2, CompiledWasmModule);
                rt::temp!(t_1, OwnedBuffer);
                CompiledWasmModule::Serialize(t_1.p(), {
                    crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                        t_2.p(),
                        Local::<crate::include::v8_wasm::WasmModuleObject>::op_arrow(&raw const v8_module_object),
                    );
                    t_2.live()
                });
                OwnedBuffer::op_assign(&raw mut serialized_bytes, t_1.live());
            }
            // Change one entry in the tiering budget after serialization to make sure
            // the module gets deserialized and not just loaded from the module cache.
            __Cr___atomic_base_b8bb1::<u32>::__Cr_op_post_inc_i32_c5872(
                NativeModule::tiering_budget_array(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module))
                    .add(0) as *mut __Cr___atomic_base_b8bb1<u32>,
                0,
            );
        }
        WasmSerializationTester::CollectGarbage(test);
        let _scope_2 = rt::scoped(HandleScope::new(isolate));
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        let mut compile_imports = rt::room!(CompileTimeImports);
        WasmSerializationTester::MakeCompileTimeImports(&raw mut compile_imports, test);
        let _compile_imports = rt::guard(&raw mut compile_imports);
        rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t_3, UniqueArray<u8>);
            UniqueCopyOf_span_const_u8(t_3.p(), WasmSerializationTester::wire_bytes(test));
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(wire_bytes_copy, t_3.live());
        }
        let _wire_bytes_copy = rt::guard(wire_bytes_copy);
        rt::check!(DeserializeNativeModule(isolate, WasmEnabledFeatures::FromIsolate(isolate), base_Vector_d161b::<u8>::base_new_T_59_857cb(OwnedBuffer::as_span(&raw const serialized_bytes)), wire_bytes_copy, &raw const compile_imports, basic_string_view::<i8, char_traits_i8>::new()).internal_ToHandle_T_const_282_87837(&raw mut module_object), V8_Fatal, c"DeserializeNativeModule( isolate, WasmEnabledFeatures::FromIsolate(isolate), serialized_bytes.as_span(), wire_bytes_copy, compile_imports, {}) .ToHandle(&module_object)");
        let mut native_module =
            WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module_2 = rt::guard(&raw mut native_module);
        let mut i: usize = 0;
        while i < rt::len(&raw const mock_budget) {
            let _cmp = CmpEQImpl_u32_atomic_u32_ref(
                *(&raw mut mock_budget as *mut u32).add(i),
                NativeModule::tiering_budget_array(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module))
                    .add(i),
            );
            rt::check!(_cmp, V8_Fatal, c"mock_budget[i] == native_module->tiering_budget_array()[i]");
            i += 1;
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73fe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializeTieringBudget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                445,
            ),
            unique_ptr_73fe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_SerializeTieringBudget_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_SerializeTieringBudget_Test>::internal_new_981d5(),
                );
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            rt::local!(no_bounds_checks, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(
                no_bounds_checks,
                &raw mut (*v8_flags.p()).wasm_bounds_checks,
                false,
            );
            let _no_bounds_checks = rt::guard(no_bounds_checks);
            rt::check!(
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
                V8_Fatal,
                c"test.Deserialize().is_null()"
            );
            rt::local!(bounds_checks, FlagScope<bool>);
            FlagScope::<bool>::ctor_FlagValue_bool_ptr(
                bounds_checks,
                &raw mut (*v8_flags.p()).wasm_bounds_checks,
                true,
            );
            let _bounds_checks = rt::guard(bounds_checks);
            rt::check!(
                !WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5870);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializationFailsOnChangedFlags".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_5870::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationTest_SerializationFailsOnChangedFlags_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationTest_SerializationFailsOnChangedFlags_Test,
                >::internal_new_76859());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializationFailsOnChangedFlags_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// {g_is_trap_handler_enabled} is not a {FlagValue}, so {FlagScope} does not
/// apply here.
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
        rt::local!(test, WasmSerializationTester);
        WasmSerializationTester::ctor(test, Version::GetEmbedder());
        let _test = rt::guard(test);
        {
            let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::current_i_isolate()));
            {
                let _flipped = rt::scoped(TrapHandlerScope::new(!*g_is_trap_handler_enabled.p()));
                rt::check!(
                    WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new())
                        .is_null(),
                    V8_Fatal,
                    c"test.Deserialize().is_null()"
                );
            }
            rt::check!(
                !WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_28c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializationFailsOnChangedTrapHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_28c5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationTest_SerializationFailsOnChangedTrapHandler_Test,
                >::internal_new_5d024());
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
        rt::local!(test, WasmSerializationTester);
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
                WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
                !WasmSerializationTester::Deserialize(test, basic_string_view::<i8, char_traits_i8>::new()).is_null(),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0147);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializationFailsOnChangedFeatures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    540,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                540,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                540,
            ),
            unique_ptr_0147::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationTest_SerializationFailsOnChangedFeatures_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationTest_SerializationFailsOnChangedFeatures_Test,
                >::internal_new_57183());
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
    pub unsafe fn __invoke_Local_Context(p1: Local<Context>) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local<Context>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_550 {
    pub _empty: u8,
}

impl WasmSerializationTest_SerializationFailsOnChangedFeatures_Test_TestBody_Lambda_550 {
    #[inline]
    pub unsafe fn __invoke_Local_Context(p1: Local<Context>) -> bool {
        Self::call_Local_Context(std::ptr::null::<Self>(), p1)
    }

    pub unsafe fn __invoke_Local_Context_plain(p0: usize) -> bool { Self::__invoke_Local_Context(rt::same_bytes(p0)) }

    #[inline]
    pub unsafe fn to_fn_Local_Context(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        Some(Self::__invoke_Local_Context_plain)
    }

    #[inline]
    pub unsafe fn call_Local_Context(this: *const Self, p1: Local<Context>) -> bool { false }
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
        // This test compiles and serializes a module with an indirect call, then
        // resets the type canonicalizer, compiles another module, and then
        // deserializes the original module. This ensures that a different canonical
        // signature ID is used for the indirect call.
        // We then call the deserialized module to check that the right canonical
        // signature ID is being used.

        // Compile with Turbofan right away.
        rt::local!(no_liftoff, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_liftoff, &raw mut (*v8_flags.p()).liftoff, false);
        let _no_liftoff = rt::guard(no_liftoff);
        rt::local!(no_lazy_compilation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_lazy_compilation,
            &raw mut (*v8_flags.p()).wasm_lazy_compilation,
            false,
        );
        let _no_lazy_compilation = rt::guard(no_lazy_compilation);
        rt::local!(expose_gc, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(expose_gc, &raw mut (*v8_flags.p()).expose_gc, true);
        let _expose_gc = rt::guard(expose_gc);
        let i_isolate = WasmExecutionTestBase::InitIsolateOnce();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with an indirect call.
        let mut zone_buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        {
            rt::local!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, zone);
            let _builder = rt::guard(builder);
            let sigs = rt::room!(TestSignatures);
            // Add the "call_indirect" function which calls table0[0].
            let sig_id = WasmModuleBuilder::AddSignature(builder, TestSignatures::i_i(), true, kNoSuperType);
            let f = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_id);
            // (i) => i != 0 ? f(i-1) : 42
            // cond:
            // if_true:
            // if_false:
            WasmFunctionBuilder::EmitCode(
                f,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        0u8,
                        kExprIf as u8,
                        kI32Code,
                        kExprLocalGet as u8,
                        0u8,
                        kExprI32Const as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                        kExprI32Sub as u8,
                        kExprI32Const as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        kExprCallIndirect as u8,
                        ToByte((sig_id.base.index & (1u32 << 7).wrapping_sub(1)) as u8 as i32),
                        0u8,
                        kExprElse as u8,
                        kExprI32Const as u8,
                        42 & (1u8 << 7).wrapping_sub(1),
                        kExprEnd as u8,
                        kExprEnd as u8,
                    ] as *const [u8; 19] as *const u8,
                    __size_: 19,
                },
            );
            WasmModuleBuilder::AddExport(
                builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"call_indirect".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                f,
            );
            // Add a function table.
            let table_id = WasmModuleBuilder::AddTable(builder, kWasmFuncRef.base.to_ValueType(), 1);
            WasmModuleBuilder::SetIndirectFunction(builder, table_id, 0, WasmFunctionBuilder::func_index(f));
            // Write the final module into {buffer}.
            WasmModuleBuilder::WriteTo(builder, &raw mut zone_buffer);
        }
        // Compile the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        let mut weak_native_module = weak_ptr::<NativeModule>::new();
        let _weak_native_module = rt::guard(&raw mut weak_native_module);
        let mut serialized_module = OwnedBuffer::new();
        let _serialized_module = rt::guard(&raw mut serialized_module);
        let canonical_sig_id_before_serialization: CanonicalTypeIndex;
        {
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower = rt::guard(thrower);
            {
                let _isolate_scope = rt::scoped(Isolate_Scope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::New(
                    v8_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                Context::Enter(Local::<Context>::op_arrow(&raw const serialization_context));
                let module_object: DirectHandle<WasmModuleObject> = {
                    rt::temp!(t_1, CompileTimeImports);
                    rt::temp!(t_3, UniqueArray<u8>);
                    rt::temp!(t_2, UniqueArray<u8, *const u8>);
                    WasmEngine::SyncCompile(
                        GetWasmEngine(),
                        i_isolate,
                        WasmEnabledFeatures::FromIsolate(i_isolate),
                        {
                            CompileTimeImports::ctor(t_1.p());
                            t_1.live()
                        },
                        thrower,
                        {
                            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                                UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const zone_buffer);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        basic_string_view::<i8, char_traits_i8>::new(),
                        MaybeDirectHandle::<Map>::new(),
                    )
                    .ToHandleChecked()
                };
                let mut native_module = WasmModuleObject::native_module(
                    module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                );
                let _native_module = rt::guard(&raw mut native_module);
                weak_ptr::<NativeModule>::op_assign_1228(
                    &raw mut weak_native_module,
                    rt::scoped(CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_0c017(&raw mut native_module))
                        .0,
                );
                // Retrieve the canonicalized signature ID.
                let canonical_type_ids = &raw const (*NativeModule::module(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module),
                ))
                .isorecursive_canonical_type_ids;
                let _cmp = CmpEQImpl_i32_usize(1, vector_CanonicalTypeIndex::size(canonical_type_ids));
                rt::check!(_cmp, V8_Fatal, c"1 == canonical_type_ids.size()");
                canonical_sig_id_before_serialization =
                    *vector_CanonicalTypeIndex::op_index_const(canonical_type_ids, 0);
                // Check that the embedded constant in the code is right.
                rt::local!(code_ref_scope, WasmCodeRefScope);
                WasmCodeRefScope::ctor(code_ref_scope);
                let _code_ref_scope = rt::guard(code_ref_scope);
                let code = NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module), 0);
                rt::local!(reloc_it, RelocIterator);
                RelocIterator::ctor_Vector_u8(
                    reloc_it,
                    WasmCode::instructions(code),
                    WasmCode::reloc_info(code),
                    WasmCode::constant_pool(code),
                    RelocInfo::ModeMask(RelocInfo::WASM_CANONICAL_SIG_ID),
                );
                rt::check!(
                    !RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                    V8_Fatal,
                    c"!reloc_it.done()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    canonical_sig_id_before_serialization.base.index,
                    RelocInfo::wasm_canonical_sig_id(RelocIteratorBase::<RelocInfo>::rinfo(
                        reloc_it as *mut RelocIteratorBase<RelocInfo>,
                    )),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"canonical_sig_id_before_serialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
                );
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(reloc_it as *mut RelocIteratorBase<RelocInfo>);
                rt::check!(
                    RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                    V8_Fatal,
                    c"reloc_it.done()"
                );
                // Convert to API objects and serialize.
                let v8_module_object = Utils::ToLocal_DirectHandle_WasmModuleObject(module_object);
                {
                    rt::temp!(t_5, CompiledWasmModule);
                    rt::temp!(t_4, OwnedBuffer);
                    CompiledWasmModule::Serialize(t_4.p(), {
                        crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                            t_5.p(),
                            Local::<crate::include::v8_wasm::WasmModuleObject>::op_arrow(&raw const v8_module_object),
                        );
                        t_5.live()
                    });
                    OwnedBuffer::op_assign(&raw mut serialized_module, t_4.live());
                }
            }
            rt::check!(!OwnedBuffer::empty(&raw const serialized_module), V8_Fatal, c"!serialized_module.empty()");
            // Run GC until the NativeModule died. Add a manual timeout of 60 seconds to
            // get a better error message than just a test timeout if this fails.
            let start_time: time_point<steady_clock, nanoseconds> = rt::same_bytes(chrono_now_726c2());
            let end_time = op_add_steady_clock_8409(start_time, seconds::new_i32_ref(60));
            while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.__Cr_to_bool_const_8afed()
            {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    crate::src::execution::isolate::Isolate::heap(i_isolate),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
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
            let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
            rt::local!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, zone);
            let _builder_2 = rt::guard(builder);
            let sigs = rt::room!(TestSignatures);
            let sig_id = WasmModuleBuilder::AddSignature(builder, TestSignatures::v_v(), true, kNoSuperType);
            let f = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_id);
            WasmFunctionBuilder::EmitByte(f, kExprEnd as u8);
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower_2 = rt::guard(thrower);
            {
                rt::temp!(t_6, CompileTimeImports);
                rt::temp!(t_8, UniqueArray<u8>);
                rt::temp!(t_7, UniqueArray<u8, *const u8>);
                WasmEngine::SyncCompile(
                    GetWasmEngine(),
                    i_isolate,
                    WasmEnabledFeatures::FromIsolate(i_isolate),
                    {
                        CompileTimeImports::ctor(t_6.p());
                        t_6.live()
                    },
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_7.p(), {
                            UniqueCopyOf_ZoneBuffer(t_8.p(), &raw const buffer);
                            t_8.live()
                        });
                        t_7.live()
                    },
                    basic_string_view::<i8, char_traits_i8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
                .ToHandleChecked();
            }
        }
        // Now deserialize the previous module.
        let canonical_sig_id_after_deserialization = CanonicalTypeIndex {
            base: TypeIndex { index: canonical_sig_id_before_serialization.base.index.wrapping_add(1) },
        };
        {
            let deserialization_context = Context::New(
                WasmExecutionTestBase::current_isolate(),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local::<Context>::op_arrow(&raw const deserialization_context));
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower_3 = rt::guard(thrower);
            let kNoSourceUrl = basic_string_view::<i8, char_traits_i8>::new();
            rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
            {
                rt::temp!(t_9, UniqueArray<u8>);
                UniqueCopyOf_ZoneBuffer(t_9.p(), &raw const zone_buffer);
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(wire_bytes_copy, t_9.live());
            }
            let _wire_bytes_copy = rt::guard(wire_bytes_copy);
            let module_object: DirectHandle<WasmModuleObject> = {
                rt::temp!(t_10, CompileTimeImports);
                DeserializeNativeModule(
                    i_isolate,
                    WasmEnabledFeatures::FromIsolate(i_isolate),
                    base_Vector_d161b::<u8>::base_new_T_59_857cb(OwnedBuffer::as_span(&raw const serialized_module)),
                    wire_bytes_copy,
                    {
                        CompileTimeImports::ctor(t_10.p());
                        t_10.live()
                    },
                    kNoSourceUrl,
                )
                .ToHandleChecked()
            };
            // Check that the signature ID got canonicalized to index 1.
            let mut native_module =
                WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _native_module_2 = rt::guard(&raw mut native_module);
            let canonical_type_ids =
                &raw const (*NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)))
                    .isorecursive_canonical_type_ids;
            let _cmp = CmpEQImpl_i32_usize(1, vector_CanonicalTypeIndex::size(canonical_type_ids));
            rt::check!(_cmp, V8_Fatal, c"1 == canonical_type_ids.size()");
            let _cmp = CmpEQImpl_65bf(
                canonical_sig_id_after_deserialization,
                *vector_CanonicalTypeIndex::op_index_const(canonical_type_ids, 0),
            );
            rt::check!(_cmp, V8_Fatal, c"canonical_sig_id_after_deserialization == canonical_type_ids[0]");
            // Check that the embedded constant in the code is right.
            rt::local!(code_ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(code_ref_scope);
            let _code_ref_scope_2 = rt::guard(code_ref_scope);
            let code = NativeModule::GetCode(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module), 0);
            rt::local!(reloc_it, RelocIterator);
            RelocIterator::ctor_Vector_u8(
                reloc_it,
                WasmCode::instructions(code),
                WasmCode::reloc_info(code),
                WasmCode::constant_pool(code),
                RelocInfo::ModeMask(RelocInfo::WASM_CANONICAL_SIG_ID),
            );
            rt::check!(
                !RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                V8_Fatal,
                c"!reloc_it.done()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                canonical_sig_id_after_deserialization.base.index,
                RelocInfo::wasm_canonical_sig_id(RelocIteratorBase::<RelocInfo>::rinfo(
                    reloc_it as *mut RelocIteratorBase<RelocInfo>,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"canonical_sig_id_after_deserialization.index == reloc_it.rinfo()->wasm_canonical_sig_id()"
            );
            RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(reloc_it as *mut RelocIteratorBase<RelocInfo>);
            rt::check!(
                RelocIteratorBase::<RelocInfo>::done(reloc_it as *const RelocIteratorBase<RelocInfo>),
                V8_Fatal,
                c"reloc_it.done()"
            );
            // Now call the function.
            let instance = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(DirectHandle::<JSReceiver>::null()),
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked();
            let mut params: [DirectHandle<Object>; 1] =
                [DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(1), i_isolate))];
            let result = CallWasmFunctionForTesting(
                i_isolate,
                instance,
                c"call_indirect".as_ptr(),
                base_ArrayVector_T_243_ac2ff::<DirectHandle<Object>, 1>(&raw mut params)
                    .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(42, result);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e72c_ce72c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeIndirectCallWithDifferentCanonicalId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    555,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                555,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                555,
            ),
            __Cr_unique_ptr_e72c_ce72c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test>,
                >(TestFactoryImpl::<
                    WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test,
                >::internal_new_d375f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_DeserializeIndirectCallWithDifferentCanonicalId_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

/// Regression test for https://crbug.com/372840600 /
/// https://crbug.com/369793713 / https://crbug.com/369869947.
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
        // This test compiles and serializes a module which uses a use-counter-tracked
        // feature (tail calls). We check that the set of detected features is
        // preserved across serialization and deserialization. Otherwise we would
        // fail a DCHECK in lazy compilation later.

        rt::local!(tier_up_quickly, FlagScope<i32>);
        FlagScope::<i32>::ctor(tier_up_quickly, &raw mut (*v8_flags.p()).wasm_tiering_budget, 10);
        let _tier_up_quickly = rt::guard(tier_up_quickly);
        rt::local!(expose_gc, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(expose_gc, &raw mut (*v8_flags.p()).expose_gc, true);
        let _expose_gc = rt::guard(expose_gc);
        let i_isolate = WasmExecutionTestBase::InitIsolateOnce();
        let v8_isolate = WasmExecutionTestBase::current_isolate();
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        // Build a small module with a tail call.
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        {
            rt::local!(builder, WasmModuleBuilder);
            WasmModuleBuilder::ctor(builder, zone);
            let _builder = rt::guard(builder);
            // Add a function which is tail-called by another one.
            let sig_i_v = WasmModuleBuilder::AddSignature(builder, TestSignatures::i_v(), true, kNoSuperType);
            let a = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_i_v);
            WasmFunctionBuilder::EmitCode(
                a,
                initializer_list::<u8> {
                    __begin_: &[kExprI32Const as u8, 11 & (1u8 << 7).wrapping_sub(1), kExprEnd as u8] as *const [u8; 3]
                        as *const u8,
                    __size_: 3,
                },
            );
            WasmModuleBuilder::AddExport(
                builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                a,
            );
            // Add the function which tail-calls the first one.
            let b = WasmModuleBuilder::AddFunction_ModuleTypeIndex(builder, sig_i_v);
            WasmFunctionBuilder::EmitCode(
                b,
                initializer_list::<u8> {
                    __begin_: &[kExprReturnCall as u8, WasmFunctionBuilder::func_index(a) as u8, kExprEnd as u8]
                        as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
            );
            WasmModuleBuilder::AddExport(
                builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"b".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                b,
            );
            // Write the final module into {buffer}.
            WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
        }
        // Compile and initialize the module and serialize it.
        // Keep a weak pointer so we can check that the original native module died.
        let mut weak_native_module = weak_ptr::<NativeModule>::new();
        let _weak_native_module = rt::guard(&raw mut weak_native_module);
        let mut serialized_module = OwnedBuffer::new();
        let _serialized_module = rt::guard(&raw mut serialized_module);
        {
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower = rt::guard(thrower);
            {
                let _isolate_scope = rt::scoped(Isolate_Scope::new(v8_isolate));
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let serialization_context = Context::New(
                    v8_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                Context::Enter(Local::<Context>::op_arrow(&raw const serialization_context));
                let module_object: DirectHandle<WasmModuleObject> = {
                    rt::temp!(t_1, CompileTimeImports);
                    rt::temp!(t_3, UniqueArray<u8>);
                    rt::temp!(t_2, UniqueArray<u8, *const u8>);
                    WasmEngine::SyncCompile(
                        GetWasmEngine(),
                        i_isolate,
                        WasmEnabledFeatures::FromIsolate(i_isolate),
                        {
                            CompileTimeImports::ctor(t_1.p());
                            t_1.live()
                        },
                        thrower,
                        {
                            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                                UniqueCopyOf_ZoneBuffer(t_3.p(), &raw const buffer);
                                t_3.live()
                            });
                            t_2.live()
                        },
                        basic_string_view::<i8, char_traits_i8>::new(),
                        MaybeDirectHandle::<Map>::new(),
                    )
                    .ToHandleChecked()
                };
                // Check that "return_call" is in the set of detected features.
                let _cmp = CmpEQImpl_9569(
                    WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
                        EnumSet::<WasmDetectedFeature, usize> { bits_: 262144, _of: std::marker::PhantomData },
                    ),
                    CompilationState::detected_features(NativeModule::compilation_state(CppGCManaged_Ptr::<
                        NativeModule,
                    >::op_arrow(
                        &mut rt::scoped(WasmModuleObject::native_module(
                            module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ))
                        .0,
                    ))),
                );
                rt::check!(_cmp, V8_Fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
                weak_ptr::<NativeModule>::op_assign_1228(
                    &raw mut weak_native_module,
                    rt::scoped(CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_8cdcb(
                        &mut rt::scoped(WasmModuleObject::native_module(
                            module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ))
                        .0,
                    ))
                    .0,
                );
                // Now call the tail-calling function "b". This triggers lazy compilation,
                // which should not DCHECK because of a new detected feature.
                let instance = WasmEngine::SyncInstantiate(
                    GetWasmEngine(),
                    i_isolate,
                    thrower,
                    module_object,
                    MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(DirectHandle::<JSReceiver>::null()),
                    MaybeDirectHandle::<Map>::new(),
                )
                .ToHandleChecked();
                let v8_module_object = Utils::ToLocal_DirectHandle_WasmModuleObject(module_object);
                // Call function "a" until serialization succeeds (once we have TF code).
                let start_time: time_point<steady_clock, nanoseconds> = rt::same_bytes(chrono_now_726c2());
                let end_time = op_add_steady_clock_8409(start_time, seconds::new_i32_ref(60));
                loop {
                    let result = CallWasmFunctionForTesting(
                        i_isolate,
                        instance,
                        c"a".as_ptr(),
                        base_Vector_d161b::<DirectHandle<Object>>::new(),
                        std::ptr::null_mut::<unique_ptr_const_i8_array>(),
                    );
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(11, result);
                    rt::check!(_cmp, V8_Fatal, c"11 == result");
                    {
                        rt::temp!(t_5, CompiledWasmModule);
                        rt::temp!(t_4, OwnedBuffer);
                        CompiledWasmModule::Serialize(t_4.p(), {
                            crate::include::v8_wasm::WasmModuleObject::GetCompiledModule(
                                t_5.p(),
                                Local::<crate::include::v8_wasm::WasmModuleObject>::op_arrow(
                                    &raw const v8_module_object,
                                ),
                            );
                            t_5.live()
                        });
                        OwnedBuffer::op_assign(&raw mut serialized_module, t_4.live());
                    }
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
            let start_time: time_point<steady_clock, nanoseconds> = rt::same_bytes(chrono_now_726c2());
            let end_time = op_add_steady_clock_8409(start_time, seconds::new_i32_ref(60));
            while rt::scoped(weak_ptr::<NativeModule>::lock(&raw const weak_native_module)).0.__Cr_to_bool_const_8afed()
            {
                // We need to invoke GC without stack, otherwise the native module may
                // survive.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    crate::src::execution::isolate::Isolate::heap(i_isolate),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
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
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            Context::Enter(Local::<Context>::op_arrow(&raw const deserialization_context));
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, i_isolate, rt::EMPTY.as_ptr());
            let _thrower_2 = rt::guard(thrower);
            let kNoSourceUrl = basic_string_view::<i8, char_traits_i8>::new();
            rt::local!(wire_bytes_copy, UniqueArray<u8, *const u8>);
            {
                rt::temp!(t_6, UniqueArray<u8>);
                UniqueCopyOf_ZoneBuffer(t_6.p(), &raw const buffer);
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(wire_bytes_copy, t_6.live());
            }
            let _wire_bytes_copy = rt::guard(wire_bytes_copy);
            let module_object: DirectHandle<WasmModuleObject> = {
                rt::temp!(t_7, CompileTimeImports);
                DeserializeNativeModule(
                    i_isolate,
                    WasmEnabledFeatures::FromIsolate(i_isolate),
                    base_Vector_d161b::<u8>::base_new_T_59_857cb(OwnedBuffer::as_span(&raw const serialized_module)),
                    wire_bytes_copy,
                    {
                        CompileTimeImports::ctor(t_7.p());
                        t_7.live()
                    },
                    kNoSourceUrl,
                )
                .ToHandleChecked()
            };
            let _cmp = CmpEQImpl_9569(
                WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(EnumSet::<WasmDetectedFeature, usize> {
                    bits_: 262144,
                    _of: std::marker::PhantomData,
                }),
                CompilationState::detected_features(NativeModule::compilation_state(
                    CppGCManaged_Ptr::<NativeModule>::op_arrow(
                        &mut rt::scoped(WasmModuleObject::native_module(
                            module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ))
                        .0,
                    ),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"WasmDetectedFeatures{{WasmDetectedFeature::return_call}} == module_object->native_module() ->compilation_state() ->detected_features()");
            // Now call the tail-calling function "b". This triggers lazy compilation,
            // which should not DCHECK because of a new detected feature.
            let instance = WasmEngine::SyncInstantiate(
                GetWasmEngine(),
                i_isolate,
                thrower,
                module_object,
                MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(DirectHandle::<JSReceiver>::null()),
                MaybeDirectHandle::<Map>::new(),
            )
            .ToHandleChecked();
            let result = CallWasmFunctionForTesting(
                i_isolate,
                instance,
                c"b".as_ptr(),
                base_Vector_d161b::<DirectHandle<Object>>::new(),
                std::ptr::null_mut::<unique_ptr_const_i8_array>(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(11, result);
            rt::check!(_cmp, V8_Fatal, c"11 == result");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WasmSerializationTest_SerializeDetectedFeatures_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://crbug.com/372840600 /
        // https://crbug.com/369793713 / https://crbug.com/369869947.
    }
}

pub static WasmSerializationTest_SerializeDetectedFeatures_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSerializationTest_SerializeDetectedFeatures_Test_test_info_() {
    *WasmSerializationTest_SerializeDetectedFeatures_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad91);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSerializationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SerializeDetectedFeatures".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    744,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                744,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-serialization-unittest.cc".as_ptr(),
                744,
            ),
            unique_ptr_ad91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSerializationTest_SerializeDetectedFeatures_Test>>(
                    TestFactoryImpl::<WasmSerializationTest_SerializeDetectedFeatures_Test>::internal_new_17764(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSerializationTest_SerializeDetectedFeatures_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}
